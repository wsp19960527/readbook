//! 知识库：聚合标注与笔记，支持多维筛选与导出数据结构组装。

use crate::db;
use crate::error::AppResult;
use crate::models::{Annotation, Book, Chapter, GetKnowledgeFilter, KnowledgeItem, Note};
use sqlx::SqlitePool;
use std::collections::{HashMap, HashSet};

pub async fn list_knowledge_items(
    pool: &SqlitePool,
    filter: GetKnowledgeFilter,
) -> AppResult<Vec<KnowledgeItem>> {
    let include_notes = filter.kind.as_deref() != Some("annotation");
    let include_annotations = filter.kind.as_deref() != Some("note");

    let scoped_book_ids = resolve_book_scope(pool, &filter).await?;
    if scoped_book_ids.as_ref().is_some_and(|ids| ids.is_empty()) {
        return Ok(vec![]);
    }

    let book_titles = load_book_titles(pool, scoped_book_ids.as_deref()).await?;

    let mut items = Vec::new();

    if include_notes {
        let notes = if let Some(book_id) = filter.book_id.as_deref() {
            db::list_notes(pool, Some(book_id)).await?
        } else {
            let all = db::list_notes(pool, None).await?;
            match scoped_book_ids.as_ref() {
                Some(ids) => {
                    let set: std::collections::HashSet<&str> =
                        ids.iter().map(String::as_str).collect();
                    all.into_iter()
                        .filter(|note| {
                            note.book_id
                                .as_deref()
                                .is_some_and(|id| set.contains(id))
                        })
                        .collect()
                }
                None => all,
            }
        };
        items.extend(notes.into_iter().map(|note| note_to_item(&note, &book_titles)));
    }

    if include_annotations {
        let annotations =
            db::list_annotations_scoped(pool, scoped_book_ids.as_deref()).await?;
        items.extend(
            annotations
                .into_iter()
                .map(|annotation| annotation_to_item(&annotation, &book_titles)),
        );
    }

    items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok(items)
}

async fn resolve_book_scope(
    pool: &SqlitePool,
    filter: &GetKnowledgeFilter,
) -> AppResult<Option<Vec<String>>> {
    if let Some(book_id) = &filter.book_id {
        return Ok(Some(vec![book_id.clone()]));
    }
    if let Some(tag_id) = &filter.tag_id {
        let books = db::list_books(
            pool,
            &crate::models::GetBooksFilter {
                tag_id: Some(tag_id.clone()),
            },
        )
        .await?;
        return Ok(Some(books.into_iter().map(|book| book.id).collect()));
    }
    Ok(None)
}

async fn load_book_titles(
    pool: &SqlitePool,
    scoped_book_ids: Option<&[String]>,
) -> AppResult<HashMap<String, String>> {
    let books = if let Some(ids) = scoped_book_ids {
        if ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut map = HashMap::new();
        for id in ids {
            if let Ok(book) = db::get_book(pool, id).await {
                map.insert(book.id.clone(), book.title);
            }
        }
        map
    } else {
        db::list_books(pool, &crate::models::GetBooksFilter::default())
            .await?
            .into_iter()
            .map(|book| (book.id.clone(), book.title))
            .collect()
    };
    Ok(books)
}

fn note_to_item(note: &Note, book_titles: &HashMap<String, String>) -> KnowledgeItem {
    let preview = note.content_md.clone();
    KnowledgeItem {
        id: note.id.clone(),
        kind: "note".into(),
        book_id: note.book_id.clone(),
        book_title: note
            .book_id
            .as_deref()
            .and_then(|id| book_titles.get(id).cloned()),
        title: note.title.clone(),
        preview,
        anchor: note.anchor.clone(),
        mark_type: None,
        color: None,
        created_at: note.created_at.clone(),
        updated_at: note.updated_at.clone(),
    }
}

fn annotation_to_item(annotation: &Annotation, book_titles: &HashMap<String, String>) -> KnowledgeItem {
    let title = if annotation.selected_text.trim().is_empty() {
        "标注".into()
    } else {
        truncate_preview(annotation.selected_text.trim())
    };
    let preview = annotation
        .note_text
        .as_deref()
        .filter(|text| !text.trim().is_empty())
        .map(|text| truncate_preview(text.trim()))
        .unwrap_or_else(|| truncate_preview(annotation.selected_text.trim()));

    KnowledgeItem {
        id: annotation.id.clone(),
        kind: "annotation".into(),
        book_id: Some(annotation.book_id.clone()),
        book_title: book_titles.get(&annotation.book_id).cloned(),
        title,
        preview,
        anchor: Some(annotation.anchor_value.clone()),
        mark_type: Some(annotation.mark_type.clone()),
        color: Some(annotation.color.clone()),
        created_at: annotation.created_at.clone(),
        updated_at: annotation.updated_at.clone(),
    }
}

#[derive(Debug, Clone)]
pub struct KnowledgeExportData {
    pub notes: Vec<Note>,
    pub annotations: Vec<Annotation>,
    pub books: HashMap<String, Book>,
    pub chapters_by_book: HashMap<String, Vec<Chapter>>,
}

pub async fn load_knowledge_export_data(
    pool: &SqlitePool,
    filter: GetKnowledgeFilter,
) -> AppResult<KnowledgeExportData> {
    let include_notes = filter.kind.as_deref() != Some("annotation");
    let include_annotations = filter.kind.as_deref() != Some("note");
    let scoped_book_ids = resolve_book_scope(pool, &filter).await?;

    if scoped_book_ids.as_ref().is_some_and(|ids| ids.is_empty()) {
        return Ok(KnowledgeExportData {
            notes: vec![],
            annotations: vec![],
            books: HashMap::new(),
            chapters_by_book: HashMap::new(),
        });
    }

    let mut notes = Vec::new();
    if include_notes {
        notes = if let Some(book_id) = filter.book_id.as_deref() {
            db::list_notes(pool, Some(book_id)).await?
        } else {
            let all = db::list_notes(pool, None).await?;
            match scoped_book_ids.as_ref() {
                Some(ids) => {
                    let set: HashSet<&str> = ids.iter().map(String::as_str).collect();
                    all.into_iter()
                        .filter(|note| {
                            note.book_id
                                .as_deref()
                                .is_some_and(|id| set.contains(id))
                        })
                        .collect()
                }
                None => all,
            }
        };
    }

    let mut annotations = Vec::new();
    if include_annotations {
        annotations = db::list_annotations_scoped(pool, scoped_book_ids.as_deref()).await?;
    }

    let mut book_ids: HashSet<String> = HashSet::new();
    for note in &notes {
        if let Some(id) = &note.book_id {
            book_ids.insert(id.clone());
        }
    }
    for annotation in &annotations {
        book_ids.insert(annotation.book_id.clone());
    }

    let mut books = HashMap::new();
    let mut chapters_by_book = HashMap::new();
    for book_id in book_ids {
        if let Ok(book) = db::get_book(pool, &book_id).await {
            books.insert(book_id.clone(), book);
        }
        if let Ok(chapters) = db::list_chapters(pool, &book_id).await {
            chapters_by_book.insert(book_id, chapters);
        }
    }

    Ok(KnowledgeExportData {
        notes,
        annotations,
        books,
        chapters_by_book,
    })
}

fn truncate_preview(text: &str) -> String {
    let compact: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() <= 160 {
        compact
    } else {
        compact.chars().take(160).collect::<String>() + "…"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{init_pool, insert_annotation, insert_book, insert_note};
    use crate::models::{now_iso, Annotation, Book, Note};

    #[test]
    fn knowledge_search_receives_complete_note_content() {
        let content = "摘要".repeat(100) + "后段关键观点";
        let note = sample_note("n", "b", "累计总结", &content);
        assert!(note_to_item(&note, &HashMap::new()).preview.contains("后段关键观点"));
    }

    fn sample_book(id: &str, title: &str) -> Book {
        let now = now_iso();
        Book {
            id: id.into(),
            title: title.into(),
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

    fn sample_note(id: &str, book_id: &str, title: &str, md: &str) -> Note {
        let now = now_iso();
        Note {
            id: id.into(),
            book_id: Some(book_id.into()),
            anchor: None,
            title: title.into(),
            content_json: r#"{"type":"doc","content":[]}"#.into(),
            content_md: md.into(),
            is_card: 0,
            created_at: now.clone(),
            updated_at: now,
        }
    }

    fn sample_annotation(id: &str, book_id: &str, text: &str) -> Annotation {
        let now = now_iso();
        Annotation {
            id: id.into(),
            book_id: book_id.into(),
            chapter_id: None,
            anchor_type: "cfi".into(),
            anchor_value: "epubcfi(/6/4)".into(),
            color: "#f4d03f".into(),
            mark_type: "highlight".into(),
            selected_text: text.into(),
            note_text: Some("我的批注".into()),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    #[tokio::test]
    async fn merges_notes_and_annotations_by_updated_at() {
        let pool = init_pool(":memory:").await.unwrap();
        insert_book(&pool, &sample_book("b1", "测试书")).await.unwrap();
        insert_note(
            &pool,
            &sample_note("n1", "b1", "章节笔记", "笔记正文"),
        )
        .await
        .unwrap();
        insert_annotation(&pool, &sample_annotation("a1", "b1", "高亮片段"))
            .await
            .unwrap();

        let items = list_knowledge_items(&pool, GetKnowledgeFilter::default())
            .await
            .unwrap();
        assert_eq!(items.len(), 2);
        assert!(items.iter().any(|item| item.kind == "note"));
        assert!(items.iter().any(|item| item.kind == "annotation"));
    }

    #[tokio::test]
    async fn filters_by_kind_and_tag() {
        let pool = init_pool(":memory:").await.unwrap();
        insert_book(&pool, &sample_book("a", "书A")).await.unwrap();
        insert_book(&pool, &sample_book("b", "书B")).await.unwrap();
        insert_note(&pool, &sample_note("n1", "a", "A笔记", "内容A"))
            .await
            .unwrap();
        insert_note(&pool, &sample_note("n2", "b", "B笔记", "内容B"))
            .await
            .unwrap();

        let tag = crate::services::tag_service::add_book_tag(
            &pool,
            crate::models::AddBookTagInput {
                book_id: "a".into(),
                name: "哲学".into(),
            },
        )
        .await
        .unwrap();

        let tagged = list_knowledge_items(
            &pool,
            GetKnowledgeFilter {
                tag_id: Some(tag.id),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert_eq!(tagged.len(), 1);
        assert_eq!(tagged[0].book_id.as_deref(), Some("a"));

        let notes_only = list_knowledge_items(
            &pool,
            GetKnowledgeFilter {
                kind: Some("note".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(notes_only.iter().all(|item| item.kind == "note"));
    }
}
