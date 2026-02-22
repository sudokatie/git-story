use serde::Serialize;
use crate::git::Commit;
use crate::git::refs::Tag;

#[derive(Debug, Clone, Serialize)]
pub struct Release {
    pub version: String,
    pub date: String,
    pub commits_since_last: usize,
    pub insertions: usize,
    pub deletions: usize,
    pub highlights: Vec<String>,
}

pub fn analyze(commits: &[Commit], tags: &[Tag]) -> Vec<Release> {
    let release_tags: Vec<&Tag> = tags.iter().filter(|t| t.is_release()).collect();
    
    if release_tags.is_empty() {
        return Vec::new();
    }
    
    let mut releases = Vec::new();
    
    for (i, tag) in release_tags.iter().enumerate() {
        let prev_tag = if i + 1 < release_tags.len() {
            Some(release_tags[i + 1])
        } else {
            None
        };
        
        let commits_in_release = count_commits_between(commits, prev_tag, tag);
        let (insertions, deletions) = sum_changes(&commits_in_release);
        let highlights = extract_highlights(&commits_in_release);
        
        releases.push(Release {
            version: tag.name.clone(),
            date: tag.date.to_rfc3339(),
            commits_since_last: commits_in_release.len(),
            insertions,
            deletions,
            highlights,
        });
    }
    
    releases
}

fn count_commits_between<'a>(
    commits: &'a [Commit],
    from: Option<&Tag>,
    to: &Tag,
) -> Vec<&'a Commit> {
    let to_time = to.date.timestamp();
    let from_time = from.map(|t| t.date.timestamp()).unwrap_or(0);
    
    commits
        .iter()
        .filter(|c| {
            let commit_time = c.commit_date.timestamp();
            commit_time <= to_time && commit_time > from_time
        })
        .collect()
}

fn sum_changes(commits: &[&Commit]) -> (usize, usize) {
    let insertions = commits.iter().map(|c| c.diff_stats.insertions).sum();
    let deletions = commits.iter().map(|c| c.diff_stats.deletions).sum();
    (insertions, deletions)
}

fn extract_highlights(commits: &[&Commit]) -> Vec<String> {
    let mut highlights = Vec::new();
    
    // Group by conventional type
    let mut features = Vec::new();
    let mut fixes = Vec::new();
    
    for commit in commits {
        match commit.conventional_type() {
            Some("feat") => features.push(commit.subject.clone()),
            Some("fix") => fixes.push(commit.subject.clone()),
            _ => {}
        }
    }
    
    // Take top highlights
    highlights.extend(features.into_iter().take(3));
    highlights.extend(fixes.into_iter().take(2));
    
    highlights
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{FixedOffset, TimeZone};
    use crate::git::DiffStats;

    fn make_commit(subject: &str, timestamp: i64) -> Commit {
        Commit {
            hash: "abc".into(),
            short_hash: "abc".into(),
            author_name: "Test".into(),
            author_email: "test@test.com".into(),
            author_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(timestamp, 0).unwrap(),
            committer_name: "Test".into(),
            committer_email: "test@test.com".into(),
            commit_date: FixedOffset::east_opt(0).unwrap().timestamp_opt(timestamp, 0).unwrap(),
            subject: subject.into(),
            body: None,
            parent_count: 1,
            diff_stats: DiffStats::default(),
        }
    }

    fn make_tag(name: &str, timestamp: i64) -> Tag {
        Tag {
            name: name.into(),
            target_hash: "abc".into(),
            date: FixedOffset::east_opt(0).unwrap().timestamp_opt(timestamp, 0).unwrap(),
            tagger: None,
            message: None,
            is_annotated: false,
        }
    }

    #[test]
    fn no_tags_no_releases() {
        let commits = vec![make_commit("test", 1000)];
        let releases = analyze(&commits, &[]);
        assert!(releases.is_empty());
    }

    #[test]
    fn single_release() {
        let commits = vec![
            make_commit("feat: add feature", 900),
            make_commit("fix: bug fix", 800),
        ];
        let tags = vec![make_tag("v1.0.0", 1000)];
        
        let releases = analyze(&commits, &tags);
        assert_eq!(releases.len(), 1);
        assert_eq!(releases[0].version, "v1.0.0");
        assert_eq!(releases[0].commits_since_last, 2);
    }

    #[test]
    fn highlights_extracted() {
        let commits = vec![
            make_commit("feat: add login", 900),
            make_commit("feat: add signup", 850),
            make_commit("fix: resolve crash", 800),
        ];
        let tags = vec![make_tag("v1.0.0", 1000)];
        
        let releases = analyze(&commits, &tags);
        assert!(!releases[0].highlights.is_empty());
    }

    #[test]
    fn non_release_tags_ignored() {
        let commits = vec![make_commit("test", 900)];
        let tags = vec![
            make_tag("v1.0.0", 1000),
            make_tag("feature-branch", 950),
        ];
        
        let releases = analyze(&commits, &tags);
        assert_eq!(releases.len(), 1);
    }
}
