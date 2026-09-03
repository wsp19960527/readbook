//! 跨书 RAG：向量检索 + 关键词混合排序，结合 LLM 生成带引用的回答。

use crate::db;
use crate::error::AppResult;
use crate::models::{
    AiMessage, AskLibraryQuestionInput, AskQuestionInput, Citation, LibraryAiMessage,
    RAGResponse, SearchOptions, now_iso,
};
use crate::rag::{embed_texts, merge_hybrid_results, search_vectors_scoped};
use crate::services::ai_service::chat_completion;
use crate::services::reader_service::search_in_book;
use crate::storage::DataPaths;
use sqlx::SqlitePool;
use std::collections::HashMap;
use uuid::Uuid;

const SINGLE_BOOK_CONTEXT_LIMIT: usize = 5;
const LIBRARY_CONTEXT_LIMIT: usize = 8;
const PER_BOOK_RETRIEVE_LIMIT: usize = 12;
const MAX_LIBRARY_BOOKS: usize = 24;

pub async fn ask_question(
    pool: &SqlitePool,
    paths: &DataPaths,
    input: AskQuestionInput,
) -> AppResult<RAGResponse> {
    let settings = db::load_settings(pool).await?;
    let book = db::get_book(pool, &input.book_id).await?;
    let query = input.query.trim();
    if query.is_empty() {
        return Ok(empty_query_response());
    }

    let merged = hybrid_retrieve(
        pool,
        paths,
        &settings,
        std::slice::from_ref(&input.book_id),
        query,
        SINGLE_BOOK_CONTEXT_LIMIT,
    )
    .await?;

    if merged.is_empty() {
        return Ok(RAGResponse {
            answer: "书中未找到相关内容。".into(),
            citations: vec![],
            degraded: true,
        });
    }

    let citations = build_citations(pool, &merged, false).await?;
    let context_label = format!("【书名】{}", book.title);
    let profile = crate::services::user_profile_service::load_prompt_context(pool).await.unwrap_or_default();
    let response = compose_answer(&settings, &context_label, query, &citations, &profile).await?;

    save_book_messages(pool, &input.book_id, query, &response.answer, &response.citations).await?;
    Ok(response)
}

pub async fn ask_library_question(
    pool: &SqlitePool,
    paths: &DataPaths,
    input: AskLibraryQuestionInput,
) -> AppResult<RAGResponse> {
    let settings = db::load_settings(pool).await?;
    let query = input.query.trim();
    if query.is_empty() {
        return Ok(empty_query_response());
    }

    let book_ids = resolve_library_book_ids(pool, input.book_ids).await?;
    if book_ids.is_empty() {
        return Ok(RAGResponse {
            answer: "书库中暂无已索引书籍。请先在阅读器中为一本书重建索引。".into(),
            citations: vec![],
            degraded: true,
        });
    }

    let merged = hybrid_retrieve(
        pool,
        paths,
        &settings,
        &book_ids,
        query,
        LIBRARY_CONTEXT_LIMIT,
    )
    .await?;

    if merged.is_empty() {
        return Ok(RAGResponse {
            answer: "已索引书库中未找到相关内容。".into(),
            citations: vec![],
            degraded: true,
        });
    }

    let citations = build_citations(pool, &merged, true).await?;
    let book_titles: Vec<String> = citations
        .iter()
        .filter_map(|c| c.book_title.clone())
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    let context_label = format!(
        "【检索范围】{} 本书（{}）",
        book_ids.len(),
        book_titles.join("、")
    );
    let profile = crate::services::user_profile_service::load_prompt_context(pool).await.unwrap_or_default();
    let response = compose_library_answer(&settings, &context_label, query, &citations, &profile).await?;

    save_library_messages(pool, query, &response.answer, &response.citations).await?;
    Ok(response)
}

async fn resolve_library_book_ids(
    pool: &SqlitePool,
    requested: Option<Vec<String>>,
) -> AppResult<Vec<String>> {
    if let Some(ids) = requested {
        let filtered = ids
            .into_iter()
            .filter(|id| !id.trim().is_empty())
            .take(MAX_LIBRARY_BOOKS)
            .collect::<Vec<_>>();
        return Ok(filtered);
    }

    let indexed = db::list_book_ids_with_chunks(pool).await?;
    Ok(indexed.into_iter().take(MAX_LIBRARY_BOOKS).collect())
}

async fn hybrid_retrieve(
    pool: &SqlitePool,
    paths: &DataPaths,
    settings: &crate::models::AppSettings,
    book_ids: &[String],
    query: &str,
    limit: usize,
) -> AppResult<Vec<crate::rag::HybridHit>> {
    let mut keyword_hits = Vec::new();
    for book_id in book_ids {
        let hits = search_in_book(
            pool,
            paths,
            book_id,
            query,
            Some(SearchOptions {
                case_insensitive: true,
                whole_word: false,
                limit: PER_BOOK_RETRIEVE_LIMIT,
            }),
        )
        .await?;
        for hit in hits {
            keyword_hits.push((
                format!("kw-{}-{}", hit.chapter_id, hit.match_offset),
                book_id.clone(),
                hit.chapter_id,
                hit.chapter_title,
                hit.snippet,
                None,
            ));
        }
    }

    let mut has_chunks = false;
    for book_id in book_ids {
        if db::count_chunks(pool, book_id).await.unwrap_or(0) > 0 {
            has_chunks = true;
            break;
        }
    }

    let vector_hits = if has_chunks {
        match embed_texts(settings, &[query.to_string()]).await {
            Ok(vectors) if !vectors.is_empty() => search_vectors_scoped(
                &paths.vectors_path(),
                Some(book_ids),
                &vectors[0],
                PER_BOOK_RETRIEVE_LIMIT * book_ids.len().max(1),
            )
            .await
            .unwrap_or_default(),
            _ => vec![],
        }
    } else {
        vec![]
    };

    Ok(merge_hybrid_results(vector_hits, keyword_hits, limit))
}

async fn build_citations(
    pool: &SqlitePool,
    hits: &[crate::rag::HybridHit],
    include_book_title: bool,
) -> AppResult<Vec<Citation>> {
    let mut title_cache: HashMap<String, String> = HashMap::new();
    let mut citations = Vec::with_capacity(hits.len());

    for (idx, hit) in hits.iter().enumerate() {
        let book_title = if include_book_title {
            Some(
                if let Some(title) = title_cache.get(&hit.book_id) {
                    title.clone()
                } else {
                    let title = db::get_book(pool, &hit.book_id)
                        .await
                        .map(|book| book.title)
                        .unwrap_or_else(|_| "未知书籍".into());
                    title_cache.insert(hit.book_id.clone(), title.clone());
                    title
                },
            )
        } else {
            None
        };

        citations.push(Citation {
            index: idx + 1,
            book_id: hit.book_id.clone(),
            book_title,
            chapter_id: hit.chapter_id.clone(),
            chapter_title: hit.chapter_title.clone(),
            text_preview: hit.text_preview.clone(),
            anchor: hit.anchor.clone(),
        });
    }

    Ok(citations)
}

async fn compose_answer(
    settings: &crate::models::AppSettings,
    context_label: &str,
    query: &str,
    citations: &[Citation],
    profile_context: &str,
) -> AppResult<RAGResponse> {
    if settings.llm_api_key.trim().is_empty() {
        return Ok(offline_response(citations));
    }

    let context = format_context(citations, false);
    let system = "你是一个阅读助手。请基于提供的书籍原文片段回答用户问题。如果原文中没有相关信息，请明确说明「未找到相关内容」，不要编造。请用中文回答，并在关键论点后标注引用编号 [1][2]。若提供了读者画像，请结合其学习背景个性化回答，但不要编造读者未读过的内容。";
    let profile_block = if profile_context.trim().is_empty() {
        String::new()
    } else {
        format!("{profile_context}\n\n")
    };
    let user = format!("{profile_block}{context_label}\n\n{context}\n\n用户问题：{query}");

    match chat_completion(settings, system, &user).await {
        Ok(answer) => Ok(RAGResponse {
            answer,
            citations: citations.to_vec(),
            degraded: false,
        }),
        Err(err) => Ok(degraded_llm_response(citations, &err.to_string())),
    }
}

async fn compose_library_answer(
    settings: &crate::models::AppSettings,
    context_label: &str,
    query: &str,
    citations: &[Citation],
    profile_context: &str,
) -> AppResult<RAGResponse> {
    if settings.llm_api_key.trim().is_empty() {
        return Ok(offline_response(citations));
    }

    let context = format_context(citations, true);
    let system = "你是一个跨书阅读助手。请基于来自多本书的原文片段回答用户问题。引用时请标注 [编号]，并区分不同书籍来源。若片段不足以回答，请明确说明。若提供了读者画像，请结合其学习背景个性化回答。";
    let profile_block = if profile_context.trim().is_empty() {
        String::new()
    } else {
        format!("{profile_context}\n\n")
    };
    let user = format!("{profile_block}{context_label}\n\n{context}\n\n用户问题：{query}");

    match chat_completion(settings, system, &user).await {
        Ok(answer) => Ok(RAGResponse {
            answer,
            citations: citations.to_vec(),
            degraded: false,
        }),
        Err(err) => Ok(degraded_llm_response(citations, &err.to_string())),
    }
}

fn format_context(citations: &[Citation], multi_book: bool) -> String {
    citations
        .iter()
        .map(|c| {
            if multi_book {
                format!(
                    "--- 原文片段 {} · {} / {} ---\n{}\n[章节: {}]",
                    c.index,
                    c.book_title.as_deref().unwrap_or("未知书籍"),
                    c.chapter_title,
                    c.text_preview,
                    c.chapter_title
                )
            } else {
                format!(
                    "--- 原文片段 {} ---\n{}\n[章节: {}]",
                    c.index, c.text_preview, c.chapter_title
                )
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn empty_query_response() -> RAGResponse {
    RAGResponse {
        answer: "请输入问题。".into(),
        citations: vec![],
        degraded: true,
    }
}

fn offline_response(citations: &[Citation]) -> RAGResponse {
    let answer = citations
        .iter()
        .map(|c| {
            let book = c
                .book_title
                .as_deref()
                .map(|title| format!("{title} · "))
                .unwrap_or_default();
            format!(
                "[{}] {book}{} — {}",
                c.index, c.chapter_title, c.text_preview
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    RAGResponse {
        answer: format!("（离线模式：未配置 API Key，以下为检索片段）\n\n{answer}"),
        citations: citations.to_vec(),
        degraded: true,
    }
}

fn degraded_llm_response(citations: &[Citation], err: &str) -> RAGResponse {
    let fallback = citations
        .iter()
        .map(|c| format!("[{}] {}", c.index, c.text_preview))
        .collect::<Vec<_>>()
        .join("\n");
    RAGResponse {
        answer: format!("（LLM 不可用：{err}）\n\n{fallback}"),
        citations: citations.to_vec(),
        degraded: true,
    }
}

async fn save_book_messages(
    pool: &SqlitePool,
    book_id: &str,
    query: &str,
    answer: &str,
    citations: &[Citation],
) -> AppResult<()> {
    let now = now_iso();
    db::insert_ai_message(
        pool,
        &AiMessage {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.to_string(),
            role: "user".into(),
            content: query.to_string(),
            citations_json: None,
            created_at: now.clone(),
        },
    )
    .await?;
    db::insert_ai_message(
        pool,
        &AiMessage {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.to_string(),
            role: "assistant".into(),
            content: answer.to_string(),
            citations_json: Some(serde_json::to_string(citations).unwrap_or_default()),
            created_at: now,
        },
    )
    .await?;
    Ok(())
}

async fn save_library_messages(
    pool: &SqlitePool,
    query: &str,
    answer: &str,
    citations: &[Citation],
) -> AppResult<()> {
    let now = now_iso();
    db::insert_library_ai_message(
        pool,
        &LibraryAiMessage {
            id: Uuid::new_v4().to_string(),
            role: "user".into(),
            content: query.to_string(),
            citations_json: None,
            created_at: now.clone(),
        },
    )
    .await?;
    db::insert_library_ai_message(
        pool,
        &LibraryAiMessage {
            id: Uuid::new_v4().to_string(),
            role: "assistant".into(),
            content: answer.to_string(),
            citations_json: Some(serde_json::to_string(citations).unwrap_or_default()),
            created_at: now,
        },
    )
    .await?;
    Ok(())
}

pub async fn list_chat_history(pool: &SqlitePool, book_id: &str) -> AppResult<Vec<AiMessage>> {
    db::list_ai_messages(pool, book_id).await
}

pub async fn list_library_chat_history(pool: &SqlitePool) -> AppResult<Vec<LibraryAiMessage>> {
    db::list_library_ai_messages(pool).await
}

pub async fn count_searchable_books(pool: &SqlitePool) -> AppResult<i64> {
    let ids = db::list_book_ids_with_chunks(pool).await?;
    Ok(ids.len() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_context_includes_book_title_for_library() {
        let citations = vec![Citation {
            index: 1,
            book_id: "b1".into(),
            book_title: Some("测试书".into()),
            chapter_id: "c1".into(),
            chapter_title: "第一章".into(),
            text_preview: "关键段落".into(),
            anchor: None,
        }];
        let context = format_context(&citations, true);
        assert!(context.contains("测试书"));
        assert!(context.contains("关键段落"));
    }
}
