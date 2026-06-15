use crate::error::{AppError, AppResult};
use epub::doc::EpubDoc;
use scraper::{Html, Selector};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ParsedChapter {
    pub title: String,
    pub index: i64,
    pub html: String,
    pub text: String,
}

pub fn extract_epub_chapters(path: &Path) -> AppResult<Vec<ParsedChapter>> {
    let mut doc = EpubDoc::new(path)
        .map_err(|e| AppError::ParseError(format!("epub open failed: {e}")))?;

    let count = doc.get_num_chapters();
    if count == 0 {
        return Err(AppError::ParseError("epub has no chapters".into()));
    }

    let mut chapters = Vec::with_capacity(count);
    for index in 0..count {
        doc.set_current_chapter(index);
        let title = format!("第 {} 章", index + 1);

        let (bytes, _mime) = doc
            .get_current()
            .ok_or_else(|| AppError::ParseError(format!("empty chapter {index}")))?;
        let html = String::from_utf8_lossy(&bytes).into_owned();
        let text = html_to_text(&html);

        chapters.push(ParsedChapter {
            title,
            index: index as i64,
            html,
            text,
        });
    }

    Ok(chapters)
}

pub fn html_to_text(html: &str) -> String {
    let document = Html::parse_document(html);
    let body_sel = Selector::parse("body").unwrap();
    let root = document.select(&body_sel).next().unwrap_or(document.root_element());
    let text = root.text().collect::<Vec<_>>().join("");
    collapse_whitespace(&text)
}

fn collapse_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_to_text_strips_tags() {
        let text = html_to_text("<html><body><p>Hello <b>world</b></p></body></html>");
        assert_eq!(text, "Hello world");
    }
}
