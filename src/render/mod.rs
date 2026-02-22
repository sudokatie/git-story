pub mod json;
pub mod markdown;
pub mod html;
pub mod templates;
pub mod svg;

use crate::analysis::Story;
use crate::error::Result;

pub enum OutputFormat {
    Json,
    Markdown,
    Html,
    Svg,
}

pub fn render(story: &Story, format: OutputFormat) -> Result<String> {
    match format {
        OutputFormat::Json => json::render(story),
        OutputFormat::Markdown => markdown::render(story),
        OutputFormat::Html => html::render(story),
        OutputFormat::Svg => svg::render(story),
    }
}
