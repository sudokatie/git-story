use tera::{Context, Tera};
use crate::analysis::Story;
use crate::error::Result;
use super::templates::HTML_TEMPLATE;

pub fn render(story: &Story) -> Result<String> {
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
    
    // Pre-serialize timeline for D3
    let timeline_json = serde_json::to_string(&story.timeline)?;
    context.insert("timeline_json", &timeline_json);
    
    let html = tera.render("story.html", &context)?;
    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_html() {
        let story = Story::analyze("test-repo", vec![]);
        let html = render(&story).unwrap();
        
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("test-repo"));
    }

    #[test]
    fn includes_d3_script() {
        let story = Story::analyze("test", vec![]);
        let html = render(&story).unwrap();
        
        assert!(html.contains("d3.v7.min.js"));
    }

    #[test]
    fn includes_timeline_data() {
        let story = Story::analyze("test", vec![]);
        let html = render(&story).unwrap();
        
        assert!(html.contains("const timeline ="));
    }

    #[test]
    fn self_contained() {
        let story = Story::analyze("test", vec![]);
        let html = render(&story).unwrap();
        
        // CSS is inline
        assert!(html.contains("<style>"));
        // JS is inline
        assert!(html.contains("<script>"));
    }
}
