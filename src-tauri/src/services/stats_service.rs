//! 阅读统计：会话记录、每日/每书阅读时长与日历热力图数据。

use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{
    BookReadingStat, DailyReadingStat, GetReadingStatsFilter, ReadingSession, ReadingStats,
    RecordReadingTimeInput, now_iso,
};
use chrono::{Duration, NaiveDate};
use sqlx::SqlitePool;
use uuid::Uuid;

const DEFAULT_RANGE_DAYS: i64 = 90;
const MIN_RECORD_SECONDS: i64 = 5;
const MAX_RECORD_SECONDS: i64 = 3600;

pub async fn record_reading_time(
    pool: &SqlitePool,
    input: RecordReadingTimeInput,
) -> AppResult<()> {
    let seconds = input.duration_seconds.clamp(0, MAX_RECORD_SECONDS);
    if seconds < MIN_RECORD_SECONDS {
        return Ok(());
    }

    if !is_valid_local_date(&input.local_date) {
        return Err(AppError::Other("local_date 格式应为 YYYY-MM-DD".into()));
    }

    db::get_book(pool, &input.book_id).await?;

    let ended_at = now_iso();
    let started_at = (chrono::Utc::now() - Duration::seconds(seconds))
        .to_rfc3339();

    let session = ReadingSession {
        id: Uuid::new_v4().to_string(),
        book_id: input.book_id,
        day: input.local_date,
        started_at,
        ended_at,
        duration_seconds: seconds,
        pages_read: 0,
    };

    db::insert_reading_session(pool, &session).await
}

pub async fn get_reading_stats(
    pool: &SqlitePool,
    filter: GetReadingStatsFilter,
) -> AppResult<ReadingStats> {
    let range_days = filter.days.unwrap_or(DEFAULT_RANGE_DAYS).clamp(7, 365);
    let today = local_today_from_utc();
    let since = today - Duration::days(range_days - 1);
    let since_day = since.format("%Y-%m-%d").to_string();
    let week_start = (today - Duration::days(6)).format("%Y-%m-%d").to_string();
    let today_str = today.format("%Y-%m-%d").to_string();

    let daily_rows = db::sum_reading_seconds_by_day(pool, &since_day).await?;
    let daily_map: std::collections::HashMap<String, i64> =
        daily_rows.into_iter().collect();

    let mut daily = Vec::new();
    let mut cursor = since;
    while cursor <= today {
        let key = cursor.format("%Y-%m-%d").to_string();
        daily.push(DailyReadingStat {
            date: key.clone(),
            seconds: *daily_map.get(&key).unwrap_or(&0),
        });
        cursor += Duration::days(1);
    }

    let today_seconds = *daily_map.get(&today_str).unwrap_or(&0);
    let week_seconds: i64 = daily
        .iter()
        .filter(|item| item.date >= week_start)
        .map(|item| item.seconds)
        .sum();

    let total_seconds = db::total_reading_seconds(pool).await?;
    let streak_days = compute_streak(&daily_map, today);

    let book_rows = db::sum_reading_seconds_by_book(pool, &since_day).await?;
    let mut by_book = Vec::new();
    for (book_id, seconds) in book_rows {
        if seconds <= 0 {
            continue;
        }
        let book = db::get_book(pool, &book_id).await?;
        by_book.push(BookReadingStat {
            book_id,
            title: book.title,
            seconds,
            progress: book.progress,
        });
    }

    Ok(ReadingStats {
        total_seconds,
        today_seconds,
        week_seconds,
        streak_days,
        daily,
        by_book,
    })
}

fn is_valid_local_date(value: &str) -> bool {
    NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok()
}

fn local_today_from_utc() -> NaiveDate {
    chrono::Local::now().date_naive()
}

fn compute_streak(
    daily_map: &std::collections::HashMap<String, i64>,
    today: NaiveDate,
) -> i64 {
    let mut streak = 0_i64;
    let mut cursor = today;
    loop {
        let key = cursor.format("%Y-%m-%d").to_string();
        let seconds = daily_map.get(&key).copied().unwrap_or(0);
        if seconds <= 0 {
            break;
        }
        streak += 1;
        cursor -= Duration::days(1);
    }
    streak
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{init_pool, insert_book, insert_reading_session};
    use crate::models::Book;

    fn sample_book(id: &str) -> Book {
        let now = now_iso();
        Book {
            id: id.into(),
            title: "Test Book".into(),
            author: None,
            publisher: None,
            isbn: None,
            language: None,
            format: "epub".into(),
            file_path: format!("/tmp/{id}.epub"),
            source_import_path: None,
            cover_path: None,
            page_count: None,
            progress: 0.35,
            current_anchor: None,
            index_status: "ready".into(),
            status: "active".into(),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    fn session(book_id: &str, day: &str, seconds: i64) -> ReadingSession {
        ReadingSession {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.into(),
            day: day.into(),
            started_at: format!("{day}T10:00:00Z"),
            ended_at: format!("{day}T10:30:00Z"),
            duration_seconds: seconds,
            pages_read: 0,
        }
    }

    #[test]
    fn compute_streak_counts_consecutive_days() {
        let today = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
        let mut map = std::collections::HashMap::new();
        map.insert("2026-06-15".into(), 600);
        map.insert("2026-06-14".into(), 300);
        map.insert("2026-06-13".into(), 0);
        assert_eq!(compute_streak(&map, today), 2);
    }

    #[tokio::test]
    async fn aggregates_reading_stats() {
        let pool = init_pool(":memory:").await.unwrap();
        insert_book(&pool, &sample_book("b1")).await.unwrap();
        insert_reading_session(&pool, &session("b1", "2026-06-10", 1200))
            .await
            .unwrap();
        insert_reading_session(&pool, &session("b1", "2026-06-11", 600))
            .await
            .unwrap();

        let stats = get_reading_stats(
            &pool,
            GetReadingStatsFilter {
                days: Some(90),
            },
        )
        .await
        .unwrap();

        assert_eq!(stats.total_seconds, 1800);
        assert_eq!(stats.by_book.len(), 1);
        assert_eq!(stats.by_book[0].seconds, 1800);
    }

    #[tokio::test]
    async fn ignores_short_reading_chunks() {
        let pool = init_pool(":memory:").await.unwrap();
        insert_book(&pool, &sample_book("b1")).await.unwrap();

        record_reading_time(
            &pool,
            RecordReadingTimeInput {
                book_id: "b1".into(),
                duration_seconds: 2,
                local_date: "2026-06-10".into(),
            },
        )
        .await
        .unwrap();

        assert_eq!(db::total_reading_seconds(&pool).await.unwrap(), 0);
    }
}
