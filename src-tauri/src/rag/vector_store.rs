//! LanceDB 向量存储：写入/删除/相似度搜索，按书籍 scope 过滤。

use crate::error::{AppError, AppResult};
use arrow_array::types::Float32Type;
use arrow_array::{
    FixedSizeListArray, Int32Array, RecordBatch, RecordBatchIterator, RecordBatchReader,
    StringArray,
};
use arrow_schema::{DataType, Field, Schema};
use futures::StreamExt;
use lancedb::query::{ExecutableQuery, QueryBase, Select};
use lancedb::{connect, Connection, Table};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;

const TABLE_NAME: &str = "book_chunks";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorStoreMeta {
    pub dim: usize,
    pub provider: String,
    pub model: String,
}

#[derive(Debug, Clone)]
pub struct VectorRecord {
    pub chunk_id: String,
    pub book_id: String,
    pub chapter_id: String,
    pub chapter_title: String,
    pub chunk_index: i32,
    pub text: String,
    pub vector: Vec<f32>,
}

fn schema(dim: usize) -> Arc<Schema> {
    Arc::new(Schema::new(vec![
        Field::new("chunk_id", DataType::Utf8, false),
        Field::new("book_id", DataType::Utf8, false),
        Field::new("chapter_id", DataType::Utf8, false),
        Field::new("chapter_title", DataType::Utf8, false),
        Field::new("chunk_index", DataType::Int32, false),
        Field::new("text", DataType::Utf8, false),
        Field::new(
            "vector",
            DataType::FixedSizeList(
                Arc::new(Field::new("item", DataType::Float32, true)),
                dim as i32,
            ),
            true,
        ),
    ]))
}

fn meta_path(path: &Path) -> std::path::PathBuf {
    path.with_file_name("vectors_meta.json")
}

fn load_meta(path: &Path) -> Option<VectorStoreMeta> {
    let raw = std::fs::read_to_string(meta_path(path)).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_meta(path: &Path, meta: &VectorStoreMeta) -> AppResult<()> {
    let content = serde_json::to_string_pretty(meta).map_err(|e| AppError::Other(e.to_string()))?;
    std::fs::write(meta_path(path), content)?;
    Ok(())
}

fn reset_vector_store(path: &Path) -> AppResult<()> {
    if path.exists() {
        std::fs::remove_dir_all(path)?;
    }
    let meta = meta_path(path);
    if meta.exists() {
        std::fs::remove_file(meta)?;
    }
    Ok(())
}

fn ensure_vector_store_compatible(path: &Path, meta: &VectorStoreMeta) -> AppResult<()> {
    let Some(stored) = load_meta(path) else {
        return Ok(());
    };
    if stored.dim == meta.dim && stored.provider == meta.provider && stored.model == meta.model {
        return Ok(());
    }
    reset_vector_store(path)
}

async fn open_db(path: &Path) -> AppResult<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    connect(path.to_string_lossy().as_ref())
        .execute()
        .await
        .map_err(|e| AppError::Other(format!("LanceDB 连接失败: {e}")))
}

async fn open_table(db: &Connection) -> AppResult<Option<Table>> {
    let names = db
        .table_names()
        .execute()
        .await
        .map_err(|e| AppError::Other(e.to_string()))?;
    if names.iter().any(|n| n == TABLE_NAME) {
        let table = db
            .open_table(TABLE_NAME)
            .execute()
            .await
            .map_err(|e| AppError::Other(e.to_string()))?;
        Ok(Some(table))
    } else {
        Ok(None)
    }
}

fn records_to_batch(records: &[VectorRecord], dim: usize) -> AppResult<RecordBatch> {
    let schema = schema(dim);
    let chunk_ids: Vec<&str> = records.iter().map(|r| r.chunk_id.as_str()).collect();
    let book_ids: Vec<&str> = records.iter().map(|r| r.book_id.as_str()).collect();
    let chapter_ids: Vec<&str> = records.iter().map(|r| r.chapter_id.as_str()).collect();
    let chapter_titles: Vec<&str> = records.iter().map(|r| r.chapter_title.as_str()).collect();
    let chunk_indexes: Vec<i32> = records.iter().map(|r| r.chunk_index).collect();
    let texts: Vec<&str> = records.iter().map(|r| r.text.as_str()).collect();
    let vectors = FixedSizeListArray::from_iter_primitive::<Float32Type, _, _>(
        records
            .iter()
            .map(|r| Some(r.vector.iter().map(|v| Some(*v)).collect::<Vec<_>>())),
        dim as i32,
    );

    RecordBatch::try_new(
        schema,
        vec![
            Arc::new(StringArray::from(chunk_ids)),
            Arc::new(StringArray::from(book_ids)),
            Arc::new(StringArray::from(chapter_ids)),
            Arc::new(StringArray::from(chapter_titles)),
            Arc::new(Int32Array::from(chunk_indexes)),
            Arc::new(StringArray::from(texts)),
            Arc::new(vectors),
        ],
    )
    .map_err(|e| AppError::Other(e.to_string()))
}

pub async fn upsert_vectors(
    path: &Path,
    records: Vec<VectorRecord>,
    store_meta: &VectorStoreMeta,
) -> AppResult<()> {
    if records.is_empty() {
        return Ok(());
    }

    let dim = store_meta.dim;
    for record in &records {
        if record.vector.len() != dim {
            return Err(AppError::Other(format!(
                "向量维度不匹配: expected {dim}, got {}",
                record.vector.len()
            )));
        }
    }

    ensure_vector_store_compatible(path, store_meta)?;

    let db = open_db(path).await?;
    let book_id = records[0].book_id.clone();
    delete_book_vectors(path, &book_id).await?;

    let batch = records_to_batch(&records, dim)?;
    let schema_ref = batch.schema();
    let batches = RecordBatchIterator::new(vec![Ok(batch)].into_iter(), schema_ref.clone());
    let reader: Box<dyn RecordBatchReader + Send> = Box::new(batches);

    if let Some(table) = open_table(&db).await? {
        table
            .add(reader)
            .execute()
            .await
            .map_err(|e| AppError::Other(format!("LanceDB 写入失败: {e}")))?;
    } else {
        let batch2 = records_to_batch(&records, dim)?;
        let batches2 = RecordBatchIterator::new(vec![Ok(batch2)].into_iter(), schema_ref);
        let reader2: Box<dyn RecordBatchReader + Send> = Box::new(batches2);
        db.create_table(TABLE_NAME, reader2)
            .execute()
            .await
            .map_err(|e| AppError::Other(format!("LanceDB 建表失败: {e}")))?;
    }

    save_meta(path, store_meta)?;
    Ok(())
}

pub async fn delete_book_vectors(path: &Path, book_id: &str) -> AppResult<()> {
    let db = open_db(path).await?;
    let Some(table) = open_table(&db).await? else {
        return Ok(());
    };
    let escaped = book_id.replace('\'', "''");
    let predicate = format!("book_id = '{escaped}'");
    table
        .delete(&predicate)
        .await
        .map_err(|e| AppError::Other(format!("LanceDB 删除失败: {e}")))?;
    Ok(())
}

pub async fn search_vectors(
    path: &Path,
    book_id: &str,
    query: &[f32],
    limit: usize,
) -> AppResult<Vec<(String, String, String, String, String, Option<String>)>> {
    search_vectors_scoped(path, Some(&[book_id.to_string()]), query, limit).await
}

pub async fn search_vectors_scoped(
    path: &Path,
    book_ids: Option<&[String]>,
    query: &[f32],
    limit: usize,
) -> AppResult<Vec<(String, String, String, String, String, Option<String>)>> {
    if query.is_empty() {
        return Ok(vec![]);
    }

    let db = open_db(path).await?;
    let Some(table) = open_table(&db).await? else {
        return Ok(vec![]);
    };

    let mut query_builder = table
        .query()
        .nearest_to(query)
        .map_err(|e| AppError::Other(e.to_string()))?
        .limit(limit);

    if let Some(ids) = book_ids {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        if ids.len() == 1 {
            let escaped = ids[0].replace('\'', "''");
            query_builder = query_builder.only_if(format!("book_id = '{escaped}'"));
        } else {
            let list = ids
                .iter()
                .map(|id| format!("'{}'", id.replace('\'', "''")))
                .collect::<Vec<_>>()
                .join(", ");
            query_builder = query_builder.only_if(format!("book_id IN ({list})"));
        }
    }

    let mut stream = query_builder
        .select(Select::Columns(vec![
            "chunk_id".into(),
            "book_id".into(),
            "chapter_id".into(),
            "chapter_title".into(),
            "text".into(),
        ]))
        .execute()
        .await
        .map_err(|e| AppError::Other(format!("向量检索失败: {e}")))?;

    let mut results = Vec::new();
    while let Some(batch) = stream.next().await {
        let batch = batch.map_err(|e| AppError::Other(e.to_string()))?;
        let chunk_ids = batch
            .column_by_name("chunk_id")
            .and_then(|c| c.as_any().downcast_ref::<StringArray>());
        let book_ids_col = batch
            .column_by_name("book_id")
            .and_then(|c| c.as_any().downcast_ref::<StringArray>());
        let chapter_ids = batch
            .column_by_name("chapter_id")
            .and_then(|c| c.as_any().downcast_ref::<StringArray>());
        let chapter_titles = batch
            .column_by_name("chapter_title")
            .and_then(|c| c.as_any().downcast_ref::<StringArray>());
        let texts = batch
            .column_by_name("text")
            .and_then(|c| c.as_any().downcast_ref::<StringArray>());

        if let (
            Some(chunk_ids),
            Some(book_ids_col),
            Some(chapter_ids),
            Some(chapter_titles),
            Some(texts),
        ) = (chunk_ids, book_ids_col, chapter_ids, chapter_titles, texts)
        {
            for i in 0..batch.num_rows() {
                let preview: String = texts.value(i).chars().take(200).collect();
                results.push((
                    chunk_ids.value(i).to_string(),
                    book_ids_col.value(i).to_string(),
                    chapter_ids.value(i).to_string(),
                    chapter_titles.value(i).to_string(),
                    preview,
                    None,
                ));
            }
        }
    }

    Ok(results)
}
