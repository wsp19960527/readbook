use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{
    CreateLearningGoalInput, LearningGoal, LearningGoalWithProgress, PlanItem, PlanItemWithBook,
    UpdatePlanItemInput, now_iso,
};
use crate::services::ai_service::chat_completion;
use chrono::{Duration, Utc};
use serde::Deserialize;
use sqlx::SqlitePool;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
struct GeneratedPlanItem {
    title: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    book_title: Option<String>,
    #[serde(default)]
    target_minutes: Option<i64>,
    #[serde(default)]
    due_date: Option<String>,
}

pub async fn create_learning_goal(
    pool: &SqlitePool,
    input: CreateLearningGoalInput,
) -> AppResult<LearningGoalWithProgress> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(AppError::Other("学习目标不能为空".into()));
    }

    let now = now_iso();
    let cadence = normalize_cadence(input.cadence.as_deref().unwrap_or("daily"));
    let daily_minutes = input.daily_minutes.unwrap_or(30).clamp(5, 480);

    let goal = LearningGoal {
        id: Uuid::new_v4().to_string(),
        title: title.into(),
        description: input
            .description
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty()),
        target_date: input.target_date.filter(|d| !d.trim().is_empty()),
        cadence,
        daily_minutes,
        status: "active".into(),
        created_at: now.clone(),
        updated_at: now,
    };

    db::insert_learning_goal(pool, &goal).await?;

    let _ = crate::services::user_profile_service::add_goal_memory(pool, &goal.title).await;

    if input.generate_plan.unwrap_or(true) {
        let _ = generate_plan_items(pool, &goal).await;
    }

    build_goal_progress(pool, &goal).await
}

pub async fn regenerate_learning_plan(pool: &SqlitePool, goal_id: &str) -> AppResult<LearningGoalWithProgress> {
    let goal = db::get_learning_goal(pool, goal_id).await?;
    db::delete_plan_items_for_goal(pool, goal_id).await?;
    generate_plan_items(pool, &goal).await?;
    build_goal_progress(pool, &goal).await
}

pub async fn list_goals_with_progress(pool: &SqlitePool) -> AppResult<Vec<LearningGoalWithProgress>> {
    let goals = db::list_learning_goals(pool).await?;
    let mut result = Vec::with_capacity(goals.len());
    for goal in goals {
        result.push(build_goal_progress(pool, &goal).await?);
    }
    Ok(result)
}

pub async fn list_plan_items_with_books(
    pool: &SqlitePool,
    goal_id: &str,
) -> AppResult<Vec<PlanItemWithBook>> {
    let items = db::list_plan_items(pool, goal_id).await?;
    let mut result = Vec::with_capacity(items.len());
    for item in items {
        let (book_title, book_progress) = if let Some(book_id) = item.book_id.as_deref() {
            if let Ok(book) = db::get_book(pool, book_id).await {
                (Some(book.title), Some(book.progress))
            } else {
                (item.external_book_title.clone(), None)
            }
        } else {
            (item.external_book_title.clone(), None)
        };
        result.push(PlanItemWithBook {
            item,
            book_title,
            book_progress,
        });
    }
    Ok(result)
}

pub async fn update_plan_item(
    pool: &SqlitePool,
    input: UpdatePlanItemInput,
) -> AppResult<PlanItem> {
    if let Some(status) = input.status.as_deref() {
        let normalized = match status {
            "pending" | "in_progress" | "done" | "skipped" => status,
            _ => return Err(AppError::Other("无效的任务状态".into())),
        };
        db::update_plan_item_status(pool, &input.item_id, normalized, &now_iso()).await?;
    }
    get_plan_item_by_id(pool, &input.item_id).await
}

async fn get_plan_item_by_id(pool: &SqlitePool, item_id: &str) -> AppResult<PlanItem> {
    let item: Option<PlanItem> = sqlx::query_as(
        "SELECT * FROM plan_items WHERE id = ?",
    )
    .bind(item_id)
    .fetch_optional(pool)
    .await?;
    item.ok_or_else(|| AppError::Other(format!("plan item not found: {item_id}")))
}

pub async fn delete_goal(pool: &SqlitePool, goal_id: &str) -> AppResult<()> {
    db::delete_learning_goal(pool, goal_id).await
}

async fn generate_plan_items(pool: &SqlitePool, goal: &LearningGoal) -> AppResult<()> {
    let settings = db::load_settings(pool).await?;
    if settings.llm_api_key.trim().is_empty() {
        return generate_fallback_plan(pool, goal).await;
    }

    let books = db::list_books(pool, &crate::models::GetBooksFilter::default()).await?;
    let shelf_list = books
        .iter()
        .map(|book| format!("- {} (id={})", book.title, book.id))
        .collect::<Vec<_>>()
        .join("\n");

    let system = "你是学习规划助手。根据用户目标，输出 JSON 数组，不要 markdown 或解释。\n\
格式：[{\"title\":\"任务标题\",\"description\":\"说明\",\"book_title\":\"书名或null\",\"target_minutes\":30,\"due_date\":\"YYYY-MM-DD或null\"}]\n\
要求：6-12 个任务；优先匹配书架已有书籍；缺书用 book_title 标注待导入；任务按学习顺序排列；due_date 在目标日期前均匀分布。";
    let user = format!(
        "学习目标：{}\n说明：{}\n节奏：{}\n每日阅读：{} 分钟\n目标日期：{}\n\n书架已有：\n{shelf_list}",
        goal.title,
        goal.description.as_deref().unwrap_or("无"),
        goal.cadence,
        goal.daily_minutes,
        goal.target_date.as_deref().unwrap_or("未设定"),
    );

    let raw = chat_completion(&settings, system, &user).await?;
    let parsed = parse_plan_json(&raw)?;
    if parsed.is_empty() {
        return generate_fallback_plan(pool, goal).await;
    }

    let now = now_iso();
    for (index, generated) in parsed.into_iter().enumerate() {
        let book_id = generated
            .book_title
            .as_deref()
            .and_then(|title| match_book_id(title, &books));
        let external_book_title = if book_id.is_none() {
            generated.book_title.clone()
        } else {
            None
        };
        let item = PlanItem {
            id: Uuid::new_v4().to_string(),
            goal_id: goal.id.clone(),
            book_id,
            external_book_title,
            title: generated.title,
            description: generated.description,
            target_minutes: generated.target_minutes.unwrap_or(goal.daily_minutes).clamp(5, 240),
            due_date: generated.due_date,
            sort_order: index as i64,
            status: "pending".into(),
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        db::insert_plan_item(pool, &item).await?;
    }

    db::update_learning_goal_timestamp(pool, &goal.id, &now).await?;
    Ok(())
}

async fn generate_fallback_plan(pool: &SqlitePool, goal: &LearningGoal) -> AppResult<()> {
    let books = db::list_books(pool, &crate::models::GetBooksFilter::default()).await?;
    let now = now_iso();
    let templates: Vec<(String, Option<String>, Option<String>)> = if books.is_empty() {
        vec![
            ("确定书单并导入第一本".into(), None, Some("待选书籍".into())),
            ("每日阅读并做笔记".into(), None, None),
            ("每周回顾与复习卡片".into(), None, None),
        ]
    } else {
        books
            .iter()
            .take(5)
            .map(|book| {
                (
                    format!("阅读《{}》", book.title),
                    Some(book.id.clone()),
                    None,
                )
            })
            .collect()
    };

    for (index, (title, book_id, external)) in templates.into_iter().enumerate() {
        let item = PlanItem {
            id: Uuid::new_v4().to_string(),
            goal_id: goal.id.clone(),
            book_id,
            external_book_title: external,
            title,
            description: Some("系统生成的默认任务，可在 AI 可用时重新生成计划。".into()),
            target_minutes: goal.daily_minutes,
            due_date: None,
            sort_order: index as i64,
            status: "pending".into(),
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        db::insert_plan_item(pool, &item).await?;
    }
    Ok(())
}

async fn build_goal_progress(pool: &SqlitePool, goal: &LearningGoal) -> AppResult<LearningGoalWithProgress> {
    let (item_count, done_count) = db::count_plan_items(pool, &goal.id).await?;
    let since_day = period_start_day(&goal.cadence);
    let book_ids = db::list_plan_book_ids(pool, &goal.id).await?;
    let period_actual_seconds =
        db::sum_reading_seconds_for_books_since(pool, &book_ids, &since_day).await?;
    let period_target_seconds = period_target_seconds(goal);

    Ok(LearningGoalWithProgress {
        goal: goal.clone(),
        item_count,
        done_count,
        period_target_seconds,
        period_actual_seconds,
    })
}

pub fn period_start_day(cadence: &str) -> String {
    let today = Utc::now().date_naive();
    let start = match cadence {
        "weekly" => today - Duration::days(6),
        "monthly" => today - Duration::days(29),
        "yearly" => today - Duration::days(364),
        _ => today,
    };
    start.format("%Y-%m-%d").to_string()
}

pub fn period_target_seconds(goal: &LearningGoal) -> i64 {
    let daily = goal.daily_minutes * 60;
    match goal.cadence.as_str() {
        "weekly" => daily * 7,
        "monthly" => daily * 30,
        "yearly" => daily * 365,
        _ => daily,
    }
}

fn normalize_cadence(raw: &str) -> String {
    match raw {
        "weekly" | "monthly" | "yearly" => raw.into(),
        _ => "daily".into(),
    }
}

fn match_book_id(title: &str, books: &[crate::models::Book]) -> Option<String> {
    let needle = title.trim().to_lowercase();
    books
        .iter()
        .find(|book| {
            book.title.trim().to_lowercase() == needle
                || book.title.trim().to_lowercase().contains(&needle)
                || needle.contains(&book.title.trim().to_lowercase())
        })
        .map(|book| book.id.clone())
}

fn parse_plan_json(raw: &str) -> AppResult<Vec<GeneratedPlanItem>> {
    let trimmed = raw.trim();
    let json_text = if let Some(start) = trimmed.find('[') {
        if let Some(end) = trimmed.rfind(']') {
            &trimmed[start..=end]
        } else {
            trimmed
        }
    } else {
        trimmed
    };
    serde_json::from_str(json_text)
        .map_err(|err| AppError::ParseError(format!("学习计划 JSON 解析失败: {err}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::LearningGoal;

    #[test]
    fn period_target_scales_by_cadence() {
        let goal = LearningGoal {
            id: "g1".into(),
            title: "测试".into(),
            description: None,
            target_date: None,
            cadence: "weekly".into(),
            daily_minutes: 30,
            status: "active".into(),
            created_at: now_iso(),
            updated_at: now_iso(),
        };
        assert_eq!(period_target_seconds(&goal), 30 * 60 * 7);
    }

    #[test]
    fn parses_plan_json_array() {
        let raw = r#"```json
[{"title":"读第一章","book_title":"测试书","target_minutes":20}]
```"#;
        let items = parse_plan_json(raw).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "读第一章");
    }
}
