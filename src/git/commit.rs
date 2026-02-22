use chrono::{DateTime, FixedOffset, TimeZone};
use serde::Serialize;
use crate::git::diff::DiffStats;

#[derive(Debug, Clone, Serialize)]
pub struct Commit {
    pub hash: String,
    pub short_hash: String,
    pub author_name: String,
    pub author_email: String,
    pub author_date: DateTime<FixedOffset>,
    pub committer_name: String,
    pub committer_email: String,
    pub commit_date: DateTime<FixedOffset>,
    pub subject: String,
    pub body: Option<String>,
    pub parent_count: usize,
    pub diff_stats: DiffStats,
}

impl Commit {
    pub fn from_git2(commit: &git2::Commit, stats: DiffStats) -> Self {
        let author = commit.author();
        let committer = commit.committer();
        
        let message = commit.message().unwrap_or("");
        let (subject, body) = Self::split_message(message);

        Self {
            hash: commit.id().to_string(),
            short_hash: commit.id().to_string()[..7].to_string(),
            author_name: author.name().unwrap_or("Unknown").to_string(),
            author_email: author.email().unwrap_or("").to_string(),
            author_date: Self::git_time_to_chrono(&author.when()),
            committer_name: committer.name().unwrap_or("Unknown").to_string(),
            committer_email: committer.email().unwrap_or("").to_string(),
            commit_date: Self::git_time_to_chrono(&committer.when()),
            subject,
            body,
            parent_count: commit.parent_count(),
            diff_stats: stats,
        }
    }

    fn split_message(message: &str) -> (String, Option<String>) {
        let mut lines = message.lines();
        let subject = lines.next().unwrap_or("").to_string();
        
        // Skip blank line after subject
        lines.next();
        
        let body: String = lines.collect::<Vec<_>>().join("\n");
        let body = if body.trim().is_empty() { None } else { Some(body) };
        
        (subject, body)
    }

    fn git_time_to_chrono(time: &git2::Time) -> DateTime<FixedOffset> {
        let offset_minutes = time.offset_minutes();
        let offset = FixedOffset::east_opt(offset_minutes * 60).unwrap_or(FixedOffset::east_opt(0).unwrap());
        offset.timestamp_opt(time.seconds(), 0).unwrap()
    }

    pub fn is_merge(&self) -> bool {
        self.parent_count > 1
    }

    pub fn conventional_type(&self) -> Option<&str> {
        let subject = &self.subject;
        let colon_pos = subject.find(':')?;
        let prefix = &subject[..colon_pos];
        
        let type_part = if let Some(paren) = prefix.find('(') {
            &prefix[..paren]
        } else {
            prefix
        };

        match type_part {
            "feat" | "fix" | "docs" | "style" | "refactor" |
            "perf" | "test" | "build" | "ci" | "chore" | "revert" => Some(type_part),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_message_subject_only() {
        let (subject, body) = Commit::split_message("Just a subject");
        assert_eq!(subject, "Just a subject");
        assert!(body.is_none());
    }

    #[test]
    fn split_message_with_body() {
        let msg = "Subject line\n\nBody paragraph one.\n\nBody paragraph two.";
        let (subject, body) = Commit::split_message(msg);
        assert_eq!(subject, "Subject line");
        assert!(body.is_some());
        assert!(body.unwrap().contains("Body paragraph"));
    }

    #[test]
    fn conventional_feat() {
        let commit = Commit {
            hash: "abc".into(),
            short_hash: "abc".into(),
            author_name: "Test".into(),
            author_email: "test@test.com".into(),
            author_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            committer_name: "Test".into(),
            committer_email: "test@test.com".into(),
            commit_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            subject: "feat: add new feature".into(),
            body: None,
            parent_count: 1,
            diff_stats: DiffStats::default(),
        };
        assert_eq!(commit.conventional_type(), Some("feat"));
    }

    #[test]
    fn conventional_fix_with_scope() {
        let commit = Commit {
            hash: "abc".into(),
            short_hash: "abc".into(),
            author_name: "Test".into(),
            author_email: "test@test.com".into(),
            author_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            committer_name: "Test".into(),
            committer_email: "test@test.com".into(),
            commit_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            subject: "fix(auth): resolve login issue".into(),
            body: None,
            parent_count: 1,
            diff_stats: DiffStats::default(),
        };
        assert_eq!(commit.conventional_type(), Some("fix"));
    }

    #[test]
    fn conventional_none_for_regular() {
        let commit = Commit {
            hash: "abc".into(),
            short_hash: "abc".into(),
            author_name: "Test".into(),
            author_email: "test@test.com".into(),
            author_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            committer_name: "Test".into(),
            committer_email: "test@test.com".into(),
            commit_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            subject: "Add feature".into(),
            body: None,
            parent_count: 1,
            diff_stats: DiffStats::default(),
        };
        assert_eq!(commit.conventional_type(), None);
    }

    #[test]
    fn is_merge_true() {
        let commit = Commit {
            hash: "abc".into(),
            short_hash: "abc".into(),
            author_name: "Test".into(),
            author_email: "test@test.com".into(),
            author_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            committer_name: "Test".into(),
            committer_email: "test@test.com".into(),
            commit_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            subject: "Merge branch".into(),
            body: None,
            parent_count: 2,
            diff_stats: DiffStats::default(),
        };
        assert!(commit.is_merge());
    }

    #[test]
    fn is_merge_false() {
        let commit = Commit {
            hash: "abc".into(),
            short_hash: "abc".into(),
            author_name: "Test".into(),
            author_email: "test@test.com".into(),
            author_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            committer_name: "Test".into(),
            committer_email: "test@test.com".into(),
            commit_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            subject: "Regular commit".into(),
            body: None,
            parent_count: 1,
            diff_stats: DiffStats::default(),
        };
        assert!(!commit.is_merge());
    }
}
