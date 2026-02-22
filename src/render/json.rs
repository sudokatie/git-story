use crate::analysis::Story;
use crate::error::Result;

pub fn render(story: &Story) -> Result<String> {
    let json = serde_json::to_string_pretty(story)?;
    Ok(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_valid_json() {
        let story = Story::analyze("test", vec![]);
        let json = render(&story).unwrap();
        
        // Should parse as valid JSON
        let _: serde_json::Value = serde_json::from_str(&json).unwrap();
    }

    #[test]
    fn contains_expected_fields() {
        let story = Story::analyze("test-repo", vec![]);
        let json = render(&story).unwrap();
        
        assert!(json.contains("\"name\""));
        assert!(json.contains("test-repo"));
        assert!(json.contains("\"total_commits\""));
        assert!(json.contains("\"timeline\""));
        assert!(json.contains("\"contributors\""));
    }
}
