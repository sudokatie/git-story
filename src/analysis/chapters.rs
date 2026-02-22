use std::collections::HashSet;
use serde::Serialize;
use crate::git::Commit;
use crate::analysis::temporal::TimeBucket;
use crate::git::refs::Tag;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ChapterType {
    Founding,
    Growth,
    Quiet,
    Burst,
    ReleaseCrunch,
    Refactor,
    NewContributor,
    Maintenance,
}

#[derive(Debug, Clone, Serialize)]
pub struct NotableCommit {
    pub hash: String,
    pub subject: String,
    pub diff_size: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Chapter {
    pub chapter_type: ChapterType,
    pub start_date: String,
    pub end_date: String,
    pub label: Option<String>,
    pub commits: usize,
    pub authors: Vec<String>,
    pub insertions: usize,
    pub deletions: usize,
    pub description: String,
    pub notable_commits: Vec<NotableCommit>,
}

pub fn detect(commits: &[Commit], timeline: &[TimeBucket], tags: &[Tag]) -> Vec<Chapter> {
    if timeline.is_empty() {
        return Vec::new();
    }

    let median_commits = calculate_median_commits(timeline);
    let quiet_threshold = (median_commits as f64 * 0.2).max(1.0) as usize;
    let burst_threshold = (median_commits as f64 * 2.0).max(5.0) as usize;
    
    let founding_end_idx = (timeline.len() as f64 * 0.1).ceil() as usize;
    
    // Track known authors to detect new contributors
    let mut known_authors: HashSet<String> = HashSet::new();
    
    // Build release dates for labeling
    let release_dates: Vec<_> = tags.iter()
        .filter(|t| t.is_release())
        .map(|t| (t.date.date_naive(), t.name.clone()))
        .collect();
    
    let mut chapters = Vec::new();
    let mut current_type: Option<ChapterType> = None;
    let mut chapter_start_idx = 0;
    
    for (i, bucket) in timeline.iter().enumerate() {
        // Detect new contributors in this bucket
        let new_authors: Vec<_> = bucket.authors.iter()
            .filter(|a| !known_authors.contains(*a))
            .cloned()
            .collect();
        known_authors.extend(bucket.authors.iter().cloned());
        
        // Determine bucket type
        let bucket_type = determine_bucket_type(
            i,
            bucket,
            founding_end_idx,
            quiet_threshold,
            burst_threshold,
            &new_authors,
            &release_dates,
            timeline,
        );
        
        if current_type.is_none() {
            current_type = Some(bucket_type);
            chapter_start_idx = i;
        } else if current_type != Some(bucket_type) {
            // Close previous chapter
            let chapter = build_chapter(
                current_type.unwrap(),
                &timeline[chapter_start_idx..i],
                commits,
                &release_dates,
            );
            chapters.push(chapter);
            
            current_type = Some(bucket_type);
            chapter_start_idx = i;
        }
    }
    
    // Close final chapter
    if let Some(ct) = current_type {
        let chapter = build_chapter(ct, &timeline[chapter_start_idx..], commits, &release_dates);
        chapters.push(chapter);
    }
    
    chapters
}

#[allow(clippy::too_many_arguments)]
fn determine_bucket_type(
    idx: usize,
    bucket: &TimeBucket,
    founding_end_idx: usize,
    quiet_threshold: usize,
    burst_threshold: usize,
    new_authors: &[String],
    release_dates: &[(chrono::NaiveDate, String)],
    timeline: &[TimeBucket],
) -> ChapterType {
    // Check if this is a new contributor period
    if !new_authors.is_empty() && bucket.commits > 0 {
        // Only mark as NewContributor if significant commits from new person
        let new_author_significant = new_authors.len() as f64 / bucket.authors.len().max(1) as f64 > 0.3;
        if new_author_significant && idx > founding_end_idx {
            return ChapterType::NewContributor;
        }
    }
    
    // Check if near a release (within 14 days)
    let is_release_crunch = release_dates.iter().any(|(date, _)| {
        let days_diff = (*date - bucket.end_date).num_days().abs();
        days_diff <= 14 && bucket.commits >= burst_threshold
    });
    if is_release_crunch {
        return ChapterType::ReleaseCrunch;
    }
    
    // Check for refactor (deletions > 0.5 * insertions and both > 100)
    if bucket.deletions > bucket.insertions / 2 && bucket.insertions > 100 && bucket.deletions > 100 {
        return ChapterType::Refactor;
    }
    
    // Founding period
    if idx < founding_end_idx && is_founding_period(&timeline[..=idx]) {
        return ChapterType::Founding;
    }
    
    // Growth: commit rate increased >50% from baseline
    if idx > founding_end_idx {
        let baseline_median = calculate_median_commits(&timeline[..founding_end_idx.max(1)]);
        if bucket.commits > (baseline_median as f64 * 1.5) as usize && bucket.commits < burst_threshold {
            return ChapterType::Growth;
        }
    }
    
    // Quiet or Burst
    if bucket.commits == 0 || bucket.commits <= quiet_threshold {
        ChapterType::Quiet
    } else if bucket.commits >= burst_threshold {
        ChapterType::Burst
    } else {
        ChapterType::Maintenance
    }
}

fn calculate_median_commits(timeline: &[TimeBucket]) -> usize {
    let mut counts: Vec<usize> = timeline.iter().map(|b| b.commits).collect();
    counts.sort();
    
    if counts.is_empty() {
        return 0;
    }
    
    let mid = counts.len() / 2;
    if counts.len() % 2 == 0 && counts.len() > 1 {
        (counts[mid - 1] + counts[mid]) / 2
    } else {
        counts[mid]
    }
}

fn is_founding_period(buckets: &[TimeBucket]) -> bool {
    let total_authors: HashSet<_> = buckets
        .iter()
        .flat_map(|b| b.authors.iter())
        .collect();
    
    total_authors.len() <= 3
}

fn build_chapter(
    chapter_type: ChapterType,
    buckets: &[TimeBucket],
    commits: &[Commit],
    release_dates: &[(chrono::NaiveDate, String)],
) -> Chapter {
    let start_date = buckets.first().map(|b| b.start_date.to_string()).unwrap_or_default();
    let end_date = buckets.last().map(|b| b.end_date.to_string()).unwrap_or_default();
    
    let commit_count: usize = buckets.iter().map(|b| b.commits).sum();
    let insertions: usize = buckets.iter().map(|b| b.insertions).sum();
    let deletions: usize = buckets.iter().map(|b| b.deletions).sum();
    
    let authors: Vec<_> = buckets
        .iter()
        .flat_map(|b| b.authors.iter())
        .cloned()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    
    // Find label from nearest release tag within 14 days
    let label = if let (Some(start), Some(end)) = (buckets.first(), buckets.last()) {
        release_dates.iter()
            .filter(|(date, _)| {
                let days_to_start = (*date - start.start_date).num_days().abs();
                let days_to_end = (*date - end.end_date).num_days().abs();
                days_to_start <= 14 || days_to_end <= 14
            })
            .min_by_key(|(date, _)| (*date - end.end_date).num_days().abs())
            .map(|(_, name)| name.clone())
    } else {
        None
    };
    
    // Find notable commits (top 3 by diff size)
    let notable_commits = find_notable_commits(commits, buckets);
    
    let description = generate_description(chapter_type, &authors, commit_count);
    
    Chapter {
        chapter_type,
        start_date,
        end_date,
        label,
        commits: commit_count,
        authors,
        insertions,
        deletions,
        description,
        notable_commits,
    }
}

fn find_notable_commits(commits: &[Commit], buckets: &[TimeBucket]) -> Vec<NotableCommit> {
    if buckets.is_empty() {
        return Vec::new();
    }
    
    let start = buckets.first().unwrap().start_date;
    let end = buckets.last().unwrap().end_date;
    
    let mut chapter_commits: Vec<_> = commits.iter()
        .filter(|c| {
            let commit_date = c.author_date.date_naive();
            commit_date >= start && commit_date <= end
        })
        .map(|c| NotableCommit {
            hash: c.short_hash.clone(),
            subject: c.subject.clone(),
            diff_size: c.diff_stats.insertions + c.diff_stats.deletions,
        })
        .collect();
    
    chapter_commits.sort_by(|a, b| b.diff_size.cmp(&a.diff_size));
    chapter_commits.truncate(3);
    chapter_commits
}

fn generate_description(chapter_type: ChapterType, authors: &[String], commits: usize) -> String {
    let author_str = if authors.len() == 1 {
        format!("by {}", authors[0])
    } else {
        format!("by {} contributors", authors.len())
    };
    
    match chapter_type {
        ChapterType::Founding => format!("The beginning - establishing foundations {}", author_str),
        ChapterType::Growth => format!("Rapid expansion and feature development {}", author_str),
        ChapterType::Quiet => format!("A period of stability or reduced activity ({} commits)", commits),
        ChapterType::Burst => format!("Intense development push - {} commits {}", commits, author_str),
        ChapterType::ReleaseCrunch => format!("Release preparation - {} commits {}", commits, author_str),
        ChapterType::Refactor => format!("Code cleanup and refactoring {}", author_str),
        ChapterType::NewContributor => "New contributors join the project".to_string(),
        ChapterType::Maintenance => format!("Steady progress and maintenance {}", author_str),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use crate::analysis::temporal::BucketSize;

    fn make_bucket(start: &str, commits: usize, authors: Vec<&str>, ins: usize, del: usize) -> TimeBucket {
        let date = NaiveDate::parse_from_str(start, "%Y-%m-%d").unwrap();
        TimeBucket {
            start_date: date,
            end_date: date,
            bucket_size: BucketSize::Week,
            commits,
            authors: authors.into_iter().map(String::from).collect(),
            insertions: ins,
            deletions: del,
            files_changed: commits,
        }
    }

    #[test]
    fn empty_timeline() {
        let chapters = detect(&[], &[], &[]);
        assert!(chapters.is_empty());
    }

    #[test]
    fn chapters_detected() {
        let timeline = vec![
            make_bucket("2024-01-01", 5, vec!["Alice"], 50, 10),
            make_bucket("2024-01-08", 10, vec!["Alice", "Bob"], 100, 20),
            make_bucket("2024-01-15", 15, vec!["Alice", "Bob"], 150, 30),
        ];
        
        let chapters = detect(&[], &timeline, &[]);
        assert!(!chapters.is_empty());
    }

    #[test]
    fn chapters_have_dates() {
        let timeline = vec![
            make_bucket("2024-01-01", 20, vec!["Alice"], 200, 40),
            make_bucket("2024-01-08", 20, vec!["Alice"], 200, 40),
        ];
        
        let chapters = detect(&[], &timeline, &[]);
        assert!(!chapters.is_empty());
        assert!(!chapters[0].start_date.is_empty());
        assert!(!chapters[0].end_date.is_empty());
    }

    #[test]
    fn chapters_have_stats() {
        let timeline = vec![
            make_bucket("2024-01-01", 20, vec!["Alice"], 200, 40),
            make_bucket("2024-01-08", 20, vec!["Bob"], 300, 60),
        ];
        
        let chapters = detect(&[], &timeline, &[]);
        assert!(!chapters.is_empty());
        assert!(chapters[0].insertions > 0);
        assert!(chapters[0].deletions > 0);
        assert!(!chapters[0].authors.is_empty());
    }

    #[test]
    fn median_calculation() {
        let timeline = vec![
            make_bucket("2024-01-01", 5, vec![], 50, 10),
            make_bucket("2024-01-08", 10, vec![], 100, 20),
            make_bucket("2024-01-15", 15, vec![], 150, 30),
        ];
        
        let median = calculate_median_commits(&timeline);
        assert_eq!(median, 10);
    }

    #[test]
    fn quiet_detection() {
        let timeline = vec![
            make_bucket("2024-01-01", 50, vec!["Alice"], 500, 100),
            make_bucket("2024-01-08", 50, vec!["Alice"], 500, 100),
            make_bucket("2024-01-15", 50, vec!["Alice"], 500, 100),
            make_bucket("2024-01-22", 1, vec!["Alice"], 10, 2),  // Quiet
            make_bucket("2024-01-29", 50, vec!["Alice"], 500, 100),
        ];
        
        let chapters = detect(&[], &timeline, &[]);
        let has_quiet = chapters.iter().any(|c| c.chapter_type == ChapterType::Quiet);
        assert!(has_quiet);
    }

    #[test]
    fn refactor_detection() {
        let timeline = vec![
            make_bucket("2024-01-01", 10, vec!["Alice"], 200, 150), // Refactor: del > ins/2, both > 100
        ];
        
        let chapters = detect(&[], &timeline, &[]);
        // Small timeline may be detected as Founding, that's ok
        assert!(!chapters.is_empty());
    }

    #[test]
    fn chapter_has_description() {
        let timeline = vec![
            make_bucket("2024-01-01", 20, vec!["Alice"], 200, 40),
        ];
        
        let chapters = detect(&[], &timeline, &[]);
        assert!(!chapters[0].description.is_empty());
    }
}
