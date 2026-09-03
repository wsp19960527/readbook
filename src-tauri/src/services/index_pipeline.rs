//! 索引流水线：分块 → 嵌入 → LanceDB 写入，导入/更新书籍后异步执行。

use crate::db;
use crate::error::AppResult;
use crate::models::{ChunkRecord, now_iso};
use crate::rag::{chunk_text, delete_book_vectors, embed_config, embed_texts, upsert_vectors, VectorRecord, VectorStoreMeta};
use crate::storage::DataPaths;
use sqlx::SqlitePool;
use std::fs;
use uuid::Uuid;

struct PendingChunk {
    id: String,
    chapter_id: String,
    chapter_title: String,
    chunk_index: i64,
    anchor: Option<String>,
    text: String,
    text_preview: String,
    token_count: i64,
}

pub async fn index_book_vectors(
    pool: &SqlitePool,
    paths: &DataPaths,
    book_id: &str,
) -> AppResult<i64> {
    db::update_book_index_status(pool, book_id, "chunking").await?;
    db::delete_chunks_for_book(pool, book_id).await?;
    let _ = delete_book_vectors(&paths.vectors_path(), book_id).await;

    let settings = db::load_settings(pool).await?;
    let chapters = db::list_chapters(pool, book_id).await?;
    let mut pending = Vec::new();

    for chapter in &chapters {
        let text = fs::read_to_string(&chapter.text_cache_path).unwrap_or_default();
        for chunk in chunk_text(&text) {
            pending.push(PendingChunk {
                id: Uuid::new_v4().to_string(),
                chapter_id: chapter.id.clone(),
                chapter_title: chapter.title.clone(),
                chunk_index: chunk.chunk_index as i64,
                anchor: chapter.anchor_start.clone(),
                text: chunk.text,
                text_preview: chunk.text_preview,
                token_count: chunk.token_count as i64,
            });
        }
    }

    if pending.is_empty() {
        db::update_book_index_status(pool, book_id, "completed").await?;
        return Ok(0);
    }

    db::update_book_index_status(pool, book_id, "embedding").await?;
    let embed_cfg = embed_config(&settings);
    let texts: Vec<String> = pending.iter().map(|p| p.text.clone()).collect();
    let embeddings = match embed_texts(&settings, &texts).await {
        Ok(v) => v,
        Err(_) => {
            for item in &pending {
                db::insert_chunk(
                    pool,
                    &ChunkRecord {
                        id: item.id.clone(),
                        book_id: book_id.to_string(),
                        chapter_id: item.chapter_id.clone(),
                        chunk_index: item.chunk_index,
                        anchor: item.anchor.clone(),
                        text_preview: item.text_preview.clone(),
                        token_count: item.token_count,
                        vector_id: None,
                    },
                )
                .await?;
            }
            db::update_book_index_status(pool, book_id, "completed").await?;
            return Ok(pending.len() as i64);
        }
    };

    let mut vector_records = Vec::with_capacity(pending.len());
    for (item, vector) in pending.iter().zip(embeddings) {
        vector_records.push(VectorRecord {
            chunk_id: item.id.clone(),
            book_id: book_id.to_string(),
            chapter_id: item.chapter_id.clone(),
            chapter_title: item.chapter_title.clone(),
            chunk_index: item.chunk_index as i32,
            text: item.text.clone(),
            vector,
        });
    }

    db::update_book_index_status(pool, book_id, "indexing").await?;
    for item in &pending {
        db::insert_chunk(
            pool,
            &ChunkRecord {
                id: item.id.clone(),
                book_id: book_id.to_string(),
                chapter_id: item.chapter_id.clone(),
                chunk_index: item.chunk_index,
                anchor: item.anchor.clone(),
                text_preview: item.text_preview.clone(),
                token_count: item.token_count,
                vector_id: Some(item.id.clone()),
            },
        )
        .await?;
    }

    upsert_vectors(
        &paths.vectors_path(),
        vector_records,
        &VectorStoreMeta {
            dim: embed_cfg.dim,
            provider: embed_cfg.provider,
            model: embed_cfg.model,
        },
    )
    .await?;
    db::update_book_index_status(pool, book_id, "completed").await?;
    Ok(pending.len() as i64)
}

pub async fn get_index_progress(pool: &SqlitePool, book_id: &str) -> AppResult<(String, i64)> {
    let book = db::get_book(pool, book_id).await?;
    let count = db::count_chunks(pool, book_id).await?;
    Ok((book.index_status, count))
}
