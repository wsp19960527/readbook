//! 标签管理：书籍标签 CRUD、按标签筛选书架列表。

use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{AddBookTagInput, BookWithTags, GetBooksFilter, RemoveBookTagInput, Tag};
use sqlx::SqlitePool;
use uuid::Uuid;

const TAG_COLORS: [&str; 5] = ["#5dade2", "#58d68d", "#f4d03f", "#bb8fce", "#ec7063"];

pub fn normalize_tag_name(raw: &str) -> Option<String> {
    let name = raw.trim();
    if name.is_empty() || name.chars().count() > 32 {
        return None;
    }
    Some(name.to_string())
}

pub fn tag_color_for(name: &str) -> String {
    let idx = name
        .bytes()
        .fold(0usize, |acc, b| acc.wrapping_add(b as usize))
        % TAG_COLORS.len();
    TAG_COLORS[idx].to_string()
}

pub async fn list_books_with_tags(
    pool: &SqlitePool,
    filter: GetBooksFilter,
) -> AppResult<Vec<BookWithTags>> {
    let books = db::list_books(pool, &filter).await?;
    let book_ids: Vec<String> = books.iter().map(|b| b.id.clone()).collect();
    let tag_map = db::list_tags_for_books(pool, &book_ids).await?;

    Ok(books
        .into_iter()
        .map(|book| {
            let tags = tag_map.get(&book.id).cloned().unwrap_or_default();
            BookWithTags { book, tags }
        })
        .collect())
}

pub async fn list_tags(pool: &SqlitePool) -> AppResult<Vec<Tag>> {
    db::list_tags(pool).await
}

pub async fn add_book_tag(pool: &SqlitePool, input: AddBookTagInput) -> AppResult<Tag> {
    let name = normalize_tag_name(&input.name)
        .ok_or_else(|| AppError::Other("标签名无效".into()))?;

    db::get_book(pool, &input.book_id).await?;

    let tag = if let Some(existing) = db::get_tag_by_name(pool, &name).await? {
        existing
    } else {
        let tag = Tag {
            id: Uuid::new_v4().to_string(),
            name: name.clone(),
            color: tag_color_for(&name),
        };
        db::insert_tag(pool, &tag).await?;
        tag
    };

    db::attach_book_tag(pool, &input.book_id, &tag.id).await?;
    Ok(tag)
}

pub async fn remove_book_tag(pool: &SqlitePool, input: RemoveBookTagInput) -> AppResult<()> {
    db::detach_book_tag(pool, &input.book_id, &input.tag_id).await?;
    db::delete_orphan_tags(pool).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{init_pool, insert_book, list_books, list_tags_for_book};
    use crate::models::{now_iso, Book};

    fn sample_book(id: &str) -> Book {
        let now = now_iso();
        Book {
            id: id.into(),
            title: "Test".into(),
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
    fn normalizes_tag_name() {
        assert_eq!(normalize_tag_name("  小说  "), Some("小说".into()));
        assert!(normalize_tag_name("   ").is_none());
    }

    #[tokio::test]
    async fn filters_books_by_tag() {
        let pool = init_pool(":memory:").await.unwrap();
        insert_book(&pool, &sample_book("a")).await.unwrap();
        insert_book(&pool, &sample_book("b")).await.unwrap();

        add_book_tag(
            &pool,
            AddBookTagInput {
                book_id: "a".into(),
                name: "技术".into(),
            },
        )
        .await
        .unwrap();

        let filtered = list_books_with_tags(
            &pool,
            GetBooksFilter {
                tag_id: Some(
                    list_tags_for_book(&pool, "a")
                        .await
                        .unwrap()
                        .first()
                        .unwrap()
                        .id
                        .clone(),
                ),
            },
        )
        .await
        .unwrap();

        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].book.id, "a");
        assert_eq!(filtered[0].tags[0].name, "技术");

        let all = list_books(&pool, &GetBooksFilter::default()).await.unwrap();
        assert_eq!(all.len(), 2);
    }
}
