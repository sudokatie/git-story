use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;
use std::fs;

fn create_test_repo() -> TempDir {
    let dir = TempDir::new().unwrap();
    let repo = git2::Repository::init(dir.path()).unwrap();
    
    let sig = git2::Signature::now("Test Author", "test@example.com").unwrap();
    
    // Create initial commit
    {
        fs::write(dir.path().join("README.md"), "# Test Project\n").unwrap();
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
        fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(std::path::Path::new("src/main.rs")).unwrap();
        index.write().unwrap();
        let tree_id = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "feat: add main function", &tree, &[&head]).unwrap();
    }
    
    // Create third commit
    {
        fs::write(dir.path().join("src/lib.rs"), "pub fn hello() {}\n").unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(std::path::Path::new("src/lib.rs")).unwrap();
        index.write().unwrap();
        let tree_id = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "fix: add library", &tree, &[&head]).unwrap();
    }
    
    dir
}

fn git_story() -> Command {
    Command::cargo_bin("git-story").unwrap()
}

#[test]
fn help_shows_usage() {
    git_story()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Turn your repo's history into a story"));
}

#[test]
fn version_shows_number() {
    git_story()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("0.1.0"));
}

#[test]
fn summary_shows_stats() {
    let dir = create_test_repo();
    
    git_story()
        .arg("summary")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Commits: 3"))
        .stdout(predicate::str::contains("Contributors: 1"));
}

#[test]
fn summary_quiet_mode() {
    let dir = create_test_repo();
    
    git_story()
        .arg("-q")
        .arg("summary")
        .arg(dir.path())
        .assert()
        .success()
        .stderr(predicate::str::is_empty());
}

#[test]
fn contributors_lists_authors() {
    let dir = create_test_repo();
    
    git_story()
        .arg("contributors")
        .arg(dir.path())
        .assert()
        .success()
        .stdout(predicate::str::contains("Test Author"));
}

#[test]
fn contributors_json_format() {
    let dir = create_test_repo();
    
    git_story()
        .arg("contributors")
        .arg(dir.path())
        .arg("-f")
        .arg("json")
        .assert()
        .success()
        .stdout(predicate::str::contains("\"name\""))
        .stdout(predicate::str::contains("\"commits\""));
}

#[test]
fn chapters_shows_output() {
    let dir = create_test_repo();
    
    git_story()
        .arg("chapters")
        .arg(dir.path())
        .assert()
        .success();
}

#[test]
fn chapters_json_format() {
    let dir = create_test_repo();
    
    git_story()
        .arg("chapters")
        .arg(dir.path())
        .arg("-f")
        .arg("json")
        .assert()
        .success()
        .stdout(predicate::str::starts_with("["));
}

#[test]
fn analyze_creates_html_file() {
    let dir = create_test_repo();
    let output = dir.path().join("story.html");
    
    git_story()
        .arg("analyze")
        .arg(dir.path())
        .arg("-o")
        .arg(&output)
        .assert()
        .success();
    
    assert!(output.exists());
    let content = fs::read_to_string(&output).unwrap();
    assert!(content.contains("<!DOCTYPE html>"));
}

#[test]
fn analyze_creates_json_file() {
    let dir = create_test_repo();
    let output = dir.path().join("story.json");
    
    git_story()
        .arg("analyze")
        .arg(dir.path())
        .arg("-o")
        .arg(&output)
        .arg("-f")
        .arg("json")
        .assert()
        .success();
    
    assert!(output.exists());
    let content = fs::read_to_string(&output).unwrap();
    let json: serde_json::Value = serde_json::from_str(&content).unwrap();
    assert!(json.get("name").is_some());
}

#[test]
fn analyze_creates_markdown_file() {
    let dir = create_test_repo();
    let output = dir.path().join("story.md");
    
    git_story()
        .arg("analyze")
        .arg(dir.path())
        .arg("-o")
        .arg(&output)
        .arg("-f")
        .arg("markdown")
        .assert()
        .success();
    
    assert!(output.exists());
    let content = fs::read_to_string(&output).unwrap();
    assert!(content.contains("# "));
}

#[test]
fn analyze_creates_svg_file() {
    let dir = create_test_repo();
    let output = dir.path().join("story.svg");
    
    git_story()
        .arg("analyze")
        .arg(dir.path())
        .arg("-o")
        .arg(&output)
        .arg("-f")
        .arg("svg")
        .assert()
        .success();
    
    assert!(output.exists());
    let content = fs::read_to_string(&output).unwrap();
    assert!(content.contains("<svg"));
}

#[test]
fn init_creates_config() {
    let dir = TempDir::new().unwrap();
    let config_path = dir.path().join("git-story.toml");
    
    git_story()
        .arg("init")
        .arg(&config_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("Created config file"));
    
    assert!(config_path.exists());
}

#[test]
fn init_no_overwrite_by_default() {
    let dir = TempDir::new().unwrap();
    let config_path = dir.path().join("git-story.toml");
    fs::write(&config_path, "existing").unwrap();
    
    git_story()
        .arg("init")
        .arg(&config_path)
        .assert()
        .success()
        .stdout(predicate::str::contains("already exists"));
    
    assert_eq!(fs::read_to_string(&config_path).unwrap(), "existing");
}

#[test]
fn init_force_overwrites() {
    let dir = TempDir::new().unwrap();
    let config_path = dir.path().join("git-story.toml");
    fs::write(&config_path, "existing").unwrap();
    
    git_story()
        .arg("init")
        .arg(&config_path)
        .arg("--force")
        .assert()
        .success();
    
    let content = fs::read_to_string(&config_path).unwrap();
    assert!(content.contains("[output]"));
}

#[test]
fn non_repo_fails_gracefully() {
    let dir = TempDir::new().unwrap();
    
    git_story()
        .arg("summary")
        .arg(dir.path())
        .assert()
        .failure()
        .stderr(predicate::str::contains("not a git repository"));
}
