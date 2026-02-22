use chrono::{NaiveDate, Datelike};
use serde::Serialize;
use std::collections::HashMap;
use crate::git::Commit;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BucketSize {
    Day,
    Week,
    Month,
    Year,
}

#[derive(Debug, Clone, Serialize)]
pub struct TimeBucket {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub bucket_size: BucketSize,
    pub commits: usize,
    pub authors: Vec<String>,
    pub insertions: usize,
    pub deletions: usize,
    pub files_changed: usize,
}

impl TimeBucket {
    pub fn new(start: NaiveDate, end: NaiveDate, size: BucketSize) -> Self {
        Self {
            start_date: start,
            end_date: end,
            bucket_size: size,
            commits: 0,
            authors: Vec::new(),
            insertions: 0,
            deletions: 0,
            files_changed: 0,
        }
    }
}

pub fn auto_bucket_size(first: NaiveDate, last: NaiveDate) -> BucketSize {
    let days = (last - first).num_days();
    
    if days < 60 {
        BucketSize::Day
    } else if days < 365 {
        BucketSize::Week
    } else if days < 5 * 365 {
        BucketSize::Month
    } else {
        BucketSize::Year
    }
}

pub fn bucket_commits(commits: &[Commit], size: Option<BucketSize>) -> Vec<TimeBucket> {
    if commits.is_empty() {
        return Vec::new();
    }

    let first = commits.last().unwrap().commit_date.date_naive();
    let last = commits.first().unwrap().commit_date.date_naive();
    
    let bucket_size = size.unwrap_or_else(|| auto_bucket_size(first, last));
    
    let mut buckets: HashMap<NaiveDate, TimeBucket> = HashMap::new();
    
    for commit in commits {
        let date = commit.commit_date.date_naive();
        let bucket_start = bucket_start_date(date, bucket_size);
        let bucket_end = bucket_end_date(bucket_start, bucket_size);
        
        let bucket = buckets.entry(bucket_start).or_insert_with(|| {
            TimeBucket::new(bucket_start, bucket_end, bucket_size)
        });
        
        bucket.commits += 1;
        bucket.insertions += commit.diff_stats.insertions;
        bucket.deletions += commit.diff_stats.deletions;
        bucket.files_changed += commit.diff_stats.files_changed;
        
        if !bucket.authors.contains(&commit.author_name) {
            bucket.authors.push(commit.author_name.clone());
        }
    }
    
    // Fill in empty buckets
    let all_buckets = fill_empty_buckets(first, last, bucket_size, &buckets);
    
    all_buckets
}

fn bucket_start_date(date: NaiveDate, size: BucketSize) -> NaiveDate {
    match size {
        BucketSize::Day => date,
        BucketSize::Week => {
            let days_from_monday = date.weekday().num_days_from_monday();
            date - chrono::Duration::days(days_from_monday as i64)
        }
        BucketSize::Month => NaiveDate::from_ymd_opt(date.year(), date.month(), 1).unwrap(),
        BucketSize::Year => NaiveDate::from_ymd_opt(date.year(), 1, 1).unwrap(),
    }
}

fn bucket_end_date(start: NaiveDate, size: BucketSize) -> NaiveDate {
    match size {
        BucketSize::Day => start,
        BucketSize::Week => start + chrono::Duration::days(6),
        BucketSize::Month => {
            let next_month = if start.month() == 12 {
                NaiveDate::from_ymd_opt(start.year() + 1, 1, 1).unwrap()
            } else {
                NaiveDate::from_ymd_opt(start.year(), start.month() + 1, 1).unwrap()
            };
            next_month - chrono::Duration::days(1)
        }
        BucketSize::Year => NaiveDate::from_ymd_opt(start.year(), 12, 31).unwrap(),
    }
}

fn fill_empty_buckets(
    first: NaiveDate,
    last: NaiveDate,
    size: BucketSize,
    existing: &HashMap<NaiveDate, TimeBucket>,
) -> Vec<TimeBucket> {
    let mut result = Vec::new();
    let mut current = bucket_start_date(first, size);
    
    while current <= last {
        let bucket = existing.get(&current).cloned().unwrap_or_else(|| {
            TimeBucket::new(current, bucket_end_date(current, size), size)
        });
        result.push(bucket);
        
        current = next_bucket_start(current, size);
    }
    
    result
}

fn next_bucket_start(current: NaiveDate, size: BucketSize) -> NaiveDate {
    match size {
        BucketSize::Day => current + chrono::Duration::days(1),
        BucketSize::Week => current + chrono::Duration::weeks(1),
        BucketSize::Month => {
            if current.month() == 12 {
                NaiveDate::from_ymd_opt(current.year() + 1, 1, 1).unwrap()
            } else {
                NaiveDate::from_ymd_opt(current.year(), current.month() + 1, 1).unwrap()
            }
        }
        BucketSize::Year => NaiveDate::from_ymd_opt(current.year() + 1, 1, 1).unwrap(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Weekday;

    #[test]
    fn auto_bucket_day_for_short_period() {
        let first = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let last = NaiveDate::from_ymd_opt(2024, 1, 30).unwrap();
        assert_eq!(auto_bucket_size(first, last), BucketSize::Day);
    }

    #[test]
    fn auto_bucket_week_for_medium_period() {
        let first = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let last = NaiveDate::from_ymd_opt(2024, 6, 1).unwrap();
        assert_eq!(auto_bucket_size(first, last), BucketSize::Week);
    }

    #[test]
    fn auto_bucket_month_for_long_period() {
        let first = NaiveDate::from_ymd_opt(2022, 1, 1).unwrap();
        let last = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        assert_eq!(auto_bucket_size(first, last), BucketSize::Month);
    }

    #[test]
    fn auto_bucket_year_for_very_long_period() {
        let first = NaiveDate::from_ymd_opt(2010, 1, 1).unwrap();
        let last = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        assert_eq!(auto_bucket_size(first, last), BucketSize::Year);
    }

    #[test]
    fn bucket_start_week_aligns_to_monday() {
        let wednesday = NaiveDate::from_ymd_opt(2024, 1, 3).unwrap();
        let start = bucket_start_date(wednesday, BucketSize::Week);
        assert_eq!(start.weekday(), Weekday::Mon);
    }

    #[test]
    fn bucket_start_month_aligns_to_first() {
        let mid_month = NaiveDate::from_ymd_opt(2024, 3, 15).unwrap();
        let start = bucket_start_date(mid_month, BucketSize::Month);
        assert_eq!(start.day(), 1);
    }

    #[test]
    fn empty_commits_returns_empty() {
        let result = bucket_commits(&[], None);
        assert!(result.is_empty());
    }
}
