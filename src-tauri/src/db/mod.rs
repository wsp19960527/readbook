use crate::error::AppResult;
use crate::models::{
    AiMessage, Annotation, AppSettings, Book, Chapter, ChunkRecord, GetBooksFilter, Mindmap, Note,
    ReadingProgressInput, Summary, Tag,
};
use sqlx::{sqlite::SqliteConnectOptions, SqlitePool};
use std::str::FromStr;

const MIGRATION_001: &str = include_str!("migrations/001_init.sql");
const MIGRATION_002: &str = include_str!("migrations/002_reader.sql");
const MIGRATION_003: &str = include_str!("migrations/003_annotation_mark_type.sql");
const MIGRATION_004: &str = include_str!("migrations/004_dict_entries.sql");
const MIGRATION_005: &str = include_str!("migrations/005_notes.sql");
const MIGRATION_006: &str = include_str!("migrations/006_tags.sql");
const MIGRATION_007: &str = include_str!("migrations/007_rag.sql");
const MIGRATION_008: &str = include_str!("migrations/008_mindmaps.sql");
const MIGRATION_009: &str = include_str!("migrations/009_reading_sessions.sql");

pub async fn init_pool(db_path: &str) -> AppResult<SqlitePool> {
    let options = SqliteConnectOptions::from_str(&format!("sqlite:{db_path}"))?
        .create_if_missing(true)
        .foreign_keys(true);

    let pool = SqlitePool::connect_with(options).await?;
    run_migrations(&pool).await?;
    Ok(pool)
}

async fn run_migrations(pool: &SqlitePool) -> AppResult<()> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY NOT NULL,
            applied_at TEXT NOT NULL
        )",
    )
    .execute(pool)
    .await?;

    let version: Option<(i64,)> =
        sqlx::query_as("SELECT MAX(version) FROM schema_migrations")
            .fetch_optional(pool)
            .await?;
    let current = version.map(|v| v.0).unwrap_or(0);

    if current < 1 {
        sqlx::query(MIGRATION_001).execute(pool).await?;
        mark_migration(pool, 1).await?;
    }

    if current < 2 {
        for statement in MIGRATION_002.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            if let Err(err) = sqlx::query(statement).execute(pool).await {
                let msg = err.to_string();
                if !msg.contains("duplicate column") {
                    return Err(err.into());
                }
            }
        }
        mark_migration(pool, 2).await?;
    }

    if current < 3 {
        for statement in MIGRATION_003.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            if let Err(err) = sqlx::query(statement).execute(pool).await {
                let msg = err.to_string();
                if !msg.contains("duplicate column") {
                    return Err(err.into());
                }
            }
        }
        mark_migration(pool, 3).await?;
    }

    if current < 4 {
        for statement in MIGRATION_004.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            sqlx::query(statement).execute(pool).await?;
        }
        mark_migration(pool, 4).await?;
    }

    if current < 5 {
        for statement in MIGRATION_005.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            sqlx::query(statement).execute(pool).await?;
        }
        mark_migration(pool, 5).await?;
    }

    if current < 6 {
        for statement in MIGRATION_006.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            sqlx::query(statement).execute(pool).await?;
        }
        mark_migration(pool, 6).await?;
    }

    if current < 7 {
        for statement in MIGRATION_007.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            sqlx::query(statement).execute(pool).await?;
        }
        mark_migration(pool, 7).await?;
    }

    if current < 8 {
        for statement in MIGRATION_008.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            sqlx::query(statement).execute(pool).await?;
        }
        mark_migration(pool, 8).await?;
    }

    if current < 9 {
        for statement in MIGRATION_009.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            sqlx::query(statement).execute(pool).await?;
        }
        mark_migration(pool, 9).await?;
    }

    Ok(())
}

async fn mark_migration(pool: &SqlitePool, version: i64) -> AppResult<()> {
    sqlx::query("INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (?, ?)")
        .bind(version)
        .bind(crate::models::now_iso())
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn insert_book(pool: &SqlitePool, book: &Book) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO books (
            id, title, author, publisher, isbn, language, format,
            file_path, cover_path, page_count, progress, current_anchor,
            index_status, status, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&book.id)
    .bind(&book.title)
    .bind(&book.author)
    .bind(&book.publisher)
    .bind(&book.isbn)
    .bind(&book.language)
    .bind(&book.format)
    .bind(&book.file_path)
    .bind(&book.cover_path)
    .bind(book.page_count)
    .bind(book.progress)
    .bind(&book.current_anchor)
    .bind(&book.index_status)
    .bind(&book.status)
    .bind(&book.created_at)
    .bind(&book.updated_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_book(pool: &SqlitePool, book_id: &str) -> AppResult<Book> {
    let book = sqlx::query_as::<_, Book>("SELECT * FROM books WHERE id = ?")
        .bind(book_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| crate::error::AppError::BookNotFound(book_id.to_string()))?;
    Ok(book)
}

pub async fn list_books(pool: &SqlitePool, filter: &GetBooksFilter) -> AppResult<Vec<Book>> {
    let books = if let Some(tag_id) = &filter.tag_id {
        sqlx::query_as::<_, Book>(
            r#"
            SELECT b.* FROM books b
            INNER JOIN book_tags bt ON bt.book_id = b.id
            WHERE b.status = 'active' AND bt.tag_id = ?
            ORDER BY (b.progress > 0) DESC,
                     CASE WHEN b.progress > 0 THEN b.updated_at ELSE b.created_at END DESC
            "#,
        )
        .bind(tag_id)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, Book>(
            r#"
            SELECT * FROM books
            WHERE status = 'active'
            ORDER BY (progress > 0) DESC,
                     CASE WHEN progress > 0 THEN updated_at ELSE created_at END DESC
            "#,
        )
        .fetch_all(pool)
        .await?
    };
    Ok(books)
}

pub async fn list_tags(pool: &SqlitePool) -> AppResult<Vec<Tag>> {
    let tags = sqlx::query_as::<_, Tag>("SELECT * FROM tags ORDER BY name COLLATE NOCASE ASC")
        .fetch_all(pool)
        .await?;
    Ok(tags)
}

pub async fn get_tag_by_name(pool: &SqlitePool, name: &str) -> AppResult<Option<Tag>> {
    let tag = sqlx::query_as::<_, Tag>("SELECT * FROM tags WHERE name = ?")
        .bind(name)
        .fetch_optional(pool)
        .await?;
    Ok(tag)
}

pub async fn insert_tag(pool: &SqlitePool, tag: &Tag) -> AppResult<()> {
    sqlx::query("INSERT INTO tags (id, name, color) VALUES (?, ?, ?)")
        .bind(&tag.id)
        .bind(&tag.name)
        .bind(&tag.color)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_tags_for_book(pool: &SqlitePool, book_id: &str) -> AppResult<Vec<Tag>> {
    let tags = sqlx::query_as::<_, Tag>(
        r#"
        SELECT t.* FROM tags t
        INNER JOIN book_tags bt ON bt.tag_id = t.id
        WHERE bt.book_id = ?
        ORDER BY t.name COLLATE NOCASE ASC
        "#,
    )
    .bind(book_id)
    .fetch_all(pool)
    .await?;
    Ok(tags)
}

pub async fn list_tags_for_books(
    pool: &SqlitePool,
    book_ids: &[String],
) -> AppResult<std::collections::HashMap<String, Vec<Tag>>> {
    use std::collections::HashMap;

    if book_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let placeholders = book_ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let sql = format!(
        r#"
        SELECT bt.book_id, t.id, t.name, t.color FROM tags t
        INNER JOIN book_tags bt ON bt.tag_id = t.id
        WHERE bt.book_id IN ({placeholders})
        ORDER BY t.name COLLATE NOCASE ASC
        "#
    );

    let mut query = sqlx::query_as::<_, (String, String, String, String)>(&sql);
    for id in book_ids {
        query = query.bind(id);
    }

    let rows = query.fetch_all(pool).await?;
    let mut map: HashMap<String, Vec<Tag>> = HashMap::new();
    for (book_id, id, name, color) in rows {
        map.entry(book_id)
            .or_default()
            .push(Tag { id, name, color });
    }
    Ok(map)
}

pub async fn attach_book_tag(pool: &SqlitePool, book_id: &str, tag_id: &str) -> AppResult<()> {
    sqlx::query("INSERT OR IGNORE INTO book_tags (book_id, tag_id) VALUES (?, ?)")
        .bind(book_id)
        .bind(tag_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_book_index_status(
    pool: &SqlitePool,
    book_id: &str,
    status: &str,
) -> AppResult<()> {
    sqlx::query("UPDATE books SET index_status = ? WHERE id = ?")
        .bind(status)
        .bind(book_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn detach_book_tag(pool: &SqlitePool, book_id: &str, tag_id: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM book_tags WHERE book_id = ? AND tag_id = ?")
        .bind(book_id)
        .bind(tag_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete_orphan_tags(pool: &SqlitePool) -> AppResult<()> {
    sqlx::query(
        r#"
        DELETE FROM tags
        WHERE id NOT IN (SELECT DISTINCT tag_id FROM book_tags)
        "#,
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_chunks_for_book(pool: &SqlitePool, book_id: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM chunks WHERE book_id = ?")
        .bind(book_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn insert_chunk(pool: &SqlitePool, chunk: &ChunkRecord) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO chunks (
            id, book_id, chapter_id, chunk_index, anchor, text_preview, token_count, vector_id
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&chunk.id)
    .bind(&chunk.book_id)
    .bind(&chunk.chapter_id)
    .bind(chunk.chunk_index)
    .bind(&chunk.anchor)
    .bind(&chunk.text_preview)
    .bind(chunk.token_count)
    .bind(&chunk.vector_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn count_chunks(pool: &SqlitePool, book_id: &str) -> AppResult<i64> {
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM chunks WHERE book_id = ?")
        .bind(book_id)
        .fetch_one(pool)
        .await?;
    Ok(count.0)
}

pub async fn delete_summaries_for_book(pool: &SqlitePool, book_id: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM summaries WHERE book_id = ?")
        .bind(book_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn upsert_summary(pool: &SqlitePool, summary: &Summary) -> AppResult<()> {
    if let Some(chapter_id) = &summary.chapter_id {
        sqlx::query(
            "DELETE FROM summaries WHERE book_id = ? AND summary_type = ? AND chapter_id = ?",
        )
        .bind(&summary.book_id)
        .bind(&summary.summary_type)
        .bind(chapter_id)
        .execute(pool)
        .await?;
    } else {
        sqlx::query(
            "DELETE FROM summaries WHERE book_id = ? AND summary_type = ? AND chapter_id IS NULL",
        )
        .bind(&summary.book_id)
        .bind(&summary.summary_type)
        .execute(pool)
        .await?;
    }
    sqlx::query(
        r#"
        INSERT INTO summaries (
            id, book_id, chapter_id, summary_type, content, token_count, model, created_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&summary.id)
    .bind(&summary.book_id)
    .bind(&summary.chapter_id)
    .bind(&summary.summary_type)
    .bind(&summary.content)
    .bind(summary.token_count)
    .bind(&summary.model)
    .bind(&summary.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_summaries(pool: &SqlitePool, book_id: &str) -> AppResult<Vec<Summary>> {
    let rows = sqlx::query_as::<_, Summary>(
        "SELECT * FROM summaries WHERE book_id = ? ORDER BY summary_type, chapter_id",
    )
    .bind(book_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_mindmap(pool: &SqlitePool, book_id: &str) -> AppResult<Option<Mindmap>> {
    let row = sqlx::query_as::<_, Mindmap>("SELECT * FROM mindmaps WHERE book_id = ?")
        .bind(book_id)
        .fetch_optional(pool)
        .await?;
    Ok(row)
}

pub async fn upsert_mindmap(pool: &SqlitePool, mindmap: &Mindmap) -> AppResult<()> {
    sqlx::query("DELETE FROM mindmaps WHERE book_id = ?")
        .bind(&mindmap.book_id)
        .execute(pool)
        .await?;
    sqlx::query(
        r#"
        INSERT INTO mindmaps (id, book_id, content_json, model, created_at)
        VALUES (?, ?, ?, ?, ?)
        "#,
    )
    .bind(&mindmap.id)
    .bind(&mindmap.book_id)
    .bind(&mindmap.content_json)
    .bind(&mindmap.model)
    .bind(&mindmap.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn insert_reading_session(
    pool: &SqlitePool,
    session: &crate::models::ReadingSession,
) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO reading_sessions (
            id, book_id, day, started_at, ended_at, duration_seconds, pages_read
        ) VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&session.id)
    .bind(&session.book_id)
    .bind(&session.day)
    .bind(&session.started_at)
    .bind(&session.ended_at)
    .bind(session.duration_seconds)
    .bind(session.pages_read)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn sum_reading_seconds_by_day(
    pool: &SqlitePool,
    since_day: &str,
) -> AppResult<Vec<(String, i64)>> {
    let rows = sqlx::query_as::<_, (String, i64)>(
        "SELECT day, COALESCE(SUM(duration_seconds), 0) AS seconds
         FROM reading_sessions
         WHERE day >= ?
         GROUP BY day
         ORDER BY day ASC",
    )
    .bind(since_day)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn sum_reading_seconds_by_book(
    pool: &SqlitePool,
    since_day: &str,
) -> AppResult<Vec<(String, i64)>> {
    let rows = sqlx::query_as::<_, (String, i64)>(
        "SELECT book_id, COALESCE(SUM(duration_seconds), 0) AS seconds
         FROM reading_sessions
         WHERE day >= ?
         GROUP BY book_id
         ORDER BY seconds DESC",
    )
    .bind(since_day)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn total_reading_seconds(pool: &SqlitePool) -> AppResult<i64> {
    let row: (i64,) = sqlx::query_as(
        "SELECT COALESCE(SUM(duration_seconds), 0) FROM reading_sessions",
    )
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

pub async fn insert_ai_message(pool: &SqlitePool, message: &AiMessage) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO ai_messages (id, book_id, role, content, citations_json, created_at)
        VALUES (?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&message.id)
    .bind(&message.book_id)
    .bind(&message.role)
    .bind(&message.content)
    .bind(&message.citations_json)
    .bind(&message.created_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_ai_messages(pool: &SqlitePool, book_id: &str) -> AppResult<Vec<AiMessage>> {
    let rows = sqlx::query_as::<_, AiMessage>(
        "SELECT * FROM ai_messages WHERE book_id = ? ORDER BY created_at ASC",
    )
    .bind(book_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn insert_chapter(pool: &SqlitePool, chapter: &Chapter) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO chapters (
            id, book_id, title, chapter_index, anchor_start,
            text_cache_path, html_cache_path, word_count
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&chapter.id)
    .bind(&chapter.book_id)
    .bind(&chapter.title)
    .bind(chapter.chapter_index)
    .bind(&chapter.anchor_start)
    .bind(&chapter.text_cache_path)
    .bind(&chapter.html_cache_path)
    .bind(chapter.word_count)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_chapters(pool: &SqlitePool, book_id: &str) -> AppResult<Vec<Chapter>> {
    let chapters = sqlx::query_as::<_, Chapter>(
        "SELECT * FROM chapters WHERE book_id = ? ORDER BY chapter_index ASC",
    )
    .bind(book_id)
    .fetch_all(pool)
    .await?;
    Ok(chapters)
}

pub async fn get_chapter(pool: &SqlitePool, chapter_id: &str) -> AppResult<Chapter> {
    let chapter = sqlx::query_as::<_, Chapter>("SELECT * FROM chapters WHERE id = ?")
        .bind(chapter_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| crate::error::AppError::Other(format!("chapter not found: {chapter_id}")))?;
    Ok(chapter)
}

pub async fn update_reading_progress(
    pool: &SqlitePool,
    input: &ReadingProgressInput,
) -> AppResult<()> {
    let anchor = if let Some(page_index) = input.page_index {
        serde_json::json!({ "page_index": page_index })
    } else if let Some(cfi) = &input.cfi {
        serde_json::json!({ "cfi": cfi })
    } else if let Some(chapter_id) = &input.chapter_id {
        serde_json::json!({ "chapter_id": chapter_id })
    } else {
        serde_json::json!({})
    };
    sqlx::query(
        "UPDATE books SET progress = ?, current_anchor = ?, updated_at = ? WHERE id = ?",
    )
    .bind(input.progress)
    .bind(anchor.to_string())
    .bind(crate::models::now_iso())
    .bind(&input.book_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn insert_annotation(pool: &SqlitePool, annotation: &Annotation) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO annotations (
            id, book_id, chapter_id, anchor_type, anchor_value, color, mark_type,
            selected_text, note_text, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&annotation.id)
    .bind(&annotation.book_id)
    .bind(&annotation.chapter_id)
    .bind(&annotation.anchor_type)
    .bind(&annotation.anchor_value)
    .bind(&annotation.color)
    .bind(&annotation.mark_type)
    .bind(&annotation.selected_text)
    .bind(&annotation.note_text)
    .bind(&annotation.created_at)
    .bind(&annotation.updated_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_annotations(pool: &SqlitePool, book_id: &str) -> AppResult<Vec<Annotation>> {
    let rows = sqlx::query_as::<_, Annotation>(
        "SELECT * FROM annotations WHERE book_id = ? ORDER BY created_at DESC",
    )
    .bind(book_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn list_annotations_scoped(
    pool: &SqlitePool,
    book_ids: Option<&[String]>,
) -> AppResult<Vec<Annotation>> {
    let rows = if let Some(ids) = book_ids {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
        let sql = format!(
            "SELECT * FROM annotations WHERE book_id IN ({placeholders}) ORDER BY updated_at DESC"
        );
        let mut query = sqlx::query_as::<_, Annotation>(&sql);
        for id in ids {
            query = query.bind(id);
        }
        query.fetch_all(pool).await?
    } else {
        sqlx::query_as::<_, Annotation>(
            "SELECT * FROM annotations ORDER BY updated_at DESC",
        )
        .fetch_all(pool)
        .await?
    };
    Ok(rows)
}

pub async fn get_annotation(pool: &SqlitePool, annotation_id: &str) -> AppResult<Annotation> {
    let row = sqlx::query_as::<_, Annotation>("SELECT * FROM annotations WHERE id = ?")
        .bind(annotation_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| {
            crate::error::AppError::Other(format!("annotation not found: {annotation_id}"))
        })?;
    Ok(row)
}

pub async fn delete_annotation(pool: &SqlitePool, annotation_id: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM annotations WHERE id = ?")
        .bind(annotation_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn update_annotation_note(
    pool: &SqlitePool,
    annotation_id: &str,
    note_text: Option<&str>,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE annotations SET note_text = ?, updated_at = ? WHERE id = ?",
    )
    .bind(note_text)
    .bind(crate::models::now_iso())
    .bind(annotation_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_book(pool: &SqlitePool, book_id: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM books WHERE id = ?")
        .bind(book_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn clear_book_content(pool: &SqlitePool, book_id: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM annotations WHERE book_id = ?")
        .bind(book_id)
        .execute(pool)
        .await?;
    sqlx::query("DELETE FROM notes WHERE book_id = ?")
        .bind(book_id)
        .execute(pool)
        .await?;
    sqlx::query("DELETE FROM chapters WHERE book_id = ?")
        .bind(book_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn insert_note(pool: &SqlitePool, note: &Note) -> AppResult<()> {
    sqlx::query(
        r#"
        INSERT INTO notes (
            id, book_id, anchor, title, content_json, content_md, is_card, created_at, updated_at
        ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&note.id)
    .bind(&note.book_id)
    .bind(&note.anchor)
    .bind(&note.title)
    .bind(&note.content_json)
    .bind(&note.content_md)
    .bind(note.is_card)
    .bind(&note.created_at)
    .bind(&note.updated_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn get_note(pool: &SqlitePool, note_id: &str) -> AppResult<Note> {
    let row = sqlx::query_as::<_, Note>("SELECT * FROM notes WHERE id = ?")
        .bind(note_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| crate::error::AppError::Other(format!("note not found: {note_id}")))?;
    Ok(row)
}

pub async fn list_notes(pool: &SqlitePool, book_id: Option<&str>) -> AppResult<Vec<Note>> {
    let rows = if let Some(book_id) = book_id {
        sqlx::query_as::<_, Note>(
            "SELECT * FROM notes WHERE book_id = ? ORDER BY updated_at DESC",
        )
        .bind(book_id)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, Note>("SELECT * FROM notes ORDER BY updated_at DESC")
            .fetch_all(pool)
            .await?
    };
    Ok(rows)
}

pub async fn update_note(
    pool: &SqlitePool,
    note_id: &str,
    title: &str,
    content_json: &str,
    content_md: &str,
) -> AppResult<()> {
    sqlx::query(
        "UPDATE notes SET title = ?, content_json = ?, content_md = ?, updated_at = ? WHERE id = ?",
    )
    .bind(title)
    .bind(content_json)
    .bind(content_md)
    .bind(crate::models::now_iso())
    .bind(note_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_note(pool: &SqlitePool, note_id: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM notes WHERE id = ?")
        .bind(note_id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn get_setting(pool: &SqlitePool, key: &str) -> AppResult<Option<String>> {
    let row: Option<(String,)> = sqlx::query_as("SELECT value FROM settings WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| r.0))
}

pub async fn set_setting(pool: &SqlitePool, key: &str, value: &str) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO settings (key, value) VALUES (?, ?)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
    )
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn load_settings(pool: &SqlitePool) -> AppResult<AppSettings> {
    let mut settings = AppSettings::defaults();
    if let Some(v) = get_setting(pool, "llm.provider").await? {
        settings.llm_provider = v;
    }
    if let Some(v) = get_setting(pool, "llm.base_url").await? {
        settings.llm_base_url = v;
    }
    if let Some(v) = get_setting(pool, "llm.model").await? {
        settings.llm_model = v;
    }
    if let Some(v) = get_setting(pool, "llm.api_key").await? {
        settings.llm_api_key = v;
    }
    if let Some(v) = get_setting(pool, "llm.max_tokens").await? {
        settings.llm_max_tokens = v.parse().unwrap_or(2048);
    }
    if let Some(v) = get_setting(pool, "llm.temperature").await? {
        settings.llm_temperature = v.parse().unwrap_or(0.3);
    }
    if let Some(v) = get_setting(pool, "embed.provider").await? {
        settings.embed_provider = v;
    }
    if let Some(v) = get_setting(pool, "embed.base_url").await? {
        settings.embed_base_url = v;
    }
    if let Some(v) = get_setting(pool, "embed.model").await? {
        settings.embed_model = v;
    }
    if let Some(v) = get_setting(pool, "embed.dim").await? {
        settings.embed_dim = v.parse().unwrap_or(768);
    }
    Ok(settings)
}

pub async fn save_settings(pool: &SqlitePool, settings: &AppSettings) -> AppResult<()> {
    let llm_base_url = settings.llm_base_url.trim();
    let llm_api_key = settings.llm_api_key.trim();
    set_setting(pool, "llm.provider", settings.llm_provider.trim()).await?;
    set_setting(pool, "llm.base_url", llm_base_url).await?;
    set_setting(pool, "llm.model", settings.llm_model.trim()).await?;
    set_setting(pool, "llm.api_key", llm_api_key).await?;
    set_setting(pool, "llm.max_tokens", &settings.llm_max_tokens.to_string()).await?;
    set_setting(
        pool,
        "llm.temperature",
        &settings.llm_temperature.to_string(),
    )
    .await?;
    set_setting(pool, "embed.provider", &settings.embed_provider).await?;
    set_setting(pool, "embed.base_url", &settings.embed_base_url).await?;
    set_setting(pool, "embed.model", &settings.embed_model).await?;
    set_setting(pool, "embed.dim", &settings.embed_dim.to_string()).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{GetBooksFilter, ReadingProgressInput};

    fn sample_book(id: &str, title: &str, progress: f64, created_at: &str, updated_at: &str) -> Book {
        Book {
            id: id.into(),
            title: title.into(),
            author: None,
            publisher: None,
            isbn: None,
            language: None,
            format: "epub".into(),
            file_path: format!("/tmp/{id}.epub"),
            cover_path: None,
            page_count: None,
            progress,
            current_anchor: None,
            index_status: "ready".into(),
            status: "active".into(),
            created_at: created_at.into(),
            updated_at: updated_at.into(),
        }
    }

    #[tokio::test]
    async fn list_books_orders_by_recent_read_first() {
        let pool = init_pool(":memory:").await.expect("init pool");

        insert_book(
            &pool,
            &sample_book("a", "Old read", 0.5, "2026-01-01T00:00:00Z", "2026-01-02T00:00:00Z"),
        )
        .await
        .unwrap();
        insert_book(
            &pool,
            &sample_book("b", "Latest read", 0.2, "2026-01-01T00:00:00Z", "2026-01-05T00:00:00Z"),
        )
        .await
        .unwrap();
        insert_book(
            &pool,
            &sample_book("c", "Unread new", 0.0, "2026-01-04T00:00:00Z", "2026-01-04T00:00:00Z"),
        )
        .await
        .unwrap();
        insert_book(
            &pool,
            &sample_book("d", "Unread old", 0.0, "2026-01-03T00:00:00Z", "2026-01-03T00:00:00Z"),
        )
        .await
        .unwrap();

        let books = list_books(&pool, &GetBooksFilter::default()).await.unwrap();
        let ids: Vec<&str> = books.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, vec!["b", "a", "c", "d"]);
    }

    #[tokio::test]
    async fn saving_progress_moves_book_to_front() {
        let pool = init_pool(":memory:").await.expect("init pool");

        insert_book(
            &pool,
            &sample_book("a", "Book A", 0.0, "2026-01-01T00:00:00Z", "2026-01-01T00:00:00Z"),
        )
        .await
        .unwrap();
        insert_book(
            &pool,
            &sample_book("b", "Book B", 0.0, "2026-01-02T00:00:00Z", "2026-01-02T00:00:00Z"),
        )
        .await
        .unwrap();

        update_reading_progress(
            &pool,
            &ReadingProgressInput {
                book_id: "a".into(),
                progress: 0.1,
                cfi: None,
                chapter_id: None,
                page_index: None,
            },
        )
        .await
        .unwrap();

        let books = list_books(&pool, &GetBooksFilter::default()).await.unwrap();
        assert_eq!(books.first().map(|b| b.id.as_str()), Some("a"));
    }
}
