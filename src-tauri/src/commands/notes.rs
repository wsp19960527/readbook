//! 笔记 CRUD、导出与笔记图谱（双链 / 手动链接）。

use crate::db;
use crate::error::CommandError;
use crate::models::{
    CreateNoteInput, GetNoteGraphFilter, GetNotesFilter, GraphData, LinkNotesInput, Note,
    NoteLink, UpdateNoteInput,
};
use crate::services::{export_service, note_graph_service, note_service};
use std::fs;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

use super::AppState;

/// 创建笔记（TipTap JSON + Markdown，保存后同步 wikilink）。
#[tauri::command]
pub async fn create_note(
    state: State<'_, AppState>,
    input: CreateNoteInput,
) -> Result<Note, CommandError> {
    note_service::create_note(&state.pool, input)
        .await
        .map_err(Into::into)
}

/// 更新笔记内容与标题。
#[tauri::command]
pub async fn update_note(
    state: State<'_, AppState>,
    input: UpdateNoteInput,
) -> Result<Note, CommandError> {
    note_service::update_note(&state.pool, input)
        .await
        .map_err(Into::into)
}

/// 删除笔记及其关联链接。
#[tauri::command]
pub async fn delete_note(
    state: State<'_, AppState>,
    note_id: String,
) -> Result<(), CommandError> {
    note_service::delete_note(&state.pool, &note_id)
        .await
        .map_err(Into::into)
}

/// 按书籍或全局筛选笔记列表。
#[tauri::command]
pub async fn get_notes(
    state: State<'_, AppState>,
    filter: GetNotesFilter,
) -> Result<Vec<Note>, CommandError> {
    note_service::get_notes(&state.pool, filter)
        .await
        .map_err(Into::into)
}

/// 导出某书笔记为 Markdown 文件。
#[tauri::command]
pub async fn export_notes_markdown(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Option<String>, CommandError> {
    let book = db::get_book(&state.pool, &book_id).await?;
    let notes = db::list_notes(&state.pool, Some(&book_id)).await?;
    let markdown = export_service::render_notes_markdown(&book, &notes);

    let default_name = format!("{}-notes.md", export_service::sanitize_filename(&book.title));
    let save_path = app
        .dialog()
        .file()
        .set_file_name(&default_name)
        .add_filter("Markdown", &["md"])
        .blocking_save_file();

    let Some(path) = save_path else {
        return Ok(None);
    };

    let path = path.into_path().map_err(|e| CommandError {
        code: "INVALID_PATH".into(),
        message: e.to_string(),
    })?;
    fs::write(&path, markdown).map_err(|e| CommandError {
        code: "WRITE_FAILED".into(),
        message: e.to_string(),
    })?;
    Ok(Some(path.to_string_lossy().to_string()))
}

/// 手动建立两条笔记之间的链接。
#[tauri::command]
pub async fn link_notes(
    state: State<'_, AppState>,
    input: LinkNotesInput,
) -> Result<NoteLink, CommandError> {
    note_graph_service::link_notes(&state.pool, input)
        .await
        .map_err(Into::into)
}

/// 删除笔记链接（可指定 link_type，默认删全部类型）。
#[tauri::command]
pub async fn unlink_notes(
    state: State<'_, AppState>,
    source_id: String,
    target_id: String,
    link_type: Option<String>,
) -> Result<(), CommandError> {
    note_graph_service::unlink_notes(
        &state.pool,
        &source_id,
        &target_id,
        link_type.as_deref(),
    )
    .await
    .map_err(Into::into)
}

/// 获取笔记关系图谱（节点 + 边，供 Cytoscape 渲染）。
#[tauri::command]
pub async fn get_note_graph(
    state: State<'_, AppState>,
    filter: GetNoteGraphFilter,
) -> Result<GraphData, CommandError> {
    note_graph_service::get_note_graph(&state.pool, filter)
        .await
        .map_err(Into::into)
}
