//! 阅读画像：聚合阅读行为，可选 LLM 生成用户记忆摘要（跨书 RAG 上下文）。

use crate::db;
use crate::error::AppResult;
use crate::models::{UserMemory, UserReadingProfile, now_iso};
use sqlx::SqlitePool;
use uuid::Uuid;

const MAX_MEMORIES: i64 = 40;
const PROMPT_MEMORY_LIMIT: usize = 12;

pub async fn sync_reading_memories(pool: &SqlitePool) -> AppResult<()> {
    let books = db::list_books(pool, &crate::models::GetBooksFilter::default()).await?;
    let now = now_iso();

    for book in books.iter().filter(|book| book.progress >= 0.95) {
        if db::memory_exists_for_book_type(pool, &book.id, "book_completed").await? {
            continue;
        }
        let memory = UserMemory {
            id: Uuid::new_v4().to_string(),
            memory_type: "book_completed".into(),
            book_id: Some(book.id.clone()),
            content: format!("已读完《{}》", book.title),
            created_at: now.clone(),
        };
        db::insert_user_memory(pool, &memory).await?;
    }

    Ok(())
}

pub async fn add_goal_memory(pool: &SqlitePool, title: &str) -> AppResult<()> {
    let memory = UserMemory {
        id: Uuid::new_v4().to_string(),
        memory_type: "goal_note".into(),
        book_id: None,
        content: format!("正在执行学习目标：{title}"),
        created_at: now_iso(),
    };
    db::insert_user_memory(pool, &memory).await
}

pub async fn get_reading_profile(pool: &SqlitePool) -> AppResult<UserReadingProfile> {
    sync_reading_memories(pool).await?;

    let books = db::list_books(pool, &crate::models::GetBooksFilter::default()).await?;
    let goals = db::list_learning_goals(pool).await?;
    let memories = db::list_user_memories(pool, MAX_MEMORIES).await?;
    let total_seconds = db::total_reading_seconds(pool).await?;

    let recent_books: Vec<String> = books
        .iter()
        .filter(|book| book.progress > 0.0 && book.progress < 0.95)
        .take(5)
        .map(|book| format!("《{}》 {:.0}%", book.title, book.progress * 100.0))
        .collect();

    let completed_books: Vec<String> = books
        .iter()
        .filter(|book| book.progress >= 0.95)
        .take(8)
        .map(|book| book.title.clone())
        .collect();

    let active_goals: Vec<String> = goals
        .iter()
        .take(5)
        .map(|goal| goal.title.clone())
        .collect();

    let memory_snippets: Vec<String> = memories
        .iter()
        .take(PROMPT_MEMORY_LIMIT)
        .map(|memory| memory.content.clone())
        .collect();

    let prompt_context = build_prompt_context(
        &recent_books,
        &completed_books,
        &active_goals,
        &memory_snippets,
        total_seconds,
    );

    Ok(UserReadingProfile {
        recent_books,
        completed_books,
        active_goals,
        memory_snippets,
        total_reading_hours: total_seconds as f64 / 3600.0,
        prompt_context,
    })
}

pub async fn load_prompt_context(pool: &SqlitePool) -> AppResult<String> {
    let profile = get_reading_profile(pool).await?;
    if profile.prompt_context.trim().is_empty() {
        Ok(String::new())
    } else {
        Ok(profile.prompt_context)
    }
}

fn build_prompt_context(
    recent_books: &[String],
    completed_books: &[String],
    active_goals: &[String],
    memory_snippets: &[String],
    total_seconds: i64,
) -> String {
    let mut lines = vec!["【读者画像】".into()];

    if total_seconds > 0 {
        lines.push(format!(
            "- 累计阅读约 {:.1} 小时",
            total_seconds as f64 / 3600.0
        ));
    }
    if !active_goals.is_empty() {
        lines.push(format!("- 当前学习目标：{}", active_goals.join("、")));
    }
    if !recent_books.is_empty() {
        lines.push(format!("- 正在阅读：{}", recent_books.join("、")));
    }
    if !completed_books.is_empty() {
        lines.push(format!("- 已读书目：{}", completed_books.join("、")));
    }
    if !memory_snippets.is_empty() {
        lines.push("- 近期记忆：".into());
        for snippet in memory_snippets.iter().take(PROMPT_MEMORY_LIMIT) {
            lines.push(format!("  · {snippet}"));
        }
    }

    if lines.len() == 1 {
        String::new()
    } else {
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_prompt_context_with_goals() {
        let text = build_prompt_context(
            &["《测试》 40%".into()],
            &["已完成书".into()],
            &["学哲学".into()],
            &["记忆1".into()],
            3600,
        );
        assert!(text.contains("读者画像"));
        assert!(text.contains("学哲学"));
    }
}
