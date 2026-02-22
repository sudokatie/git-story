use serde::Serialize;
use crate::git::Commit;
use crate::analysis::temporal::TimeBucket;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ChapterType {
    Founding,
    Growth,
    Quiet,
    Burst,
    Maintenance,
}

#[derive(Debug, Clone, Serialize)]
pub struct Chapter {
    pub chapter_type: ChapterType,
    pub start_date: String,
    pub end_date: String,
    pub commits: usize,
    pub description: String,
}

pub fn detect(_commits: &[Commit], timeline: &[TimeBucket]) -> Vec<Chapter> {
    if timeline.is_empty() {
        return Vec::new();
    }

    let median_commits = calculate_median_commits(timeline);
    let quiet_threshold = (median_commits as f64 * 0.2) as usize;
    let burst_threshold = (median_commits as f64 * 2.0) as usize;
    
    let founding_end_idx = (timeline.len() as f64 * 0.1).ceil() as usize;
    
    let mut chapters = Vec::new();
    let mut current_type: Option<ChapterType> = None;
    let mut chapter_start_idx = 0;
    
    for (i, bucket) in timeline.iter().enumerate() {
        let bucket_type = if i < founding_end_idx && is_founding_period(&timeline[..=i]) {
            ChapterType::Founding
        } else if bucket.commits == 0 || bucket.commits <= quiet_threshold {
            ChapterType::Quiet
        } else if bucket.commits >= burst_threshold {
            ChapterType::Burst
        } else {
            ChapterType::Maintenance
        };
        
        if current_type.is_none() {
            current_type = Some(bucket_type);
            chapter_start_idx = i;
        } else if current_type != Some(bucket_type) {
            // Close previous chapter
            let chapter = build_chapter(
                current_type.unwrap(),
                &timeline[chapter_start_idx..i],
            );
            chapters.push(chapter);
            
            current_type = Some(bucket_type);
            chapter_start_idx = i;
        }
    }
    
    // Close final chapter
    if let Some(ct) = current_type {
        let chapter = build_chapter(ct, &timeline[chapter_start_idx..]);
        chapters.push(chapter);
    }
    
    chapters
}

fn calculate_median_commits(timeline: &[TimeBucket]) -> usize {
    let mut counts: Vec<usize> = timeline.iter().map(|b| b.commits).collect();
    counts.sort();
    
    if counts.is_empty() {
        return 0;
    }
    
    let mid = counts.len() / 2;
    if counts.len() % 2 == 0 {
        (counts[mid - 1] + counts[mid]) / 2
    } else {
        counts[mid]
    }
}

fn is_founding_period(buckets: &[TimeBucket]) -> bool {
    // Founding period: few contributors, low but consistent activity
    let total_authors: std::collections::HashSet<_> = buckets
        .iter()
        .flat_map(|b| b.authors.iter())
        .collect();
    
    total_authors.len() <= 3
}

fn build_chapter(chapter_type: ChapterType, buckets: &[TimeBucket]) -> Chapter {
    let commits: usize = buckets.iter().map(|b| b.commits).sum();
    let start_date = buckets.first().map(|b| b.start_date.to_string()).unwrap_or_default();
    let end_date = buckets.last().map(|b| b.end_date.to_string()).unwrap_or_default();
    
    let description = match chapter_type {
        ChapterType::Founding => "The beginning - establishing foundations".to_string(),
        ChapterType::Growth => "Rapid expansion and feature development".to_string(),
        ChapterType::Quiet => "A period of stability or reduced activity".to_string(),
        ChapterType::Burst => "Intense development push".to_string(),
        ChapterType::Maintenance => "Steady progress and maintenance".to_string(),
    };
    
    Chapter {
        chapter_type,
        start_date,
        end_date,
        commits,
        description,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use crate::analysis::temporal::BucketSize;

    fn make_bucket(start: &str, commits: usize, authors: Vec<&str>) -> TimeBucket {
        let date = NaiveDate::parse_from_str(start, "%Y-%m-%d").unwrap();
        TimeBucket {
            start_date: date,
            end_date: date,
            bucket_size: BucketSize::Week,
            commits,
            authors: authors.into_iter().map(String::from).collect(),
            insertions: commits * 10,
            deletions: commits * 2,
            files_changed: commits,
        }
    }

    #[test]
    fn empty_timeline() {
        let chapters = detect(&[], &[]);
        assert!(chapters.is_empty());
    }

    #[test]
    fn chapters_detected() {
        let timeline = vec![
            make_bucket("2024-01-01", 5, vec!["Alice"]),
            make_bucket("2024-01-08", 10, vec!["Alice", "Bob"]),
            make_bucket("2024-01-15", 15, vec!["Alice", "Bob"]),
        ];
        
        let chapters = detect(&[], &timeline);
        // Should produce at least one chapter
        assert!(!chapters.is_empty());
    }

    #[test]
    fn chapters_have_dates() {
        let timeline = vec![
            make_bucket("2024-01-01", 20, vec!["Alice"]),
            make_bucket("2024-01-08", 20, vec!["Alice"]),
        ];
        
        let chapters = detect(&[], &timeline);
        assert!(!chapters.is_empty());
        assert!(!chapters[0].start_date.is_empty());
        assert!(!chapters[0].end_date.is_empty());
    }

    #[test]
    fn median_calculation() {
        let timeline = vec![
            make_bucket("2024-01-01", 5, vec![]),
            make_bucket("2024-01-08", 10, vec![]),
            make_bucket("2024-01-15", 15, vec![]),
        ];
        
        let median = calculate_median_commits(&timeline);
        assert_eq!(median, 10);
    }
}
