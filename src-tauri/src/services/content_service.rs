//! 内容解析入库：EPUB/TXT 章节写入 SQLite 并重建 Tantivy 全文索引。

use crate::db;
use crate::error::AppResult;
use crate::models::{Book, Chapter};
use crate::parser::{extract_epub_chapters, extract_txt_chapter, ParsedChapter};
use crate::search::{rebuild_index, ChapterRecord};
use crate::storage::DataPaths;
use sqlx::SqlitePool;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub async fn build_book_content(
    pool: &SqlitePool,
    paths: &DataPaths,
    book: &Book,
) -> AppResult<()> {
    let source = PathBuf::from(&book.file_path);
    let parsed = match book.format.as_str() {
        "epub" => extract_epub_chapters(&source)?,
        "txt" => vec![extract_txt_chapter(&source)?],
        other => {
            return Err(crate::error::AppError::ParseError(format!(
                "reading not supported yet for format: {other}"
            )));
        }
    };

    let parsed_dir = paths.book_dir(&book.id).join("parsed");
    fs::create_dir_all(&parsed_dir)?;

    for chapter in parsed {
        persist_chapter(pool, book, &parsed_dir, chapter).await?;
    }

    rebuild_search_index(pool, paths, &book.id).await?;
    Ok(())
}

pub async fn rebuild_book_content(
    pool: &SqlitePool,
    paths: &DataPaths,
    book_id: &str,
) -> AppResult<()> {
    let book = db::get_book(pool, book_id).await?;
    db::clear_book_content(pool, book_id).await?;

    let parsed_dir = paths.book_dir(&book.id).join("parsed");
    if parsed_dir.exists() {
        fs::remove_dir_all(&parsed_dir)?;
    }

    build_book_content(pool, paths, &book).await
}

async fn persist_chapter(
    pool: &SqlitePool,
    book: &Book,
    parsed_dir: &Path,
    parsed: ParsedChapter,
) -> AppResult<()> {
    let chapter_id = Uuid::new_v4().to_string();
    let html_path = parsed_dir.join(format!("chapter_{:04}.html", parsed.index));
    let text_path = parsed_dir.join(format!("chapter_{:04}.txt", parsed.index));

    fs::write(&html_path, &parsed.html)?;
    fs::write(&text_path, &parsed.text)?;

    let word_count = parsed.text.split_whitespace().count() as i64;
    let chapter = Chapter {
        id: chapter_id,
        book_id: book.id.clone(),
        title: parsed.title,
        chapter_index: parsed.index,
        anchor_start: Some(format!("chapter:{}", parsed.index)),
        text_cache_path: text_path.to_string_lossy().to_string(),
        html_cache_path: Some(html_path.to_string_lossy().to_string()),
        word_count: Some(word_count),
    };

    db::insert_chapter(pool, &chapter).await?;
    Ok(())
}

async fn rebuild_search_index(
    pool: &SqlitePool,
    paths: &DataPaths,
    book_id: &str,
) -> AppResult<()> {
    let chapters = db::list_chapters(pool, book_id).await?;
    let mut records = Vec::with_capacity(chapters.len());

    for chapter in &chapters {
        let text = fs::read_to_string(&chapter.text_cache_path).unwrap_or_default();
        records.push(ChapterRecord {
            chapter_id: chapter.id.clone(),
            chapter_title: chapter.title.clone(),
            text,
        });
    }

    rebuild_index(&paths.book_dir(book_id), &records)?;
    db::update_book_index_status(pool, book_id, "completed").await?;
    let _ = crate::services::index_pipeline::index_book_vectors(pool, paths, book_id).await;
    Ok(())
}
