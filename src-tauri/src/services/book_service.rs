use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{now_iso, Book, BookImportResult};
use crate::parser;
use crate::storage::DataPaths;
use sqlx::SqlitePool;
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

pub async fn import_book(
    pool: &SqlitePool,
    paths: &DataPaths,
    source_path: &str,
) -> BookImportResult {
    match import_book_inner(pool, paths, source_path).await {
        Ok(book) => BookImportResult {
            success: true,
            book: Some(book),
            path: source_path.to_string(),
            error: None,
        },
        Err(err) => BookImportResult {
            success: false,
            book: None,
            path: source_path.to_string(),
            error: Some(err.to_string()),
        },
    }
}

async fn import_book_inner(
    pool: &SqlitePool,
    paths: &DataPaths,
    source_path: &str,
) -> AppResult<Book> {
    let path = PathBuf::from(source_path);
    if !path.exists() {
        return Err(AppError::IoError(format!("file not found: {source_path}")));
    }

    let meta = parser::parse_metadata(&path)?;
    let book_id = Uuid::new_v4().to_string();
    let stored_path = paths.copy_book_file(&book_id, &path, &meta.format)?;
    let now = now_iso();

    let book = Book {
        id: book_id,
        title: meta.title,
        author: meta.author,
        publisher: meta.publisher,
        isbn: meta.isbn,
        language: meta.language,
        format: meta.format,
        file_path: stored_path,
        cover_path: None,
        page_count: meta.page_count,
        progress: 0.0,
        current_anchor: None,
        index_status: "pending".to_string(),
        status: "active".to_string(),
        created_at: now.clone(),
        updated_at: now,
    };

    db::insert_book(pool, &book).await?;
    crate::services::content_service::build_book_content(pool, paths, &book).await?;
    Ok(book)
}

pub async fn delete_book(
    pool: &SqlitePool,
    paths: &DataPaths,
    book_id: &str,
) -> AppResult<()> {
    let book = db::get_book(pool, book_id).await?;
    db::delete_book(pool, book_id).await?;

    let book_dir = paths.book_dir(&book.id);
    if book_dir.exists() {
        fs::remove_dir_all(&book_dir)?;
    }

    Ok(())
}
