//! 复习卡片：SM-2 队列、从标注/笔记生成卡片、提交复习结果。

use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{
    GenerateReviewCardsInput, GetReviewCardsFilter, ReviewCard, ReviewCardWithBook,
    ReviewQueueSummary, SubmitReviewInput, now_iso,
};
use crate::services::sm2::{next_review_date_from_today, sm2_schedule};
use sqlx::SqlitePool;
use uuid::Uuid;

const DEFAULT_CARD_LIMIT: i64 = 50;
const MAX_GENERATE_PER_BOOK: usize = 200;

pub async fn generate_review_cards(
    pool: &SqlitePool,
    input: GenerateReviewCardsInput,
) -> AppResult<i64> {
    let books = if let Some(book_id) = &input.book_id {
        vec![db::get_book(pool, book_id).await?]
    } else {
        db::list_books(pool, &crate::models::GetBooksFilter::default()).await?
    };

    let mut created = 0_i64;
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();

    for book in books {
        let mut book_created = 0_usize;
        let annotations = db::list_annotations(pool, &book.id).await?;
        for annotation in annotations {
            if book_created >= MAX_GENERATE_PER_BOOK {
                break;
            }
            if db::review_card_exists(pool, &book.id, "annotation", &annotation.id)
                .await?
            {
                continue;
            }
            let (front, back) = card_from_annotation(&annotation);
            if back.trim().is_empty() {
                continue;
            }
            insert_new_card(
                pool,
                &book.id,
                "annotation",
                Some(annotation.id.clone()),
                Some(annotation.anchor_value.clone()),
                &front,
                &back,
                &today,
            )
            .await?;
            created += 1;
            book_created += 1;
        }

        let summaries = db::list_summaries(pool, &book.id).await?;
        for summary in summaries {
            if summary.summary_type.starts_with("reading") { continue; }
            if book_created >= MAX_GENERATE_PER_BOOK {
                break;
            }
            if db::review_card_exists(pool, &book.id, "summary", &summary.id)
                .await?
            {
                continue;
            }
            let points = summary_bullets(&summary.content);
            for (index, point) in points.into_iter().enumerate() {
                if book_created >= MAX_GENERATE_PER_BOOK {
                    break;
                }
                let source_id = format!("{}:{}", summary.id, index);
                if db::review_card_exists(pool, &book.id, "summary", &source_id)
                    .await?
                {
                    continue;
                }
                let front = format!("「{}」的摘要要点是什么？", book.title);
                insert_new_card(
                    pool,
                    &book.id,
                    "summary",
                    Some(source_id),
                    summary.chapter_id.clone(),
                    &front,
                    &point,
                    &today,
                )
                .await?;
                created += 1;
                book_created += 1;
            }
        }
    }

    Ok(created)
}

pub async fn get_review_cards(
    pool: &SqlitePool,
    filter: GetReviewCardsFilter,
) -> AppResult<Vec<ReviewCardWithBook>> {
    let due_only = filter.due_only.unwrap_or(true);
    let limit = filter.limit.unwrap_or(DEFAULT_CARD_LIMIT).clamp(1, 200);
    let cards = db::list_review_cards(pool, due_only, limit).await?;
    enrich_cards(pool, cards).await
}

pub async fn get_review_queue_summary(pool: &SqlitePool) -> AppResult<ReviewQueueSummary> {
    Ok(ReviewQueueSummary {
        due_count: db::count_due_review_cards(pool).await?,
        total_count: db::count_review_cards(pool).await?,
    })
}

pub async fn submit_review(pool: &SqlitePool, input: SubmitReviewInput) -> AppResult<ReviewCardWithBook> {
    if !(0..=5).contains(&input.quality) {
        return Err(AppError::Other("quality 必须在 0-5 之间".into()));
    }

    let card = db::get_review_card(pool, &input.card_id).await?;
    let (ease_factor, interval_days, repetitions) = sm2_schedule(
        card.ease_factor,
        card.interval_days,
        card.repetitions,
        input.quality,
    );
    let next_review = next_review_date_from_today(interval_days);

    db::update_review_card_schedule(
        pool,
        &card.id,
        ease_factor,
        interval_days,
        repetitions,
        &next_review,
    )
    .await?;

    let updated = db::get_review_card(pool, &card.id).await?;
    let mut enriched = enrich_cards(pool, vec![updated]).await?;
    enriched.pop().ok_or_else(|| AppError::Other("review card missing after update".into()))
}

async fn enrich_cards(
    pool: &SqlitePool,
    cards: Vec<ReviewCard>,
) -> AppResult<Vec<ReviewCardWithBook>> {
    let mut result = Vec::with_capacity(cards.len());
    for card in cards {
        let book = db::get_book(pool, &card.book_id).await?;
        result.push(ReviewCardWithBook {
            card,
            book_title: book.title,
        });
    }
    Ok(result)
}

async fn insert_new_card(
    pool: &SqlitePool,
    book_id: &str,
    source_type: &str,
    source_id: Option<String>,
    source_anchor: Option<String>,
    front: &str,
    back: &str,
    next_review: &str,
) -> AppResult<()> {
    let card = ReviewCard {
        id: Uuid::new_v4().to_string(),
        book_id: book_id.to_string(),
        source_type: source_type.to_string(),
        source_id,
        source_anchor,
        front: front.trim().to_string(),
        back: back.trim().to_string(),
        ease_factor: 2.5,
        interval_days: 0,
        repetitions: 0,
        next_review: next_review.to_string(),
        created_at: now_iso(),
    };
    db::insert_review_card(pool, &card).await
}

fn card_from_annotation(annotation: &crate::models::Annotation) -> (String, String) {
    let clip = clip_text(annotation.selected_text.trim(), 120);
    if clip.is_empty() {
        return (String::new(), String::new());
    }

    let front = if let Some(note) = annotation.note_text.as_deref().filter(|t| !t.trim().is_empty())
    {
        format!("关于「{clip}…」，你的笔记提示是：\n{note}")
    } else {
        format!("这段高亮想表达什么？\n\n{clip}")
    };

    let mut back = clip.to_string();
    if let Some(note) = annotation
        .note_text
        .as_deref()
        .filter(|t| !t.trim().is_empty())
    {
        back.push_str("\n\n笔记：");
        back.push_str(note.trim());
    }

    (front, back)
}

fn summary_bullets(content: &str) -> Vec<String> {
    content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.trim_start_matches('-').trim_start_matches('*').trim())
        .filter(|line| line.chars().count() >= 8)
        .take(12)
        .map(|line| line.to_string())
        .collect()
}

fn clip_text(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        format!("{}…", text.chars().take(max_chars).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{init_pool, insert_annotation, insert_book};
    use crate::models::{Annotation, Book};

    fn sample_book(id: &str) -> Book {
        let now = now_iso();
        Book {
            id: id.into(),
            title: "测试书".into(),
            author: None,
            publisher: None,
            isbn: None,
            language: None,
            format: "epub".into(),
            file_path: format!("/tmp/{id}.epub"),
            source_import_path: None,
            cover_path: None,
            page_count: None,
            progress: 0.0,
            current_anchor: None,
            index_status: "ready".into(),
            status: "active".into(),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    #[test]
    fn summary_bullets_skips_short_lines() {
        let bullets = summary_bullets("- 短\n- 这是一个足够长的摘要要点\n## 标题");
        assert_eq!(bullets.len(), 1);
        assert!(bullets[0].contains("足够长"));
    }

    #[tokio::test]
    async fn generates_cards_from_annotations() {
        let pool = init_pool(":memory:").await.unwrap();
        insert_book(&pool, &sample_book("b1")).await.unwrap();
        let ann = Annotation {
            id: "a1".into(),
            book_id: "b1".into(),
            chapter_id: None,
            anchor_type: "cfi".into(),
            anchor_value: "epubcfi(/6/4)".into(),
            color: "#f4d03f".into(),
            mark_type: "highlight".into(),
            selected_text: "ThreadJigglePoint 是关键概念".into(),
            note_text: Some("与线程调度相关".into()),
            created_at: now_iso(),
            updated_at: now_iso(),
        };
        insert_annotation(&pool, &ann).await.unwrap();

        let created = generate_review_cards(
            &pool,
            GenerateReviewCardsInput {
                book_id: Some("b1".into()),
            },
        )
        .await
        .unwrap();
        assert_eq!(created, 1);

        let summary = get_review_queue_summary(&pool).await.unwrap();
        assert_eq!(summary.total_count, 1);
        assert_eq!(summary.due_count, 1);
    }
}
