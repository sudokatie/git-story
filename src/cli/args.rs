use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "git-story")]
#[command(author = "Katie")]
#[command(version = "0.1.0")]
#[command(about = "Turn your repo's history into a story worth reading")]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,

    /// Path to config file
    #[arg(short, long, global = true)]
    pub config: Option<PathBuf>,

    /// Suppress progress output
    #[arg(short, long, global = true)]
    pub quiet: bool,

    /// Show detailed progress
    #[arg(short, long, global = true)]
    pub verbose: bool,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Generate a visual story of the repository
    Analyze {
        /// Path to git repository (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Output file path
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Output format
        #[arg(short, long, value_enum, default_value = "html")]
        format: OutputFormat,

        /// Branch to analyze (defaults to current branch)
        #[arg(short, long)]
        branch: Option<String>,

        /// Filter by path prefix (can be repeated)
        #[arg(short = 'p', long = "path")]
        path_filter: Vec<String>,

        /// Filter by author name or email (can be repeated)
        #[arg(short = 'a', long)]
        author: Vec<String>,

        /// Only include commits after this date (YYYY-MM-DD)
        #[arg(long)]
        since: Option<String>,

        /// Only include commits before this date (YYYY-MM-DD)
        #[arg(long)]
        until: Option<String>,

        /// Custom title for output (defaults to repo name)
        #[arg(long)]
        title: Option<String>,

        /// Color theme
        #[arg(short = 't', long, value_enum, default_value = "dark")]
        theme: Theme,
    },

    /// Print a summary of the repository
    Summary {
        /// Path to git repository
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Branch to analyze
        #[arg(short, long)]
        branch: Option<String>,
    },

    /// List contributors and their stats
    Contributors {
        /// Path to git repository
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Maximum number of contributors to show
        #[arg(short, long, default_value = "10")]
        limit: usize,

        /// Output format
        #[arg(short, long, value_enum, default_value = "text")]
        format: OutputFormat,
    },

    /// Show detected chapters in the repository's history
    Chapters {
        /// Path to git repository
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Output format
        #[arg(short, long, value_enum, default_value = "text")]
        format: OutputFormat,
    },

    /// Initialize a config file
    Init {
        /// Path to create config file
        #[arg(default_value = ".git-story.toml")]
        path: PathBuf,

        /// Overwrite existing config
        #[arg(long)]
        force: bool,
    },
}

#[derive(ValueEnum, Clone, Debug, Default)]
pub enum OutputFormat {
    #[default]
    Html,
    Json,
    Markdown,
    Svg,
    Text,
}

impl OutputFormat {
    pub fn extension(&self) -> &str {
        match self {
            OutputFormat::Html => "html",
            OutputFormat::Json => "json",
            OutputFormat::Markdown => "md",
            OutputFormat::Svg => "svg",
            OutputFormat::Text => "txt",
        }
    }
}

#[derive(ValueEnum, Clone, Debug, Default)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn verify_cli() {
        Args::command().debug_assert();
    }

    #[test]
    fn analyze_default_path() {
        let args = Args::parse_from(["git-story", "analyze"]);
        if let Command::Analyze { path, .. } = args.command {
            assert_eq!(path, PathBuf::from("."));
        } else {
            panic!("Expected Analyze command");
        }
    }

    #[test]
    fn analyze_with_output() {
        let args = Args::parse_from(["git-story", "analyze", "-o", "story.html"]);
        if let Command::Analyze { output, .. } = args.command {
            assert_eq!(output, Some(PathBuf::from("story.html")));
        } else {
            panic!("Expected Analyze command");
        }
    }

    #[test]
    fn analyze_json_format() {
        let args = Args::parse_from(["git-story", "analyze", "-f", "json"]);
        if let Command::Analyze { format, .. } = args.command {
            assert!(matches!(format, OutputFormat::Json));
        } else {
            panic!("Expected Analyze command");
        }
    }

    #[test]
    fn summary_command() {
        let args = Args::parse_from(["git-story", "summary", "/path/to/repo"]);
        if let Command::Summary { path, .. } = args.command {
            assert_eq!(path, PathBuf::from("/path/to/repo"));
        } else {
            panic!("Expected Summary command");
        }
    }

    #[test]
    fn contributors_with_limit() {
        let args = Args::parse_from(["git-story", "contributors", "-l", "5"]);
        if let Command::Contributors { limit, .. } = args.command {
            assert_eq!(limit, 5);
        } else {
            panic!("Expected Contributors command");
        }
    }

    #[test]
    fn chapters_json_format() {
        let args = Args::parse_from(["git-story", "chapters", "-f", "json"]);
        if let Command::Chapters { format, .. } = args.command {
            assert!(matches!(format, OutputFormat::Json));
        } else {
            panic!("Expected Chapters command");
        }
    }

    #[test]
    fn init_with_force() {
        let args = Args::parse_from(["git-story", "init", "--force"]);
        if let Command::Init { force, .. } = args.command {
            assert!(force);
        } else {
            panic!("Expected Init command");
        }
    }

    #[test]
    fn global_quiet_flag() {
        let args = Args::parse_from(["git-story", "-q", "analyze"]);
        assert!(args.quiet);
    }

    #[test]
    fn global_config_flag() {
        let args = Args::parse_from(["git-story", "-c", "custom.toml", "analyze"]);
        assert_eq!(args.config, Some(PathBuf::from("custom.toml")));
    }

    #[test]
    fn output_format_extension() {
        assert_eq!(OutputFormat::Html.extension(), "html");
        assert_eq!(OutputFormat::Json.extension(), "json");
        assert_eq!(OutputFormat::Markdown.extension(), "md");
        assert_eq!(OutputFormat::Svg.extension(), "svg");
        assert_eq!(OutputFormat::Text.extension(), "txt");
    }

    #[test]
    fn global_verbose_flag() {
        let args = Args::parse_from(["git-story", "-v", "analyze"]);
        assert!(args.verbose);
    }

    #[test]
    fn analyze_with_title() {
        let args = Args::parse_from(["git-story", "analyze", "--title", "My Project"]);
        if let Command::Analyze { title, .. } = args.command {
            assert_eq!(title, Some("My Project".to_string()));
        } else {
            panic!("Expected Analyze command");
        }
    }

    #[test]
    fn analyze_with_theme_short() {
        let args = Args::parse_from(["git-story", "analyze", "-t", "light"]);
        if let Command::Analyze { theme, .. } = args.command {
            assert!(matches!(theme, Theme::Light));
        } else {
            panic!("Expected Analyze command");
        }
    }

    #[test]
    fn analyze_default_theme() {
        let args = Args::parse_from(["git-story", "analyze"]);
        if let Command::Analyze { theme, .. } = args.command {
            assert!(matches!(theme, Theme::Dark));
        } else {
            panic!("Expected Analyze command");
        }
    }

    #[test]
    fn analyze_with_author_short() {
        let args = Args::parse_from(["git-story", "analyze", "-a", "alice"]);
        if let Command::Analyze { author, .. } = args.command {
            assert_eq!(author, vec!["alice".to_string()]);
        } else {
            panic!("Expected Analyze command");
        }
    }

    #[test]
    fn analyze_with_path_short() {
        let args = Args::parse_from(["git-story", "analyze", "-p", "src/"]);
        if let Command::Analyze { path_filter, .. } = args.command {
            assert_eq!(path_filter, vec!["src/".to_string()]);
        } else {
            panic!("Expected Analyze command");
        }
    }

    #[test]
    fn analyze_with_branch_short() {
        let args = Args::parse_from(["git-story", "analyze", "-b", "main"]);
        if let Command::Analyze { branch, .. } = args.command {
            assert_eq!(branch, Some("main".to_string()));
        } else {
            panic!("Expected Analyze command");
        }
    }

    #[test]
    fn analyze_multiple_authors() {
        let args = Args::parse_from(["git-story", "analyze", "-a", "alice", "-a", "bob"]);
        if let Command::Analyze { author, .. } = args.command {
            assert_eq!(author, vec!["alice".to_string(), "bob".to_string()]);
        } else {
            panic!("Expected Analyze command");
        }
    }

    #[test]
    fn analyze_with_date_filters() {
        let args = Args::parse_from(["git-story", "analyze", "--since", "2024-01-01", "--until", "2024-12-31"]);
        if let Command::Analyze { since, until, .. } = args.command {
            assert_eq!(since, Some("2024-01-01".to_string()));
            assert_eq!(until, Some("2024-12-31".to_string()));
        } else {
            panic!("Expected Analyze command");
        }
    }
}
