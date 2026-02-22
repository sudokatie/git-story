use std::path::Path;
use std::fs;
use crate::cli::args::{Command, OutputFormat, Theme};
use crate::config::Config;
use crate::error::Result;
use crate::git::Repository;
use crate::analysis::Story;
use crate::render;
use crate::progress::ProgressReporter;

pub fn run(command: Command, _config: Option<Config>, quiet: bool, verbose: bool) -> Result<()> {
    let reporter = ProgressReporter::new(quiet, verbose);
    
    match command {
        Command::Analyze { path, output, format, branch, path_filter, author, since, until, title, theme } => {
            run_analyze(&AnalyzeArgs {
                path: &path,
                output: output.as_deref(),
                format,
                branch: branch.as_deref(),
                path_filter: &path_filter,
                author: &author,
                since: since.as_deref(),
                until: until.as_deref(),
                title: title.as_deref(),
                theme,
            }, &reporter)
        }
        Command::Summary { path, branch } => {
            run_summary(&path, branch.as_deref(), &reporter)
        }
        Command::Contributors { path, limit, format } => {
            run_contributors(&path, limit, format, &reporter)
        }
        Command::Chapters { path, format } => {
            run_chapters(&path, format, &reporter)
        }
        Command::Init { path, force } => {
            run_init(&path, force)
        }
    }
}

struct AnalyzeArgs<'a> {
    path: &'a Path,
    output: Option<&'a Path>,
    format: OutputFormat,
    branch: Option<&'a str>,
    path_filter: &'a [String],
    author: &'a [String],
    since: Option<&'a str>,
    theme: Theme,
    until: Option<&'a str>,
    title: Option<&'a str>,
}

fn run_analyze(args: &AnalyzeArgs, reporter: &ProgressReporter) -> Result<()> {
    reporter.start("Opening repository...");
    let repo = Repository::open(args.path)?;
    
    reporter.update("Walking commits...");
    let mut walker = crate::git::CommitWalker::new(&repo, args.branch)?;
    
    // Apply filters
    if !args.path_filter.is_empty() {
        reporter.detail(&format!("Filtering by paths: {:?}", args.path_filter));
        walker = walker.with_path_filter(args.path_filter);
    }
    if !args.author.is_empty() {
        reporter.detail(&format!("Filtering by authors: {:?}", args.author));
        walker = walker.with_author_filter(args.author);
    }
    if let Some(since) = args.since {
        reporter.detail(&format!("Filtering since: {}", since));
        walker = walker.with_since(since)?;
    }
    if let Some(until) = args.until {
        reporter.detail(&format!("Filtering until: {}", until));
        walker = walker.with_until(until)?;
    }
    
    let commits: Vec<_> = walker.filter_map(|r| r.ok()).collect();
    
    if commits.is_empty() {
        return Err(crate::error::Error::NoCommits { reason: Some("after applying filters".into()) });
    }
    
    reporter.update(&format!("Analyzing {} commits...", commits.len()));
    let title = args.title.unwrap_or_else(|| repo.name());
    let story = Story::analyze(title, commits);
    
    reporter.update("Rendering output...");
    let output_format = match args.format {
        OutputFormat::Html => render::OutputFormat::Html,
        OutputFormat::Json => render::OutputFormat::Json,
        OutputFormat::Markdown => render::OutputFormat::Markdown,
        OutputFormat::Svg => render::OutputFormat::Svg,
        OutputFormat::Text => render::OutputFormat::Markdown,
    };
    
    let render_theme = match args.theme {
        Theme::Dark => render::Theme::Dark,
        Theme::Light => render::Theme::Light,
    };
    
    let rendered = render::render(&story, output_format, render_theme)?;
    
    let output_path = args.output.map(|p| p.to_path_buf()).unwrap_or_else(|| {
        let mut p = std::path::PathBuf::from("story");
        p.set_extension(args.format.extension());
        p
    });
    
    fs::write(&output_path, &rendered).map_err(|e| crate::error::Error::OutputFailed {
        path: output_path.clone(),
        source: e,
    })?;
    reporter.finish(&format!("Wrote {}", output_path.display()));
    
    Ok(())
}

fn run_summary(path: &Path, branch: Option<&str>, reporter: &ProgressReporter) -> Result<()> {
    reporter.start("Opening repository...");
    let repo = Repository::open(path)?;
    
    let walker = crate::git::CommitWalker::new(&repo, branch)?;
    let commits: Vec<_> = walker.filter_map(|r| r.ok()).collect();
    
    let story = Story::analyze(repo.name(), commits);
    
    reporter.finish("");
    
    println!("Repository: {}", story.name);
    println!("Commits: {}", story.total_commits);
    println!("Contributors: {}", story.total_contributors);
    if !story.first_commit_date.is_empty() {
        println!("First commit: {}", story.first_commit_date);
        println!("Last commit: {}", story.last_commit_date);
    }
    println!("Chapters: {}", story.chapters.len());
    println!("Releases: {}", story.releases.len());
    
    Ok(())
}

fn run_contributors(path: &Path, limit: usize, format: OutputFormat, reporter: &ProgressReporter) -> Result<()> {
    reporter.start("Opening repository...");
    let repo = Repository::open(path)?;
    
    let walker = crate::git::CommitWalker::new(&repo, None)?;
    let commits: Vec<_> = walker.filter_map(|r| r.ok()).collect();
    
    let story = Story::analyze(repo.name(), commits);
    reporter.finish("");
    
    let contributors: Vec<_> = story.contributors.into_iter().take(limit).collect();
    
    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&contributors)?);
        }
        _ => {
            for (i, c) in contributors.iter().enumerate() {
                println!("{}. {} <{}> - {} commits (+{} / -{})", 
                    i + 1, c.name, c.email, c.commits, c.insertions, c.deletions);
            }
        }
    }
    
    Ok(())
}

fn run_chapters(path: &Path, format: OutputFormat, reporter: &ProgressReporter) -> Result<()> {
    reporter.start("Opening repository...");
    let repo = Repository::open(path)?;
    
    let walker = crate::git::CommitWalker::new(&repo, None)?;
    let commits: Vec<_> = walker.filter_map(|r| r.ok()).collect();
    
    let story = Story::analyze(repo.name(), commits);
    reporter.finish("");
    
    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::to_string_pretty(&story.chapters)?);
        }
        _ => {
            for (i, c) in story.chapters.iter().enumerate() {
                println!("Chapter {}: {:?}", i + 1, c.chapter_type);
                println!("  {} to {}", c.start_date, c.end_date);
                println!("  {} commits by {} authors", c.commits, c.authors.len());
                println!("  +{} / -{}", c.insertions, c.deletions);
                println!("  {}", c.description);
                println!();
            }
        }
    }
    
    Ok(())
}

fn run_init(path: &Path, force: bool) -> Result<()> {
    if path.exists() && !force {
        println!("Config file already exists: {}", path.display());
        println!("Use --force to overwrite");
        return Ok(());
    }
    
    let config = Config::default();
    let toml = config.to_toml()?;
    fs::write(path, toml)?;
    
    println!("Created config file: {}", path.display());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_repo() -> TempDir {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        
        let sig = git2::Signature::now("Test", "test@test.com").unwrap();
        {
            std::fs::write(dir.path().join("README.md"), "# Test").unwrap();
            let mut index = repo.index().unwrap();
            index.add_path(std::path::Path::new("README.md")).unwrap();
            index.write().unwrap();
            let tree_id = index.write_tree().unwrap();
            let tree = repo.find_tree(tree_id).unwrap();
            repo.commit(Some("HEAD"), &sig, &sig, "Initial commit", &tree, &[]).unwrap();
        }
        
        dir
    }

    #[test]
    fn init_creates_config() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("test-config.toml");
        
        run_init(&config_path, false).unwrap();
        
        assert!(config_path.exists());
    }

    #[test]
    fn init_no_overwrite_without_force() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("test-config.toml");
        
        std::fs::write(&config_path, "existing").unwrap();
        run_init(&config_path, false).unwrap();
        
        assert_eq!(std::fs::read_to_string(&config_path).unwrap(), "existing");
    }

    #[test]
    fn init_overwrites_with_force() {
        let dir = TempDir::new().unwrap();
        let config_path = dir.path().join("test-config.toml");
        
        std::fs::write(&config_path, "existing").unwrap();
        run_init(&config_path, true).unwrap();
        
        assert!(std::fs::read_to_string(&config_path).unwrap().contains("[output]"));
    }

    #[test]
    fn summary_works() {
        let dir = create_test_repo();
        let reporter = ProgressReporter::new(true, false);
        
        run_summary(dir.path(), None, &reporter).unwrap();
    }

    #[test]
    fn contributors_works() {
        let dir = create_test_repo();
        let reporter = ProgressReporter::new(true, false);
        
        run_contributors(dir.path(), 10, OutputFormat::Text, &reporter).unwrap();
    }

    #[test]
    fn chapters_works() {
        let dir = create_test_repo();
        let reporter = ProgressReporter::new(true, false);
        
        run_chapters(dir.path(), OutputFormat::Text, &reporter).unwrap();
    }

    #[test]
    fn analyze_creates_output() {
        let dir = create_test_repo();
        let reporter = ProgressReporter::new(true, false);
        let output = dir.path().join("output.json");
        
        run_analyze(&AnalyzeArgs {
            path: dir.path(),
            output: Some(&output),
            format: OutputFormat::Json,
            branch: None,
            path_filter: &[],
            author: &[],
            since: None,
            theme: Theme::Dark,
            until: None,
            title: None,
        }, &reporter).unwrap();
        
        assert!(output.exists());
    }

    #[test]
    fn analyze_with_custom_title() {
        let dir = create_test_repo();
        let reporter = ProgressReporter::new(true, false);
        let output = dir.path().join("output.json");
        
        run_analyze(&AnalyzeArgs {
            path: dir.path(),
            output: Some(&output),
            format: OutputFormat::Json,
            branch: None,
            path_filter: &[],
            author: &[],
            since: None,
            theme: Theme::Dark,
            until: None,
            title: Some("Custom Title"),
        }, &reporter).unwrap();
        
        let content = std::fs::read_to_string(&output).unwrap();
        assert!(content.contains("Custom Title"));
    }

    #[test]
    fn analyze_with_light_theme() {
        let dir = create_test_repo();
        let reporter = ProgressReporter::new(true, false);
        let output = dir.path().join("output.html");
        
        run_analyze(&AnalyzeArgs {
            path: dir.path(),
            output: Some(&output),
            format: OutputFormat::Html,
            branch: None,
            path_filter: &[],
            author: &[],
            since: None,
            theme: Theme::Light,
            until: None,
            title: None,
        }, &reporter).unwrap();
        
        let content = std::fs::read_to_string(&output).unwrap();
        assert!(content.contains("data-theme=\"light\""));
    }
}
