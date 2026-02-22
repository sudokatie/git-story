use chrono::Utc;
use tera::{Context, Tera};
use crate::analysis::Story;
use crate::error::Result;
use super::templates::{HTML_TEMPLATE, D3_MIN};
use super::Theme;

pub fn render(story: &Story, theme: Theme) -> Result<String> {
    let mut tera = Tera::default();
    tera.add_raw_template("story.html", HTML_TEMPLATE)?;
    
    let mut context = Context::new();
    context.insert("name", &story.name);
    context.insert("total_commits", &story.total_commits);
    context.insert("total_contributors", &story.total_contributors);
    context.insert("first_commit_date", &story.first_commit_date);
    context.insert("last_commit_date", &story.last_commit_date);
    context.insert("timeline", &story.timeline);
    context.insert("contributors", &story.contributors);
    context.insert("chapters", &story.chapters);
    context.insert("releases", &story.releases);
    
    // Theme colors
    let (bg_color, surface_color, text_color, accent_color) = match theme {
        Theme::Dark => ("#0d1117", "#161b22", "#c9d1d9", "#58a6ff"),
        Theme::Light => ("#ffffff", "#f6f8fa", "#24292f", "#0969da"),
    };
    context.insert("bg_color", bg_color);
    context.insert("surface_color", surface_color);
    context.insert("text_color", text_color);
    context.insert("accent_color", accent_color);
    context.insert("theme", &format!("{:?}", theme).to_lowercase());
    
    // Embed D3.js for self-contained output
    context.insert("d3_script", D3_MIN);
    
    // Pre-serialize data for JavaScript
    let timeline_json = serde_json::to_string(&story.timeline)?;
    context.insert("timeline_json", &timeline_json);
    
    let releases_json = serde_json::to_string(&story.releases)?;
    context.insert("releases_json", &releases_json);
    
    // Metadata
    context.insert("version", "0.1.0");
    context.insert("generated_at", &Utc::now().format("%Y-%m-%d %H:%M UTC").to_string());
    
    let html = tera.render("story.html", &context)?;
    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_html() {
        let story = Story::analyze("test-repo", vec![]);
        let html = render(&story, Theme::Dark).unwrap();
        
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("test-repo"));
    }

    #[test]
    fn includes_d3_script() {
        let story = Story::analyze("test", vec![]);
        let html = render(&story, Theme::Dark).unwrap();
        
        // D3 is now embedded, not loaded from CDN
        assert!(html.contains("d3"));
    }

    #[test]
    fn includes_timeline_data() {
        let story = Story::analyze("test", vec![]);
        let html = render(&story, Theme::Dark).unwrap();
        
        assert!(html.contains("const data ="));
    }

    #[test]
    fn includes_releases_data() {
        let story = Story::analyze("test", vec![]);
        let html = render(&story, Theme::Dark).unwrap();
        
        assert!(html.contains("const releases ="));
    }

    #[test]
    fn self_contained() {
        let story = Story::analyze("test", vec![]);
        let html = render(&story, Theme::Dark).unwrap();
        
        // CSS is inline
        assert!(html.contains("<style>"));
        // JS is inline
        assert!(html.contains("<script>"));
        // No external script references
        assert!(!html.contains("src=\"http"));
    }

    #[test]
    fn includes_version() {
        let story = Story::analyze("test", vec![]);
        let html = render(&story, Theme::Dark).unwrap();
        
        assert!(html.contains("0.1.0"));
    }

    #[test]
    fn dark_theme_colors() {
        let story = Story::analyze("test", vec![]);
        let html = render(&story, Theme::Dark).unwrap();
        
        assert!(html.contains("#0d1117")); // dark bg
        assert!(html.contains("data-theme=\"dark\""));
    }

    #[test]
    fn light_theme_colors() {
        let story = Story::analyze("test", vec![]);
        let html = render(&story, Theme::Light).unwrap();
        
        assert!(html.contains("#ffffff")); // light bg
        assert!(html.contains("data-theme=\"light\""));
    }
}
