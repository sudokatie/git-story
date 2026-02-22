use console::style;

pub struct ProgressReporter {
    quiet: bool,
}

impl ProgressReporter {
    pub fn new(quiet: bool) -> Self {
        Self { quiet }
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

    pub fn finish(&self, message: &str) {
        if !self.quiet && !message.is_empty() {
            eprintln!("{} {}", style("✓").green(), message);
        }
    }

    pub fn error(&self, message: &str) {
        eprintln!("{} {}", style("✗").red(), message);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quiet_mode_does_not_panic() {
        let reporter = ProgressReporter::new(true);
        reporter.start("test");
        reporter.update("test");
        reporter.finish("test");
        reporter.error("test");
    }

    #[test]
    fn normal_mode_does_not_panic() {
        let reporter = ProgressReporter::new(false);
        reporter.start("test");
        reporter.update("test");
        reporter.finish("test");
    }
}
