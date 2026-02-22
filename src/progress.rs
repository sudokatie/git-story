use console::style;

pub struct ProgressReporter {
    quiet: bool,
    verbose: bool,
}

impl ProgressReporter {
    pub fn new(quiet: bool, verbose: bool) -> Self {
        Self { quiet, verbose }
    }

    pub fn start(&self, message: &str) {
        if !self.quiet {
            eprintln!("{} {}", style("->").cyan(), message);
        }
    }

    pub fn update(&self, message: &str) {
        if !self.quiet {
            eprintln!("{} {}", style("->").cyan(), message);
        }
    }

    pub fn detail(&self, message: &str) {
        if self.verbose && !self.quiet {
            eprintln!("{} {}", style("  ").dim(), message);
        }
    }

    pub fn finish(&self, message: &str) {
        if !self.quiet && !message.is_empty() {
            eprintln!("{} {}", style("ok").green(), message);
        }
    }

    pub fn error(&self, message: &str) {
        eprintln!("{} {}", style("error").red(), message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_mode_does_not_panic() {
        let reporter = ProgressReporter::new(true, false);
        reporter.start("test");
        reporter.update("test");
        reporter.detail("test");
        reporter.finish("test");
        reporter.error("test");
    }

    #[test]
    fn normal_mode_does_not_panic() {
        let reporter = ProgressReporter::new(false, false);
        reporter.start("test");
        reporter.update("test");
        reporter.finish("test");
    }

    #[test]
    fn verbose_mode_does_not_panic() {
        let reporter = ProgressReporter::new(false, true);
        reporter.start("test");
        reporter.detail("verbose detail");
        reporter.finish("test");
    }
}
