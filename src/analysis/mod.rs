pub mod temporal;
pub mod chapters;
pub mod contributors;
pub mod releases;

pub use temporal::{BucketSize, TimeBucket};
pub use chapters::Chapter;
pub use contributors::Contributor;
pub use releases::Release;

use serde::Serialize;
use crate::git::Commit;
use crate::git::refs::Tag;

#[derive(Debug, Clone, Serialize)]
pub struct Story {
    pub name: String,
    pub total_commits: usize,
    pub total_contributors: usize,
    pub first_commit_date: String,
    pub last_commit_date: String,
    pub timeline: Vec<TimeBucket>,
    pub contributors: Vec<Contributor>,
    pub chapters: Vec<Chapter>,
    pub releases: Vec<Release>,
}

impl Story {
    pub fn analyze(name: &str, commits: Vec<Commit>) -> Self {
        Self::analyze_with_tags(name, commits, Vec::new())
    }

    pub fn analyze_with_tags(name: &str, commits: Vec<Commit>, tags: Vec<Tag>) -> Self {
        if commits.is_empty() {
            return Self::empty(name);
        }

        let first_date = commits.last().map(|c| c.commit_date.to_rfc3339()).unwrap_or_default();
        let last_date = commits.first().map(|c| c.commit_date.to_rfc3339()).unwrap_or_default();

        let timeline = temporal::bucket_commits(&commits, None);
        let contributors = contributors::analyze(&commits);
        let chapters = chapters::detect(&commits, &timeline, &tags);
        let releases = releases::analyze(&commits, &tags);

        Self {
            name: name.to_string(),
            total_commits: commits.len(),
            total_contributors: contributors.len(),
            first_commit_date: first_date,
            last_commit_date: last_date,
            timeline,
            contributors,
            chapters,
            releases,
        }
    }

    fn empty(name: &str) -> Self {
        Self {
            name: name.to_string(),
            total_commits: 0,
            total_contributors: 0,
            first_commit_date: String::new(),
            last_commit_date: String::new(),
            timeline: Vec::new(),
            contributors: Vec::new(),
            chapters: Vec::new(),
            releases: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_commits() {
        let story = Story::analyze("test", vec![]);
        assert_eq!(story.total_commits, 0);
        assert_eq!(story.total_contributors, 0);
    }
}
