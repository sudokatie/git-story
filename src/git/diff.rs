use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
pub struct DiffStats {
    pub files_changed: usize,
    pub insertions: usize,
    pub deletions: usize,
    pub files: Vec<String>,
}

impl DiffStats {
    pub fn from_commit(repo: &git2::Repository, commit: &git2::Commit) -> Self {
        let tree = match commit.tree() {
            Ok(t) => t,
            Err(_) => return Self::default(),
        };

        let parent_tree = commit.parent(0).ok().and_then(|p| p.tree().ok());
        
        let diff = match repo.diff_tree_to_tree(parent_tree.as_ref(), Some(&tree), None) {
            Ok(d) => d,
            Err(_) => return Self::default(),
        };

        let stats = match diff.stats() {
            Ok(s) => s,
            Err(_) => return Self::default(),
        };

        let mut files = Vec::new();
        let _ = diff.foreach(
            &mut |delta, _| {
                if let Some(path) = delta.new_file().path() {
                    files.push(path.to_string_lossy().to_string());
                }
                true
            },
            None, None, None,
        );

        Self {
            files_changed: stats.files_changed(),
            insertions: stats.insertions(),
            deletions: stats.deletions(),
            files,
        }
    }

    pub fn empty() -> Self {
        Self::default()
    }

    pub fn total_lines(&self) -> usize {
        self.insertions + self.deletions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    fn create_repo_with_commits() -> (TempDir, git2::Repository) {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        
        // Initial commit
        let sig = git2::Signature::now("Test", "test@test.com").unwrap();
        {
            let mut index = repo.index().unwrap();
            let tree_id = index.write_tree().unwrap();
            let tree = repo.find_tree(tree_id).unwrap();
            repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[]).unwrap();
        }
        
        // Add a file and commit
        fs::write(dir.path().join("test.txt"), "hello world\n").unwrap();
        {
            let mut index = repo.index().unwrap();
            index.add_path(std::path::Path::new("test.txt")).unwrap();
            index.write().unwrap();
            let tree_id = index.write_tree().unwrap();
            let tree = repo.find_tree(tree_id).unwrap();
            let head = repo.head().unwrap().peel_to_commit().unwrap();
            repo.commit(Some("HEAD"), &sig, &sig, "Add test file", &tree, &[&head]).unwrap();
        }
        
        (dir, repo)
    }

    #[test]
    fn empty_stats() {
        let stats = DiffStats::empty();
        assert_eq!(stats.files_changed, 0);
        assert_eq!(stats.insertions, 0);
        assert_eq!(stats.deletions, 0);
        assert!(stats.files.is_empty());
    }

    #[test]
    fn total_lines() {
        let stats = DiffStats {
            files_changed: 1,
            insertions: 10,
            deletions: 5,
            files: vec![],
        };
        assert_eq!(stats.total_lines(), 15);
    }

    #[test]
    fn from_commit_with_changes() {
        let (_dir, repo) = create_repo_with_commits();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        let stats = DiffStats::from_commit(&repo, &head);
        
        assert_eq!(stats.files_changed, 1);
        assert!(stats.insertions > 0);
        assert!(stats.files.contains(&"test.txt".to_string()));
    }

    #[test]
    fn from_initial_commit() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        
        let sig = git2::Signature::now("Test", "test@test.com").unwrap();
        let tree_id = repo.index().unwrap().write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "Initial", &tree, &[]).unwrap();
        
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        let stats = DiffStats::from_commit(&repo, &head);
        
        // Initial commit has no parent, should return empty or handle gracefully
        assert_eq!(stats.files_changed, 0);
    }

    #[test]
    fn default_is_empty() {
        let stats = DiffStats::default();
        assert_eq!(stats.total_lines(), 0);
    }
}
