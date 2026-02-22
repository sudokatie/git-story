use std::path::{Path, PathBuf};
use crate::error::{Error, Result};

pub struct Repository {
    inner: git2::Repository,
    name: String,
    path: PathBuf,
}

impl Repository {
    pub fn open(path: &Path) -> Result<Self> {
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        
        let inner = git2::Repository::open(&canonical).map_err(|_| Error::NotARepository {
            path: canonical.clone(),
        })?;

        let name = Self::detect_name(&inner, &canonical);

        Ok(Self {
            inner,
            name,
            path: canonical,
        })
    }

    fn detect_name(repo: &git2::Repository, path: &Path) -> String {
        if let Ok(remote) = repo.find_remote("origin") {
            if let Some(url) = remote.url() {
                if let Some(name) = Self::name_from_url(url) {
                    return name;
                }
            }
        }

        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string()
    }

    fn name_from_url(url: &str) -> Option<String> {
        let name = url
            .rsplit('/')
            .next()?
            .trim_end_matches(".git");
        
        if name.is_empty() {
            None
        } else {
            Some(name.to_string())
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn inner(&self) -> &git2::Repository {
        &self.inner
    }

    pub fn is_bare(&self) -> bool {
        self.inner.is_bare()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_repo() -> (TempDir, git2::Repository) {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        
        // Create initial commit
        {
            let sig = git2::Signature::now("Test", "test@test.com").unwrap();
            let tree_id = repo.index().unwrap().write_tree().unwrap();
            let tree = repo.find_tree(tree_id).unwrap();
            repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[]).unwrap();
        }
        
        (dir, repo)
    }

    #[test]
    fn open_valid_repo() {
        let (dir, _) = create_test_repo();
        let repo = Repository::open(dir.path()).unwrap();
        assert!(!repo.is_bare());
    }

    #[test]
    fn open_non_existent_path() {
        let result = Repository::open(Path::new("/nonexistent/path/to/repo"));
        assert!(result.is_err());
    }

    #[test]
    fn open_non_repo_directory() {
        let dir = TempDir::new().unwrap();
        let result = Repository::open(dir.path());
        assert!(result.is_err());
    }

    #[test]
    fn name_from_directory() {
        let (dir, _) = create_test_repo();
        let repo = Repository::open(dir.path()).unwrap();
        assert!(!repo.name().is_empty());
    }

    #[test]
    fn name_from_url_https() {
        let name = Repository::name_from_url("https://github.com/user/repo.git");
        assert_eq!(name, Some("repo".to_string()));
    }

    #[test]
    fn name_from_url_ssh() {
        let name = Repository::name_from_url("git@github.com:user/repo.git");
        assert_eq!(name, Some("repo".to_string()));
    }

    #[test]
    fn name_from_url_no_extension() {
        let name = Repository::name_from_url("https://github.com/user/repo");
        assert_eq!(name, Some("repo".to_string()));
    }
}
