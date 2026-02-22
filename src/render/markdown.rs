use crate::analysis::Story;
use crate::error::Result;

pub fn render(story: &Story) -> Result<String> {
    let mut md = String::new();
    
    // Header
    md.push_str(&format!("# {} - A Git Story\n\n", story.name));
    
    // Overview
    md.push_str("## Overview\n\n");
    md.push_str(&format!("- **Total Commits**: {}\n", story.total_commits));
    md.push_str(&format!("- **Contributors**: {}\n", story.total_contributors));
    if !story.first_commit_date.is_empty() {
        md.push_str(&format!("- **First Commit**: {}\n", story.first_commit_date));
        md.push_str(&format!("- **Latest Commit**: {}\n", story.last_commit_date));
    }
    md.push('\n');
    
    // Chapters
    if !story.chapters.is_empty() {
        md.push_str("## The Story\n\n");
        for (i, chapter) in story.chapters.iter().enumerate() {
            md.push_str(&format!("### Chapter {}: {:?}\n\n", i + 1, chapter.chapter_type));
            md.push_str(&format!("{} to {}\n\n", chapter.start_date, chapter.end_date));
            md.push_str(&format!("{}\n\n", chapter.description));
            md.push_str(&format!("*{} commits*\n\n", chapter.commits));
        }
    }
    
    // Contributors
    if !story.contributors.is_empty() {
        md.push_str("## Contributors\n\n");
        md.push_str("| Name | Commits | Lines Added | Lines Removed |\n");
        md.push_str("|------|---------|-------------|---------------|\n");
        for contrib in &story.contributors {
            md.push_str(&format!(
                "| {} | {} | +{} | -{} |\n",
                contrib.name,
                contrib.commits,
                contrib.insertions,
                contrib.deletions
            ));
        }
        md.push('\n');
    }
    
    // Releases
    if !story.releases.is_empty() {
        md.push_str("## Releases\n\n");
        for release in &story.releases {
            md.push_str(&format!("### {}\n\n", release.version));
            md.push_str(&format!("Released: {}\n\n", release.date));
            md.push_str(&format!("- {} commits\n", release.commits_since_last));
            md.push_str(&format!("- +{} / -{} lines\n\n", release.insertions, release.deletions));
            
            if !release.highlights.is_empty() {
                md.push_str("**Highlights:**\n\n");
                for highlight in &release.highlights {
                    md.push_str(&format!("- {}\n", highlight));
                }
                md.push('\n');
            }
        }
    }
    
    Ok(md)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_header() {
        let story = Story::analyze("my-project", vec![]);
        let md = render(&story).unwrap();
        
        assert!(md.contains("# my-project - A Git Story"));
    }

    #[test]
    fn renders_overview() {
        let story = Story::analyze("test", vec![]);
        let md = render(&story).unwrap();
        
        assert!(md.contains("## Overview"));
        assert!(md.contains("Total Commits"));
        assert!(md.contains("Contributors"));
    }

    #[test]
    fn valid_markdown_table() {
        let story = Story::analyze("test", vec![]);
        let md = render(&story).unwrap();
        
        // Tables have header separator
        if md.contains("| Name |") {
            assert!(md.contains("|------|"));
        }
    }
}
