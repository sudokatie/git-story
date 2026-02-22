use chrono::{DateTime, FixedOffset, TimeZone};
use lazy_static::lazy_static;
use regex::Regex;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Tag {
    pub name: String,
    pub target_hash: String,
    pub date: DateTime<FixedOffset>,
    pub tagger: Option<String>,
    pub message: Option<String>,
    pub is_annotated: bool,
}

impl Tag {
    pub fn is_release(&self) -> bool {
        lazy_static! {
            static ref RE: Regex = Regex::new(r"^v?[0-9]+\.[0-9]+(\.[0-9]+)?(-.*)?$").unwrap();
        }
        RE.is_match(&self.name)
    }
}

pub fn list_tags(repo: &git2::Repository) -> Vec<Tag> {
    let mut tags = Vec::new();
    
    let _ = repo.tag_foreach(|oid, name| {
        let name = String::from_utf8_lossy(name)
            .trim_start_matches("refs/tags/")
            .to_string();
        
        if let Ok(tag) = extract_tag(repo, oid, &name) {
            tags.push(tag);
        }
        true
    });
    
    tags.sort_by(|a, b| b.date.cmp(&a.date));
    tags
}

fn extract_tag(repo: &git2::Repository, oid: git2::Oid, name: &str) -> Result<Tag, git2::Error> {
    // Try to get annotated tag first
    if let Ok(tag_obj) = repo.find_tag(oid) {
        let tagger = tag_obj.tagger();
        let date = tagger.as_ref()
            .map(|t| git_time_to_chrono(&t.when()))
            .unwrap_or_else(|| FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap());
        
        return Ok(Tag {
            name: name.to_string(),
            target_hash: tag_obj.target_id().to_string(),
            date,
            tagger: tagger.as_ref().and_then(|t| t.name().map(String::from)),
            message: tag_obj.message().map(String::from),
            is_annotated: true,
        });
    }
    
    // Lightweight tag - points directly to commit
    let commit = repo.find_commit(oid)?;
    let date = git_time_to_chrono(&commit.committer().when());
    
    Ok(Tag {
        name: name.to_string(),
        target_hash: oid.to_string(),
        date,
        tagger: None,
        message: None,
        is_annotated: false,
    })
}

fn git_time_to_chrono(time: &git2::Time) -> DateTime<FixedOffset> {
    let offset_minutes = time.offset_minutes();
    let offset = FixedOffset::east_opt(offset_minutes * 60).unwrap_or(FixedOffset::east_opt(0).unwrap());
    offset.timestamp_opt(time.seconds(), 0).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_release_semver() {
        let tag = Tag {
            name: "1.2.3".to_string(),
            target_hash: "abc".to_string(),
            date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            tagger: None,
            message: None,
            is_annotated: false,
        };
        assert!(tag.is_release());
    }

    #[test]
    fn is_release_with_v() {
        let tag = Tag {
            name: "v1.0.0".to_string(),
            target_hash: "abc".to_string(),
            date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            tagger: None,
            message: None,
            is_annotated: false,
        };
        assert!(tag.is_release());
    }

    #[test]
    fn is_release_two_part() {
        let tag = Tag {
            name: "v2.0".to_string(),
            target_hash: "abc".to_string(),
            date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            tagger: None,
            message: None,
            is_annotated: false,
        };
        assert!(tag.is_release());
    }

    #[test]
    fn is_release_prerelease() {
        let tag = Tag {
            name: "v2.0.0-beta.1".to_string(),
            target_hash: "abc".to_string(),
            date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            tagger: None,
            message: None,
            is_annotated: false,
        };
        assert!(tag.is_release());
    }

    #[test]
    fn not_release_random() {
        let tag = Tag {
            name: "feature-branch".to_string(),
            target_hash: "abc".to_string(),
            date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            tagger: None,
            message: None,
            is_annotated: false,
        };
        assert!(!tag.is_release());
    }

    #[test]
    fn not_release_date() {
        let tag = Tag {
            name: "2024-01-15".to_string(),
            target_hash: "abc".to_string(),
            date: FixedOffset::east_opt(0).unwrap().timestamp_opt(0, 0).unwrap(),
            tagger: None,
            message: None,
            is_annotated: false,
        };
        assert!(!tag.is_release());
    }
}
