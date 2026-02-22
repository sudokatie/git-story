use crate::analysis::Story;
use crate::error::Result;

const WIDTH: usize = 800;
const HEIGHT: usize = 300;
const MARGIN: usize = 40;

pub fn render(story: &Story) -> Result<String> {
    let mut svg = String::new();
    
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}">"##,
        WIDTH, HEIGHT
    ));
    
    // Background
    svg.push_str(&format!(
        r##"<rect width="{}" height="{}" fill="#0d1117"/>"##,
        WIDTH, HEIGHT
    ));
    
    // Title
    svg.push_str(&format!(
        r##"<text x="{}" y="25" fill="#58a6ff" font-family="sans-serif" font-size="16" font-weight="bold">{}</text>"##,
        MARGIN, story.name
    ));
    
    if story.timeline.is_empty() {
        svg.push_str(r##"<text x="400" y="150" fill="#8b949e" font-family="sans-serif" text-anchor="middle">No data available</text>"##);
    } else {
        let max_commits = story.timeline.iter().map(|b| b.commits).max().unwrap_or(1);
        let bar_width = (WIDTH - 2 * MARGIN) / story.timeline.len();
        let chart_height = HEIGHT - 2 * MARGIN;
        
        for (i, bucket) in story.timeline.iter().enumerate() {
            let bar_height = if max_commits > 0 {
                (bucket.commits as f64 / max_commits as f64 * chart_height as f64) as usize
            } else {
                0
            };
            
            let x = MARGIN + i * bar_width;
            let y = HEIGHT - MARGIN - bar_height;
            
            svg.push_str(&format!(
                r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#58a6ff" opacity="0.8"/>"##,
                x, y, bar_width.saturating_sub(2), bar_height
            ));
        }
        
        // X-axis line
        svg.push_str(&format!(
            r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#30363d"/>"##,
            MARGIN, HEIGHT - MARGIN, WIDTH - MARGIN, HEIGHT - MARGIN
        ));
        
        // Y-axis line
        svg.push_str(&format!(
            r##"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="#30363d"/>"##,
            MARGIN, MARGIN, MARGIN, HEIGHT - MARGIN
        ));
    }
    
    svg.push_str("</svg>");
    Ok(svg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_valid_svg() {
        let story = Story::analyze("test", vec![]);
        let svg = render(&story).unwrap();
        
        assert!(svg.starts_with("<svg"));
        assert!(svg.ends_with("</svg>"));
    }

    #[test]
    fn includes_title() {
        let story = Story::analyze("my-repo", vec![]);
        let svg = render(&story).unwrap();
        
        assert!(svg.contains("my-repo"));
    }

    #[test]
    fn has_viewbox() {
        let story = Story::analyze("test", vec![]);
        let svg = render(&story).unwrap();
        
        assert!(svg.contains("viewBox"));
    }
}
