//! 阅读器：章节加载、进度保存、标注 CRUD、书内 Tantivy 搜索。

use crate::db;
use crate::error::AppResult;
use crate::models::{
    Annotation, ChapterContent, CreateAnnotationInput, ReadingProgressInput, SearchHit,
    SearchOptions,
};
use crate::search::{rebuild_index, search_index, ChapterRecord};
use crate::storage::DataPaths;
use sqlx::SqlitePool;
use std::fs;
use uuid::Uuid;

pub async fn get_chapter_content(
    pool: &SqlitePool,
    chapter_id: &str,
) -> AppResult<ChapterContent> {
    let chapter = db::get_chapter(pool, chapter_id).await?;
    let text = fs::read_to_string(&chapter.text_cache_path)?;
    let html = chapter
        .html_cache_path
        .as_ref()
        .map(fs::read_to_string)
        .transpose()?;

    Ok(ChapterContent {
        chapter,
        html,
        text,
    })
}

pub async fn save_progress(pool: &SqlitePool, input: ReadingProgressInput) -> AppResult<()> {
    db::update_reading_progress(pool, &input).await
}

pub async fn create_annotation(
    pool: &SqlitePool,
    input: CreateAnnotationInput,
) -> AppResult<Annotation> {
    let now = crate::models::now_iso();
    let annotation = Annotation {
        id: Uuid::new_v4().to_string(),
        book_id: input.book_id,
        chapter_id: input.chapter_id,
        anchor_type: input.anchor_type,
        anchor_value: input.anchor_value,
        color: input.color,
        mark_type: if input.mark_type.is_empty() {
            "highlight".to_string()
        } else {
            input.mark_type
        },
        selected_text: input.selected_text,
        note_text: input.note_text,
        created_at: now.clone(),
        updated_at: now,
    };
    db::insert_annotation(pool, &annotation).await?;
    Ok(annotation)
}

pub async fn update_annotation_note(
    pool: &SqlitePool,
    input: crate::models::UpdateAnnotationInput,
) -> AppResult<Annotation> {
    db::update_annotation_note(pool, &input.id, input.note_text.as_deref()).await?;
    db::get_annotation(pool, &input.id).await
}

pub async fn search_in_book(
    pool: &SqlitePool,
    paths: &DataPaths,
    book_id: &str,
    query: &str,
    options: Option<SearchOptions>,
) -> AppResult<Vec<SearchHit>> {
    let options = options.unwrap_or_default();
    let needle = query.trim();
    if needle.is_empty() {
        return Ok(vec![]);
    }

    let chapters = db::list_chapters(pool, book_id).await?;
    let mut chapter_lookup = Vec::with_capacity(chapters.len());

    for chapter in &chapters {
        let text = fs::read_to_string(&chapter.text_cache_path).unwrap_or_default();
        chapter_lookup.push((chapter.id.clone(), chapter.title.clone(), text));
    }

    let book_dir = paths.book_dir(book_id);
    if !crate::search::index_path(&book_dir).exists() && !chapter_lookup.is_empty() {
        let records: Vec<ChapterRecord> = chapter_lookup
            .iter()
            .map(|(id, title, text)| ChapterRecord {
                chapter_id: id.clone(),
                chapter_title: title.clone(),
                text: text.clone(),
            })
            .collect();
        let _ = rebuild_index(&book_dir, &records);
        let _ = db::update_book_index_status(pool, book_id, "completed").await;
    }

    let tantivy_hits = search_index(
        &book_dir,
        needle,
        &options,
        &chapter_lookup,
    )?;

    if !tantivy_hits.is_empty() {
        return Ok(tantivy_hits);
    }

    linear_search(&chapter_lookup, needle, &options)
}

fn linear_search(
    chapters: &[(String, String, String)],
    needle: &str,
    options: &SearchOptions,
) -> AppResult<Vec<SearchHit>> {
    let needle_cmp = if options.case_insensitive {
        needle.to_lowercase()
    } else {
        needle.to_string()
    };

    let mut hits = Vec::new();
    for (chapter_id, chapter_title, text) in chapters {
        collect_linear_matches(
            chapter_id,
            chapter_title,
            text,
            &needle_cmp,
            needle.len(),
            options,
            &mut hits,
        );
        if hits.len() >= options.limit {
            break;
        }
    }

    hits.truncate(options.limit);
    Ok(hits)
}

fn collect_linear_matches(
    chapter_id: &str,
    chapter_title: &str,
    text: &str,
    needle: &str,
    needle_len: usize,
    options: &SearchOptions,
    hits: &mut Vec<SearchHit>,
) {
    let haystack = if options.case_insensitive {
        text.to_lowercase()
    } else {
        text.to_string()
    };

    let mut start = 0;
    while hits.len() < options.limit {
        let Some(rel) = haystack[start..].find(needle) else {
            break;
        };
        let offset = start + rel;
        if options.whole_word && !is_word_boundary(&haystack, offset, needle.len()) {
            start = offset + needle.len().max(1);
            continue;
        }
        hits.push(SearchHit {
            chapter_id: chapter_id.to_string(),
            chapter_title: chapter_title.to_string(),
            snippet: extract_snippet(text, offset, needle_len),
            match_offset: offset,
        });
        start = offset + needle.len().max(1);
    }
}

fn is_word_boundary(text: &str, offset: usize, len: usize) -> bool {
    let before_ok = offset == 0 || !text[..offset].chars().last().is_some_and(is_word_char);
    let after_index = offset + len;
    let after_ok = after_index >= text.len()
        || !text[after_index..].chars().next().is_some_and(is_word_char);
    before_ok && after_ok
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_' || ('\u{4e00}'..='\u{9fff}').contains(&ch)
}

fn extract_snippet(text: &str, offset: usize, match_len: usize) -> String {
    let start = offset.saturating_sub(40);
    let end = (offset + match_len + 40).min(text.len());
    let mut snippet = text[start..end].to_string();
    if start > 0 {
        snippet = format!("…{snippet}");
    }
    if end < text.len() {
        snippet.push('…');
    }
    snippet
}

pub fn resolve_initial_chapter_id(
    book: &crate::models::Book,
    chapters: &[crate::models::Chapter],
) -> Option<String> {
    if let Some(anchor) = &book.current_anchor {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(anchor) {
            if let Some(id) = value.get("chapter_id").and_then(|v| v.as_str()) {
                if chapters.iter().any(|c| c.id == id) {
                    return Some(id.to_string());
                }
            }
        }
    }
    chapters.first().map(|c| c.id.clone())
}

pub fn resolve_initial_cfi(book: &crate::models::Book) -> Option<String> {
    let anchor = book.current_anchor.as_ref()?;
    let value = serde_json::from_str::<serde_json::Value>(anchor).ok()?;
    value.get("cfi").and_then(|v| v.as_str()).map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_snippet_adds_ellipsis() {
        let text = "a".repeat(100);
        let snippet = extract_snippet(&text, 50, 3);
        assert!(snippet.starts_with('…'));
        assert!(snippet.ends_with('…'));
    }

    #[test]
    fn linear_search_finds_multiple_matches() {
        let chapters = vec![(
            "c1".into(),
            "Chapter".into(),
            "foo bar foo baz".into(),
        )];
        let hits = linear_search(
            &chapters,
            "foo",
            &SearchOptions {
                case_insensitive: true,
                whole_word: true,
                limit: 10,
            },
        )
        .unwrap();
        assert_eq!(hits.len(), 2);
    }
}
