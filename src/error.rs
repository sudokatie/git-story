use std::path::PathBuf;
use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("not a git repository: {path}")]
    NotARepository { path: PathBuf },

    #[error("no commits found{}", reason.as_ref().map(|r| format!(": {}", r)).unwrap_or_default())]
    NoCommits { reason: Option<String> },

    #[error("invalid date format: '{input}'. Expected YYYY-MM-DD or relative like '1 year ago'")]
    InvalidDate { input: String },

    #[error("invalid arguments: {reason}")]
    InvalidArguments { reason: String },

    #[error("invalid config at {path}: {reason}")]
    InvalidConfig { path: PathBuf, reason: String },

    #[error("failed to write output to {path}")]
    OutputFailed {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("git error: {0}")]
    Git(#[from] git2::Error),

    #[error("template error: {0}")]
    Template(#[from] tera::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

impl Error {
    /// Returns the exit code for this error per spec section 2.5
    pub fn exit_code(&self) -> i32 {
        match self {
            Error::InvalidArguments { .. } | Error::InvalidDate { .. } => 2,
            Error::NotARepository { .. } => 3,
            Error::NoCommits { .. } => 4,
            Error::OutputFailed { .. } | Error::Io(_) => 5,
            _ => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_a_repository_display() {
        let err = Error::NotARepository { path: "/tmp/foo".into() };
        assert_eq!(err.to_string(), "not a git repository: /tmp/foo");
    }

    #[test]
    fn no_commits_with_reason() {
        let err = Error::NoCommits { reason: Some("filtered out".into()) };
        assert!(err.to_string().contains("filtered out"));
    }

    #[test]
    fn no_commits_without_reason() {
        let err = Error::NoCommits { reason: None };
        assert_eq!(err.to_string(), "no commits found");
    }

    #[test]
    fn invalid_date_display() {
        let err = Error::InvalidDate { input: "foo".into() };
        assert!(err.to_string().contains("foo"));
    }

    #[test]
    fn git_error_from() {
        let _: fn(git2::Error) -> Error = Error::from;
    }

    #[test]
    fn io_error_from() {
        let _: fn(std::io::Error) -> Error = Error::from;
    }

    #[test]
    fn exit_code_not_a_repo() {
        let err = Error::NotARepository { path: "/tmp".into() };
        assert_eq!(err.exit_code(), 3);
    }

    #[test]
    fn exit_code_no_commits() {
        let err = Error::NoCommits { reason: None };
        assert_eq!(err.exit_code(), 4);
    }

    #[test]
    fn exit_code_invalid_args() {
        let err = Error::InvalidArguments { reason: "bad".into() };
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn exit_code_invalid_date() {
        let err = Error::InvalidDate { input: "foo".into() };
        assert_eq!(err.exit_code(), 2);
    }

    #[test]
    fn exit_code_output_failed() {
        let err = Error::OutputFailed { 
            path: "/tmp".into(), 
            source: std::io::Error::new(std::io::ErrorKind::Other, "test") 
        };
        assert_eq!(err.exit_code(), 5);
    }

    #[test]
    fn exit_code_general() {
        let err = Error::InvalidConfig { path: "/tmp".into(), reason: "test".into() };
        assert_eq!(err.exit_code(), 1);
    }
}
