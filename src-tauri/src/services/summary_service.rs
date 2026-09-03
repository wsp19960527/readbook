//! 章节摘要：调用 LLM 对指定章节生成并持久化摘要。

use crate::db;
use crate::error::AppResult;
use crate::models::{GenerateSummaryInput, Summary, now_iso};
use crate::services::ai_service::chat_completion;
use sqlx::SqlitePool;
use std::fs;
use uuid::Uuid;

const MAX_CHAPTER_INPUT: usize = 6000;

pub async fn generate_summary(
    pool: &SqlitePool,
    input: GenerateSummaryInput,
) -> AppResult<Summary> {
    if input.summary_type == "reading" {
        return super::reading_summary_service::generate_reading_summary(pool, &input.book_id).await;
    }
    let settings = db::load_settings(pool).await?;
    if settings.llm_api_key.trim().is_empty() {
        return Err(crate::error::AppError::Other(
            "请先在「设置」中填写 API Key 并点击「保存设置」".into(),
        ));
    }
    let book = db::get_book(pool, &input.book_id).await?;
    let now = now_iso();

    let (summary_type, chapter_id, content) = if input.summary_type == "chapter" {
            let chapter_id = input.chapter_id.ok_or_else(|| {
                crate::error::AppError::Other("章节摘要需要 chapter_id".into())
            })?;
            let chapter = db::get_chapter(pool, &chapter_id).await?;
            let text = fs::read_to_string(&chapter.text_cache_path).unwrap_or_default();
            let clipped = clip_chars(&text, MAX_CHAPTER_INPUT);
            let system = "你是专业的阅读摘要助手。请用中文输出 200-300 字的章节摘要，保留关键概念与论点，使用 Markdown 小标题与列表。";
            let user = format!(
                "书名：{}\n章节：{}\n\n请摘要以下内容：\n\n{clipped}",
                book.title, chapter.title
            );
            let content = chat_completion(&settings, system, &user).await?;
            ("chapter".to_string(), Some(chapter_id), content)
        } else {
            let chapters = db::list_chapters(pool, &input.book_id).await?;
            let mut chapter_summaries = Vec::new();
            for chapter in &chapters {
                let text = fs::read_to_string(&chapter.text_cache_path).unwrap_or_default();
                let clipped = clip_chars(&text, 2000);
                let system = "请用 80-120 字中文概括以下章节要点。";
                let user = format!("章节：{}\n\n{clipped}", chapter.title);
                let part = chat_completion(&settings, system, &user).await?;
                chapter_summaries.push(format!("## {}\n{part}", chapter.title));
            }
            let map_text = chapter_summaries.join("\n\n");
            let system = "你是专业的阅读摘要助手。请基于各章摘要，输出 500-800 字全书摘要，包含核心观点、章节脉络与关键术语。使用 Markdown 格式。";
            let user = format!("书名：{}\n作者：{}\n\n各章摘要：\n\n{map_text}", book.title, book.author.unwrap_or_default());
            let content = chat_completion(&settings, system, &user).await?;
            ("full".to_string(), None, content)
        };

    let summary = Summary {
        id: Uuid::new_v4().to_string(),
        book_id: input.book_id,
        chapter_id,
        summary_type,
        content: content.clone(),
        token_count: content.chars().count() as i64,
        model: settings.llm_model,
        created_at: now,
    };

    db::upsert_summary(pool, &summary).await?;
    Ok(summary)
}

pub async fn list_summaries(pool: &SqlitePool, book_id: &str) -> AppResult<Vec<Summary>> {
    db::list_summaries(pool, book_id).await
}

fn clip_chars(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(max).collect::<String>())
    }
}
