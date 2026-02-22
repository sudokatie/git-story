use std::path::Path;
use serde::{Deserialize, Serialize};
use crate::error::{Error, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub output: OutputConfig,
    #[serde(default)]
    pub filters: FilterConfig,
    #[serde(default)]
    pub chapters: ChapterConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            output: OutputConfig::default(),
            filters: FilterConfig::default(),
            chapters: ChapterConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputConfig {
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default)]
    pub output_path: Option<String>,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            format: "html".to_string(),
            output_path: None,
        }
    }
}

fn default_format() -> String {
    "html".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FilterConfig {
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub until: Option<String>,
    #[serde(default)]
    pub branch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterConfig {
    #[serde(default = "default_quiet_threshold")]
    pub quiet_threshold: f64,
    #[serde(default = "default_burst_threshold")]
    pub burst_threshold: f64,
}

impl Default for ChapterConfig {
    fn default() -> Self {
        Self {
            quiet_threshold: 0.2,
            burst_threshold: 2.0,
        }
    }
}

fn default_quiet_threshold() -> f64 { 0.2 }
fn default_burst_threshold() -> f64 { 2.0 }

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let contents = std::fs::read_to_string(path).map_err(|e| Error::InvalidConfig {
            path: path.to_path_buf(),
            reason: e.to_string(),
        })?;
        
        let config: Config = toml::from_str(&contents).map_err(|e| Error::InvalidConfig {
            path: path.to_path_buf(),
            reason: e.to_string(),
        })?;
        
        Ok(config)
    }

    pub fn to_toml(&self) -> Result<String> {
        Ok(toml::to_string_pretty(self).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    #[test]
    fn default_config() {
        let config = Config::default();
        assert_eq!(config.output.format, "html");
        assert_eq!(config.chapters.quiet_threshold, 0.2);
    }

    #[test]
    fn load_valid_config() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("git-story.toml");
        fs::write(&path, r#"
            [output]
            format = "json"
            
            [filters]
            authors = ["Alice"]
        "#).unwrap();
        
        let config = Config::load(&path).unwrap();
        assert_eq!(config.output.format, "json");
        assert_eq!(config.filters.authors, vec!["Alice"]);
    }

    #[test]
    fn load_missing_file() {
        let result = Config::load(Path::new("/nonexistent/config.toml"));
        assert!(result.is_err());
    }

    #[test]
    fn to_toml() {
        let config = Config::default();
        let toml = config.to_toml().unwrap();
        assert!(toml.contains("[output]"));
    }

    #[test]
    fn partial_config_uses_defaults() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("git-story.toml");
        fs::write(&path, "[output]\nformat = \"markdown\"").unwrap();
        
        let config = Config::load(&path).unwrap();
        assert_eq!(config.output.format, "markdown");
        assert_eq!(config.chapters.quiet_threshold, 0.2); // default
    }
}
