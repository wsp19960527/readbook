//! 独立笔记：与书籍无关或跨书的 Markdown 笔记 CRUD。

use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::{CreateNoteInput, GetNotesFilter, Note, UpdateNoteInput};
use sqlx::SqlitePool;
use uuid::Uuid;

pub fn tiptap_json_to_plain(json: &str) -> AppResult<String> {
    let value: serde_json::Value = serde_json::from_str(json)
        .map_err(|e| AppError::ParseError(format!("invalid note json: {e}")))?;
    Ok(extract_plain_text(&value))
}

pub fn derive_note_title(content_json: &str, explicit: Option<&str>) -> AppResult<String> {
    if let Some(title) = explicit.map(str::trim).filter(|t| !t.is_empty()) {
        return Ok(title.chars().take(120).collect());
    }

    let value: serde_json::Value = serde_json::from_str(content_json)
        .map_err(|e| AppError::ParseError(format!("invalid note json: {e}")))?;

    if let Some(content) = value.get("content").and_then(|v| v.as_array()) {
        for node in content {
            if node.get("type").and_then(|v| v.as_str()) == Some("heading") {
                let text = extract_plain_text(node);
                if !text.is_empty() {
                    return Ok(text.chars().take(120).collect());
                }
            }
        }
    }

    let plain = extract_plain_text(&value);
    if plain.is_empty() {
        return Ok("无标题笔记".into());
    }
    Ok(plain.chars().take(120).collect())
}

fn extract_plain_text(value: &serde_json::Value) -> String {
    let mut parts = Vec::new();
    walk_tiptap(value, &mut parts);
    parts.join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

fn walk_tiptap(value: &serde_json::Value, parts: &mut Vec<String>) {
    if let Some(text) = value.get("text").and_then(|v| v.as_str()) {
        parts.push(text.to_string());
    }
    if let Some(content) = value.get("content").and_then(|v| v.as_array()) {
        for child in content {
            walk_tiptap(child, parts);
        }
    }
}

pub async fn create_note(pool: &SqlitePool, input: CreateNoteInput) -> AppResult<Note> {
    let title = derive_note_title(&input.content_json, input.title.as_deref())?;
    let content_md = tiptap_json_to_plain(&input.content_json)?;
    let now = crate::models::now_iso();
    let note = Note {
        id: Uuid::new_v4().to_string(),
        book_id: input.book_id,
        anchor: input.anchor,
        title,
        content_json: input.content_json,
        content_md,
        is_card: 0,
        created_at: now.clone(),
        updated_at: now,
    };
    db::insert_note(pool, &note).await?;
    let synced = db::get_note(pool, &note.id).await?;
    crate::services::note_graph_service::sync_note_links_from_content(pool, &synced).await?;
    Ok(synced)
}

pub async fn update_note(pool: &SqlitePool, input: UpdateNoteInput) -> AppResult<Note> {
    let existing = db::get_note(pool, &input.id).await?;
    let title = derive_note_title(
        &input.content_json,
        input.title.as_deref().or(Some(existing.title.as_str())),
    )?;
    let content_md = tiptap_json_to_plain(&input.content_json)?;
    db::update_note(
        pool,
        &input.id,
        &title,
        &input.content_json,
        &content_md,
    )
    .await?;
    let updated = db::get_note(pool, &input.id).await?;
    crate::services::note_graph_service::sync_note_links_from_content(pool, &updated).await?;
    Ok(updated)
}

pub async fn delete_note(pool: &SqlitePool, note_id: &str) -> AppResult<()> {
    db::delete_note(pool, note_id).await
}

pub async fn get_notes(pool: &SqlitePool, filter: GetNotesFilter) -> AppResult<Vec<Note>> {
    db::list_notes(pool, filter.book_id.as_deref()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derives_title_from_heading() {
        let json = r#"{"type":"doc","content":[{"type":"heading","content":[{"type":"text","text":"第十三章"}]},{"type":"paragraph","content":[{"type":"text","text":"正文"}]}]}"#;
        assert_eq!(
            derive_note_title(json, None).unwrap(),
            "第十三章"
        );
    }

    #[test]
    fn empty_doc_gets_default_title() {
        let json = r#"{"type":"doc","content":[{"type":"paragraph"}]}"#;
        assert_eq!(derive_note_title(json, None).unwrap(), "无标题笔记");
    }

    #[test]
    fn extracts_plain_text() {
        let json = r#"{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"ThreadJigglePoint.jiggle"}]}]}"#;
        assert!(tiptap_json_to_plain(json).unwrap().contains("ThreadJigglePoint"));
    }
}
