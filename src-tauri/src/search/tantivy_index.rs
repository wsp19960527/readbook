//! Tantivy 索引实现：章节全文索引的构建与 TopDocs 搜索。

use crate::error::{AppError, AppResult};
use crate::models::{SearchHit, SearchOptions};
use std::fs;
use std::path::{Path, PathBuf};
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::{Schema, STORED, STRING, TEXT, Value};
use tantivy::{doc, Index, IndexWriter, ReloadPolicy};

const INDEX_DIR: &str = "tantivy_index";
const CHAPTER_ID: &str = "chapter_id";
const CHAPTER_TITLE: &str = "chapter_title";
const BODY: &str = "body";

pub struct ChapterRecord {
    pub chapter_id: String,
    pub chapter_title: String,
    pub text: String,
}

pub fn index_path(book_dir: &Path) -> PathBuf {
    book_dir.join(INDEX_DIR)
}

fn build_schema() -> Schema {
    let mut builder = Schema::builder();
    builder.add_text_field(CHAPTER_ID, STRING | STORED);
    builder.add_text_field(CHAPTER_TITLE, STRING | STORED);
    builder.add_text_field(BODY, TEXT);
    builder.build()
}

pub fn rebuild_index(book_dir: &Path, chapters: &[ChapterRecord]) -> AppResult<()> {
    let path = index_path(book_dir);
    if path.exists() {
        fs::remove_dir_all(&path)?;
    }
    if chapters.is_empty() {
        return Ok(());
    }

    fs::create_dir_all(&path)?;
    let schema = build_schema();
    let index = Index::create_in_dir(&path, schema.clone()).map_err(map_tantivy_err)?;
    let mut writer: IndexWriter = index
        .writer(50_000_000)
        .map_err(map_tantivy_err)?;

    let id_field = schema.get_field(CHAPTER_ID).unwrap();
    let title_field = schema.get_field(CHAPTER_TITLE).unwrap();
    let body_field = schema.get_field(BODY).unwrap();

    for chapter in chapters {
        writer
            .add_document(doc!(
                id_field => chapter.chapter_id.clone(),
                title_field => chapter.chapter_title.clone(),
                body_field => chapter.text.clone(),
            ))
            .map_err(map_tantivy_err)?;
    }
    writer.commit().map_err(map_tantivy_err)?;
    Ok(())
}

pub fn search_index(
    book_dir: &Path,
    query: &str,
    options: &SearchOptions,
    chapters: &[(String, String, String)],
) -> AppResult<Vec<SearchHit>> {
    let path = index_path(book_dir);
    if !path.exists() {
        return Ok(vec![]);
    }

    let index = Index::open_in_dir(&path).map_err(map_tantivy_err)?;
    let reader = index
        .reader_builder()
        .reload_policy(ReloadPolicy::OnCommitWithDelay)
        .try_into()
        .map_err(map_tantivy_err)?;
    let searcher = reader.searcher();
    let schema = index.schema();
    let body_field = schema.get_field(BODY).unwrap();

    let parser = QueryParser::for_index(&index, vec![body_field]);
    let parsed = match parser.parse_query(query) {
        Ok(query) => query,
        Err(_) => return Ok(vec![]),
    };

    let top_chapters = options.limit.min(20).max(1);
    let top_docs = searcher
        .search(&parsed, &TopDocs::with_limit(top_chapters))
        .map_err(map_tantivy_err)?;

    let id_field = schema.get_field(CHAPTER_ID).unwrap();
    let mut hits = Vec::new();
    let needle = if options.case_insensitive {
        query.to_lowercase()
    } else {
        query.to_string()
    };

    for (_score, doc_address) in top_docs {
        let stored: tantivy::TantivyDocument = searcher.doc(doc_address).map_err(map_tantivy_err)?;
        let chapter_id = stored
            .get_first(id_field)
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let Some((_, title, text)) = chapters
            .iter()
            .find(|(id, _, _)| id == &chapter_id)
        else {
            continue;
        };

        collect_matches_in_text(
            &chapter_id,
            title,
            text,
            &needle,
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

fn collect_matches_in_text(
    chapter_id: &str,
    chapter_title: &str,
    text: &str,
    needle: &str,
    options: &SearchOptions,
    hits: &mut Vec<SearchHit>,
) {
    if needle.is_empty() {
        return;
    }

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
            snippet: extract_snippet(text, offset, needle.len()),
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

fn map_tantivy_err(err: tantivy::TantivyError) -> AppError {
    AppError::IoError(err.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn rebuild_and_search_finds_chapter() {
        let dir = tempdir().unwrap();
        let chapters = vec![ChapterRecord {
            chapter_id: "c1".into(),
            chapter_title: "Intro".into(),
            text: "Clean code is important for maintenance.".into(),
        }];
        rebuild_index(dir.path(), &chapters).unwrap();

        let lookup = vec![("c1".into(), "Intro".into(), chapters[0].text.clone())];
        let hits = search_index(
            dir.path(),
            "clean",
            &SearchOptions {
                case_insensitive: true,
                whole_word: false,
                limit: 10,
            },
            &lookup,
        )
        .unwrap();

        assert_eq!(hits.len(), 1);
        assert!(hits[0].snippet.to_lowercase().contains("clean"));
    }
}
