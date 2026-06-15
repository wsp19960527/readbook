use crate::error::AppResult;
use crate::parser::epub_content::ParsedChapter;
use std::fs;
use std::path::Path;

pub fn extract_txt_chapter(path: &Path) -> AppResult<ParsedChapter> {
    let content = fs::read_to_string(path)?;
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("正文")
        .to_string();

    Ok(ParsedChapter {
        title,
        index: 0,
        html: format!("<pre>{}</pre>", html_escape(&content)),
        text: content,
    })
}

fn html_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
