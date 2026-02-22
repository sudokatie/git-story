use serde::Serialize;
use std::collections::HashMap;
use crate::git::Commit;

#[derive(Debug, Clone, Serialize)]
pub struct Contributor {
    pub name: String,
    pub email: String,
    pub commits: usize,
    pub insertions: usize,
    pub deletions: usize,
    pub first_commit: String,
    pub last_commit: String,
}

pub fn analyze(commits: &[Commit]) -> Vec<Contributor> {
    let mut by_email: HashMap<String, ContributorBuilder> = HashMap::new();
    
    for commit in commits {
        let email = normalize_email(&commit.author_email);
        
        let builder = by_email.entry(email.clone()).or_insert_with(|| {
            ContributorBuilder {
                name: commit.author_name.clone(),
                email,
                commits: 0,
                insertions: 0,
                deletions: 0,
                first_commit: commit.commit_date.to_rfc3339(),
                last_commit: commit.commit_date.to_rfc3339(),
            }
        });
        
        builder.commits += 1;
        builder.insertions += commit.diff_stats.insertions;
        builder.deletions += commit.diff_stats.deletions;
        
        // Update dates (commits are in reverse chronological order)
        builder.first_commit = commit.commit_date.to_rfc3339();
    }
    
    let mut contributors: Vec<Contributor> = by_email
        .into_values()
        .map(|b| b.build())
        .collect();
    
    contributors.sort_by(|a, b| b.commits.cmp(&a.commits));
    contributors
}

fn normalize_email(email: &str) -> String {
    let email = email.to_lowercase();
    
    // Handle GitHub noreply emails
    if email.contains("noreply.github.com") {
        if let Some(user) = email.split('+').nth(1) {
            if let Some(username) = user.split('@').next() {
                return format!("{}@github", username);
            }
        }
    }
    
    email
}

struct ContributorBuilder {
    name: String,
    email: String,
    commits: usize,
    insertions: usize,
    deletions: usize,
    first_commit: String,
    last_commit: String,
}

impl ContributorBuilder {
    fn build(self) -> Contributor {
        Contributor {
            name: self.name,
            email: self.email,
            commits: self.commits,
            insertions: self.insertions,
            deletions: self.deletions,
            first_commit: self.first_commit,
            last_commit: self.last_commit,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{FixedOffset, TimeZone};
    use crate::git::DiffStats;

    fn make_commit(author: &str, email: &str, insertions: usize) -> Commit {
        Commit {
            hash: "abc".into(),
            short_hash: "abc".into(),
            author_name: author.into(),
            author_email: email.into(),
            author_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            committer_name: author.into(),
            committer_email: email.into(),
            commit_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            subject: "test".into(),
            body: None,
            parent_count: 1,
            diff_stats: DiffStats {
                files_changed: 1,
                insertions,
                deletions: 0,
                files: vec![],
            },
        }
    }

    #[test]
    fn single_contributor() {
        let commits = vec![
            make_commit("Alice", "alice@test.com", 10),
            make_commit("Alice", "alice@test.com", 20),
        ];
        
        let contributors = analyze(&commits);
        assert_eq!(contributors.len(), 1);
        assert_eq!(contributors[0].commits, 2);
        assert_eq!(contributors[0].insertions, 30);
    }

    #[test]
    fn multiple_contributors() {
        let commits = vec![
            make_commit("Alice", "alice@test.com", 10),
            make_commit("Bob", "bob@test.com", 20),
        ];
        
        let contributors = analyze(&commits);
        assert_eq!(contributors.len(), 2);
    }

    #[test]
    fn sorted_by_commit_count() {
        let commits = vec![
            make_commit("Alice", "alice@test.com", 10),
            make_commit("Bob", "bob@test.com", 20),
            make_commit("Bob", "bob@test.com", 20),
            make_commit("Bob", "bob@test.com", 20),
        ];
        
        let contributors = analyze(&commits);
        assert_eq!(contributors[0].name, "Bob");
        assert_eq!(contributors[1].name, "Alice");
    }

    #[test]
    fn normalize_github_noreply() {
        let email = "12345+username@users.noreply.github.com";
        let normalized = normalize_email(email);
        assert_eq!(normalized, "username@github");
    }

    #[test]
    fn same_person_different_case() {
        let commits = vec![
            make_commit("Alice", "Alice@Test.com", 10),
            make_commit("alice", "alice@test.com", 20),
        ];
        
        let contributors = analyze(&commits);
        assert_eq!(contributors.len(), 1);
        assert_eq!(contributors[0].commits, 2);
    }
}
