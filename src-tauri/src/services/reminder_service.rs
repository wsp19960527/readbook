//! 学习提醒：检查今日阅读时长与计划项截止，返回需弹窗的提醒内容。

use crate::db;
use crate::error::AppResult;
use crate::models::{ReminderCheckResult, ReminderSettings};
use crate::services::learning_plan_service::{period_start_day, period_target_seconds};
use chrono::{Local, NaiveTime};
use sqlx::SqlitePool;

pub async fn get_reminder_settings(pool: &SqlitePool) -> AppResult<ReminderSettings> {
    db::load_reminder_settings(pool).await
}

pub async fn update_reminder_settings(
    pool: &SqlitePool,
    settings: ReminderSettings,
) -> AppResult<ReminderSettings> {
    if !is_valid_time(&settings.time) {
        return Err(crate::error::AppError::Other(
            "提醒时间格式应为 HH:MM".into(),
        ));
    }
    db::save_reminder_settings(pool, &settings).await?;
    Ok(settings)
}

pub async fn check_due_reminders(pool: &SqlitePool) -> AppResult<ReminderCheckResult> {
    let settings = db::load_reminder_settings(pool).await?;
    if !settings.enabled {
        return Ok(no_notify());
    }

    let now = Local::now();
    let today = now.format("%Y-%m-%d").to_string();
    if db::get_last_reminder_sent_day(pool).await?.as_deref() == Some(today.as_str()) {
        return Ok(no_notify());
    }

    if !is_past_reminder_time(&settings.time, now.time()) {
        return Ok(no_notify());
    }

    if settings.remind_review {
        let summary = crate::services::review_service::get_review_queue_summary(pool).await?;
        if summary.due_count > 0 {
            db::set_last_reminder_sent_day(pool, &today).await?;
            return Ok(ReminderCheckResult {
                should_notify: true,
                title: "复习提醒".into(),
                body: format!("你有 {} 张复习卡片待完成", summary.due_count),
                route: "review".into(),
            });
        }
    }

    if settings.remind_plan {
        if let Some(result) = check_plan_reminder(pool, &today).await? {
            db::set_last_reminder_sent_day(pool, &today).await?;
            return Ok(result);
        }
    }

    if settings.remind_reading {
        let today_seconds = db::sum_reading_seconds_for_books_since(
            pool,
            &all_book_ids(pool).await?,
            &today,
        )
        .await?;
        if today_seconds < 300 {
            db::set_last_reminder_sent_day(pool, &today).await?;
            return Ok(ReminderCheckResult {
                should_notify: true,
                title: "阅读提醒".into(),
                body: "今日尚未阅读，打开一本书开始今天的学习吧。".into(),
                route: "learning".into(),
            });
        }
    }

    Ok(no_notify())
}

async fn check_plan_reminder(pool: &SqlitePool, today: &str) -> AppResult<Option<ReminderCheckResult>> {
    let goals = db::list_learning_goals(pool).await?;
    for goal in goals {
        let since = period_start_day(&goal.cadence);
        let book_ids = db::list_plan_book_ids(pool, &goal.id).await?;
        let actual = db::sum_reading_seconds_for_books_since(pool, &book_ids, &since).await?;
        let target = period_target_seconds(&goal);
        if actual < target {
            let pending = db::list_plan_items(pool, &goal.id).await?;
            let next_title = pending
                .iter()
                .find(|item| item.status != "done")
                .map(|item| item.title.as_str())
                .unwrap_or("继续阅读");
            return Ok(Some(ReminderCheckResult {
                should_notify: true,
                title: "学习计划提醒".into(),
                body: format!("「{}」进度未达标，下一项：{}", goal.title, next_title),
                route: "learning".into(),
            }));
        }
        let _ = today;
    }
    Ok(None)
}

async fn all_book_ids(pool: &SqlitePool) -> AppResult<Vec<String>> {
    Ok(db::list_books(pool, &crate::models::GetBooksFilter::default())
        .await?
        .into_iter()
        .map(|book| book.id)
        .collect())
}

fn is_valid_time(value: &str) -> bool {
    NaiveTime::parse_from_str(value.trim(), "%H:%M").is_ok()
}

fn is_past_reminder_time(configured: &str, now: chrono::NaiveTime) -> bool {
    NaiveTime::parse_from_str(configured.trim(), "%H:%M")
        .map(|target| now >= target)
        .unwrap_or(false)
}

fn no_notify() -> ReminderCheckResult {
    ReminderCheckResult {
        should_notify: false,
        title: String::new(),
        body: String::new(),
        route: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_time_format() {
        assert!(is_valid_time("21:00"));
        assert!(!is_valid_time("9pm"));
    }
}
