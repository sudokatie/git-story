use clap::Parser;
use git_story::cli::args::Args;
use git_story::cli::commands;
use git_story::config::Config;
use git_story::progress::ProgressReporter;

fn main() {
    let args = Args::parse();
    
    // Load config if specified
    let config = args.config.as_ref().and_then(|path| {
        Config::load(path).ok()
    });
    
    if let Err(e) = commands::run(args.command, config, args.quiet) {
        let reporter = ProgressReporter::new(false);
        reporter.error(&e.to_string());
        std::process::exit(1);
    }
}
