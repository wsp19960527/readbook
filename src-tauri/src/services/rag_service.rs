use crate::db;
use crate::error::AppResult;
use crate::models::{
    AiMessage, AskQuestionInput, Citation, RAGResponse, SearchOptions, now_iso,
};
use crate::rag::{embed_texts, merge_hybrid_results, search_vectors};
use crate::services::ai_service::chat_completion;
use crate::services::reader_service::search_in_book;
use crate::storage::DataPaths;
use sqlx::SqlitePool;
use uuid::Uuid;

const CONTEXT_LIMIT: usize = 5;

pub async fn ask_question(
    pool: &SqlitePool,
    paths: &DataPaths,
    input: AskQuestionInput,
) -> AppResult<RAGResponse> {
    let settings = db::load_settings(pool).await?;
    let book = db::get_book(pool, &input.book_id).await?;
    let query = input.query.trim();
    if query.is_empty() {
        return Ok(RAGResponse {
            answer: "请输入问题。".into(),
            citations: vec![],
            degraded: true,
        });
    }

    let keyword_hits = search_in_book(
        pool,
        paths,
        &input.book_id,
        query,
        Some(SearchOptions {
            case_insensitive: true,
            whole_word: false,
            limit: 20,
        }),
    )
    .await?;

    let keyword_tuple: Vec<(String, String, String, String, Option<String>)> = keyword_hits
        .into_iter()
        .map(|h| {
            (
                format!("kw-{}-{}", h.chapter_id, h.match_offset),
                h.chapter_id,
                h.chapter_title,
                h.snippet,
                None,
            )
        })
        .collect();

    let chunk_count = db::count_chunks(pool, &input.book_id).await.unwrap_or(0);

    let vector_tuple = if chunk_count == 0 {
        vec![]
    } else {
        match embed_texts(&settings, &[query.to_string()]).await {
            Ok(vectors) if !vectors.is_empty() => {
                search_vectors(
                    &paths.vectors_path(),
                    &input.book_id,
                    &vectors[0],
                    20,
                )
                .await
                .unwrap_or_default()
            }
            _ => vec![],
        }
    };

    let merged = merge_hybrid_results(vector_tuple, keyword_tuple, CONTEXT_LIMIT);

    if merged.is_empty() {
        return Ok(RAGResponse {
            answer: "书中未找到相关内容。".into(),
            citations: vec![],
            degraded: true,
        });
    }

    let citations: Vec<Citation> = merged
        .iter()
        .enumerate()
        .map(|(idx, hit)| Citation {
            index: idx + 1,
            book_id: input.book_id.clone(),
            chapter_id: hit.chapter_id.clone(),
            chapter_title: hit.chapter_title.clone(),
            text_preview: hit.text_preview.clone(),
            anchor: hit.anchor.clone(),
        })
        .collect();

    if settings.llm_api_key.trim().is_empty() {
        let answer = citations
            .iter()
            .enumerate()
            .map(|(i, c)| format!("[{}] {} — {}", i + 1, c.chapter_title, c.text_preview))
            .collect::<Vec<_>>()
            .join("\n\n");
        save_messages(pool, &input.book_id, query, &answer, &citations).await?;
        return Ok(RAGResponse {
            answer: format!("（离线模式：未配置 API Key，以下为检索片段）\n\n{answer}"),
            citations,
            degraded: true,
        });
    }

    let context = citations
        .iter()
        .map(|c| {
            format!(
                "--- 原文片段 {} ---\n{}\n[章节: {}]",
                c.index, c.text_preview, c.chapter_title
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    let system = "你是一个阅读助手。请基于提供的书籍原文片段回答用户问题。如果原文中没有相关信息，请明确说明「书中未找到相关内容」，不要编造。请用中文回答，并在关键论点后标注引用编号 [1][2]。";
    let user = format!(
        "【书名】{}\n\n{}\n\n用户问题：{query}",
        book.title, context
    );

    match chat_completion(&settings, system, &user).await {
        Ok(answer) => {
            save_messages(pool, &input.book_id, query, &answer, &citations).await?;
            Ok(RAGResponse {
                answer,
                citations,
                degraded: false,
            })
        }
        Err(err) => {
            let fallback = citations
                .iter()
                .map(|c| format!("[{}] {}", c.index, c.text_preview))
                .collect::<Vec<_>>()
                .join("\n");
            save_messages(pool, &input.book_id, query, &fallback, &citations).await?;
            Ok(RAGResponse {
                answer: format!("（LLM 不可用：{err}）\n\n{fallback}"),
                citations,
                degraded: true,
            })
        }
    }
}

async fn save_messages(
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

pub async fn list_chat_history(pool: &SqlitePool, book_id: &str) -> AppResult<Vec<AiMessage>> {
    db::list_ai_messages(pool, book_id).await
}
