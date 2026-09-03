//! 书籍格式解析：EPUB / TXT 元数据与章节正文提取。

mod epub;
mod epub_content;
mod txt_content;

use crate::error::{AppError, AppResult};
use std::path::Path;

pub use epub_content::{extract_epub_chapters, ParsedChapter};
pub use txt_content::extract_txt_chapter;

#[derive(Debug, Clone)]
pub struct ParsedMetadata {
    pub title: String,
    pub author: Option<String>,
    pub publisher: Option<String>,
    pub isbn: Option<String>,
    pub language: Option<String>,
    pub format: String,
    pub page_count: Option<i64>,
}

pub fn detect_format(path: &Path) -> AppResult<String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .ok_or_else(|| AppError::ParseError("missing file extension".into()))?;

    match ext.as_str() {
        "epub" => Ok("epub".to_string()),
        "pdf" => Ok("pdf".to_string()),
        "txt" => Ok("txt".to_string()),
        "mobi" => Ok("mobi".to_string()),
        "docx" => Ok("docx".to_string()),
        "html" | "htm" => Ok("html".to_string()),
        _ => Err(AppError::ParseError(format!("unsupported format: {ext}"))),
    }
}

pub fn parse_metadata(path: &Path) -> AppResult<ParsedMetadata> {
    let format = detect_format(path)?;
    match format.as_str() {
        "epub" => epub::parse_epub_metadata(path),
        "txt" => parse_txt_metadata(path),
        _ => Ok(fallback_metadata(path, &format)),
    }
}

fn parse_txt_metadata(path: &Path) -> AppResult<ParsedMetadata> {
    let content = std::fs::read_to_string(path)?;
    let first_line = content
        .lines()
        .find(|l| !l.trim().is_empty())
        .map(|l| l.trim().to_string());

    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled")
        .to_string();

    Ok(ParsedMetadata {
        title: first_line.filter(|l| l.len() < 120).unwrap_or(stem),
        author: None,
        publisher: None,
        isbn: None,
        language: None,
        format: "txt".to_string(),
        page_count: None,
    })
}

fn fallback_metadata(path: &Path, format: &str) -> ParsedMetadata {
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled")
        .to_string();

    ParsedMetadata {
        title,
        author: None,
        publisher: None,
        isbn: None,
        language: None,
        format: format.to_string(),
        page_count: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_epub_format() {
        let fmt = detect_format(Path::new("/tmp/book.epub")).unwrap();
        assert_eq!(fmt, "epub");
    }

    #[test]
    fn rejects_unknown_format() {
        assert!(detect_format(Path::new("/tmp/book.xyz")).is_err());
    }
}
