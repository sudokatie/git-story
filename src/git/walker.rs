use chrono::{DateTime, FixedOffset, NaiveDate, Utc};
use crate::error::{Error, Result};
use crate::git::{Repository, Commit, DiffStats};

fn parse_date(input: &str) -> Result<DateTime<FixedOffset>> {
    // Try YYYY-MM-DD format first
    if let Ok(date) = NaiveDate::parse_from_str(input, "%Y-%m-%d") {
        let dt = date.and_hms_opt(0, 0, 0).unwrap();
        return Ok(DateTime::from_naive_utc_and_offset(dt, FixedOffset::east_opt(0).unwrap()));
    }
    
    // Try relative dates
    let now = Utc::now();
    let result = match input.to_lowercase().as_str() {
        "today" => now.date_naive().and_hms_opt(0, 0, 0).unwrap(),
        "yesterday" => (now - chrono::Duration::days(1)).date_naive().and_hms_opt(0, 0, 0).unwrap(),
        _ if input.contains("day") => {
            if let Some(n) = extract_number(input) {
                (now - chrono::Duration::days(n)).date_naive().and_hms_opt(0, 0, 0).unwrap()
            } else {
                return Err(Error::InvalidDate { input: input.to_string() });
            }
        }
        _ if input.contains("week") => {
            if let Some(n) = extract_number(input) {
                (now - chrono::Duration::weeks(n)).date_naive().and_hms_opt(0, 0, 0).unwrap()
            } else {
                return Err(Error::InvalidDate { input: input.to_string() });
            }
        }
        _ if input.contains("month") => {
            if let Some(n) = extract_number(input) {
                (now - chrono::Duration::days(n * 30)).date_naive().and_hms_opt(0, 0, 0).unwrap()
            } else {
                return Err(Error::InvalidDate { input: input.to_string() });
            }
        }
        _ if input.contains("year") => {
            if let Some(n) = extract_number(input) {
                (now - chrono::Duration::days(n * 365)).date_naive().and_hms_opt(0, 0, 0).unwrap()
            } else {
                return Err(Error::InvalidDate { input: input.to_string() });
            }
        }
        _ => return Err(Error::InvalidDate { input: input.to_string() }),
    };
    
    Ok(DateTime::from_naive_utc_and_offset(result, FixedOffset::east_opt(0).unwrap()))
}

fn extract_number(s: &str) -> Option<i64> {
    s.split_whitespace()
        .find_map(|word| word.parse::<i64>().ok())
}

pub struct CommitWalker<'repo> {
    repo: &'repo git2::Repository,
    revwalk: git2::Revwalk<'repo>,
    path_filter: Vec<String>,
    author_filter: Vec<String>,
    since: Option<DateTime<FixedOffset>>,
    until: Option<DateTime<FixedOffset>>,
}

impl<'repo> CommitWalker<'repo> {
    pub fn new(repo: &'repo Repository, branch: Option<&str>) -> Result<Self> {
        let inner = repo.inner();
        let mut revwalk = inner.revwalk()?;
        
        let start = if let Some(branch_name) = branch {
            inner
                .find_branch(branch_name, git2::BranchType::Local)?
                .get()
                .target()
                .ok_or_else(|| Error::NoCommits { reason: Some("branch has no target".into()) })?
        } else {
            inner.head()?.target()
                .ok_or_else(|| Error::NoCommits { reason: Some("HEAD has no target".into()) })?
        };
        
        revwalk.push(start)?;
        revwalk.set_sorting(git2::Sort::TIME)?;
        
        Ok(Self {
            repo: inner,
            revwalk,
            path_filter: Vec::new(),
            author_filter: Vec::new(),
            since: None,
            until: None,
        })
    }

    pub fn with_path_filter(mut self, paths: &[String]) -> Self {
        self.path_filter = paths.to_vec();
        self
    }

    pub fn with_author_filter(mut self, authors: &[String]) -> Self {
        self.author_filter = authors.to_vec();
        self
    }

    pub fn with_since(mut self, since: &str) -> Result<Self> {
        self.since = Some(parse_date(since)?);
        Ok(self)
    }

    pub fn with_until(mut self, until: &str) -> Result<Self> {
        self.until = Some(parse_date(until)?);
        Ok(self)
    }

    fn matches_path(&self, commit: &git2::Commit) -> bool {
        if self.path_filter.is_empty() {
            return true;
        }
        
        let stats = DiffStats::from_commit(self.repo, commit);
        for file in &stats.files {
            for pattern in &self.path_filter {
                if file.starts_with(pattern) || file.contains(pattern) {
                    return true;
                }
            }
        }
        false
    }

    fn matches_author(&self, commit: &git2::Commit) -> bool {
        if self.author_filter.is_empty() {
            return true;
        }
        
        let author_name = commit.author().name().unwrap_or("").to_lowercase();
        let author_email = commit.author().email().unwrap_or("").to_lowercase();
        
        for pattern in &self.author_filter {
            let pattern_lower = pattern.to_lowercase();
            if author_name.contains(&pattern_lower) || author_email.contains(&pattern_lower) {
                return true;
            }
        }
        false
    }

    fn matches_date(&self, commit: &git2::Commit) -> bool {
        let commit_time = commit.time().seconds();
        
        if let Some(since) = &self.since {
            if commit_time < since.timestamp() {
                return false;
            }
        }
        
        if let Some(until) = &self.until {
            if commit_time > until.timestamp() {
                return false;
            }
        }
        
        true
    }
}

impl Iterator for CommitWalker<'_> {
    type Item = Result<Commit>;
    
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let oid = match self.revwalk.next() {
                Some(Ok(oid)) => oid,
                Some(Err(e)) => return Some(Err(e.into())),
                None => return None,
            };

            let commit = match self.repo.find_commit(oid) {
                Ok(c) => c,
                Err(e) => return Some(Err(e.into())),
            };

            if !self.matches_date(&commit) {
                continue;
            }

            if !self.matches_author(&commit) {
                continue;
            }

            if !self.matches_path(&commit) {
                continue;
            }

            let stats = DiffStats::from_commit(self.repo, &commit);
            return Some(Ok(Commit::from_git2(&commit, stats)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    fn create_test_repo() -> (TempDir, Repository) {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        
        let sig = git2::Signature::now("Test", "test@test.com").unwrap();
        
        // Create initial commit
        {
            fs::write(dir.path().join("README.md"), "# Test").unwrap();
            let mut index = repo.index().unwrap();
            index.add_path(std::path::Path::new("README.md")).unwrap();
            index.write().unwrap();
            let tree_id = index.write_tree().unwrap();
            let tree = repo.find_tree(tree_id).unwrap();
            repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[]).unwrap();
        }
        
        // Create second commit
        {
            fs::create_dir_all(dir.path().join("src")).unwrap();
            fs::write(dir.path().join("src/main.rs"), "fn main() {}").unwrap();
            let mut index = repo.index().unwrap();
            index.add_path(std::path::Path::new("src/main.rs")).unwrap();
            index.write().unwrap();
            let tree_id = index.write_tree().unwrap();
            let tree = repo.find_tree(tree_id).unwrap();
            let head = repo.head().unwrap().peel_to_commit().unwrap();
            repo.commit(Some("HEAD"), &sig, &sig, "Add main", &tree, &[&head]).unwrap();
        }

        drop(repo);
        let repo = Repository::open(dir.path()).unwrap();
        (dir, repo)
    }

    #[test]
    fn walk_all_commits() {
        let (_dir, repo) = create_test_repo();
        let walker = CommitWalker::new(&repo, None).unwrap();
        let commits: Vec<_> = walker.collect();
        assert_eq!(commits.len(), 2);
    }

    #[test]
    fn commits_in_reverse_chronological_order() {
        let (_dir, repo) = create_test_repo();
        let walker = CommitWalker::new(&repo, None).unwrap();
        let commits: Vec<_> = walker.filter_map(|r| r.ok()).collect();
        
        assert_eq!(commits.len(), 2);
        assert_eq!(commits[0].subject, "Add main");
        assert_eq!(commits[1].subject, "Initial commit");
    }

    #[test]
    fn filter_by_author() {
        let (_dir, repo) = create_test_repo();
        let walker = CommitWalker::new(&repo, None)
            .unwrap()
            .with_author_filter(&["Test".to_string()]);
        let commits: Vec<_> = walker.filter_map(|r| r.ok()).collect();
        assert_eq!(commits.len(), 2);
    }

    #[test]
    fn filter_by_author_no_match() {
        let (_dir, repo) = create_test_repo();
        let walker = CommitWalker::new(&repo, None)
            .unwrap()
            .with_author_filter(&["Nobody".to_string()]);
        let commits: Vec<_> = walker.filter_map(|r| r.ok()).collect();
        assert_eq!(commits.len(), 0);
    }

    #[test]
    fn parse_date_iso() {
        let date = parse_date("2024-01-15").unwrap();
        assert_eq!(date.date_naive().to_string(), "2024-01-15");
    }

    #[test]
    fn parse_date_relative_days() {
        let result = parse_date("7 days ago");
        assert!(result.is_ok());
    }

    #[test]
    fn parse_date_relative_weeks() {
        let result = parse_date("2 weeks ago");
        assert!(result.is_ok());
    }

    #[test]
    fn parse_date_relative_months() {
        let result = parse_date("3 months ago");
        assert!(result.is_ok());
    }

    #[test]
    fn parse_date_relative_years() {
        let result = parse_date("1 year ago");
        assert!(result.is_ok());
    }

    #[test]
    fn parse_date_invalid() {
        let result = parse_date("not-a-date");
        assert!(result.is_err());
    }

    #[test]
    fn parse_date_today() {
        let result = parse_date("today");
        assert!(result.is_ok());
    }

    #[test]
    fn parse_date_yesterday() {
        let result = parse_date("yesterday");
        assert!(result.is_ok());
    }
}
