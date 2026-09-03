//! 阅读器相关命令：章节、进度、标注、搜索、导出。
//!
//! 前端通过 `invoke("命令名", { ... })` 调用，对应 `src/lib/tauri.ts` 中的封装函数。

use crate::db;
use crate::error::CommandError;
use crate::models::{
    Annotation, Book, Chapter, ChapterContent, CreateAnnotationInput, DictResult,
    ReadingProgressInput, SearchHit, SearchOptions, UpdateAnnotationInput,
};
use crate::services::{content_service, dictionary_service, export_service, reader_service};
use std::fs;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

use super::AppState;

/// 按 ID 获取书籍元数据。
#[tauri::command]
pub async fn get_book(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Book, CommandError> {
    db::get_book(&state.pool, &book_id).await.map_err(Into::into)
}

/// 获取书籍章节目录。
#[tauri::command]
pub async fn get_chapters(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Vec<Chapter>, CommandError> {
    db::list_chapters(&state.pool, &book_id)
        .await
        .map_err(Into::into)
}

/// 获取单章正文（HTML/纯文本，供 foliate 渲染）。
#[tauri::command]
pub async fn get_chapter_content(
    state: State<'_, AppState>,
    chapter_id: String,
) -> Result<ChapterContent, CommandError> {
    reader_service::get_chapter_content(&state.pool, &chapter_id)
        .await
        .map_err(Into::into)
}

/// 保存阅读进度（章节、CFI、百分比）。
#[tauri::command]
pub async fn save_reading_progress(
    state: State<'_, AppState>,
    input: ReadingProgressInput,
) -> Result<(), CommandError> {
    reader_service::save_progress(&state.pool, input)
        .await
        .map_err(Into::into)
}

/// 创建高亮/标注。
#[tauri::command]
pub async fn create_annotation(
    state: State<'_, AppState>,
    input: CreateAnnotationInput,
) -> Result<Annotation, CommandError> {
    reader_service::create_annotation(&state.pool, input)
        .await
        .map_err(Into::into)
}

/// 列出某本书的全部标注。
#[tauri::command]
pub async fn get_annotations(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Vec<Annotation>, CommandError> {
    db::list_annotations(&state.pool, &book_id)
        .await
        .map_err(Into::into)
}

/// 删除标注。
#[tauri::command]
pub async fn delete_annotation(
    state: State<'_, AppState>,
    annotation_id: String,
) -> Result<(), CommandError> {
    db::delete_annotation(&state.pool, &annotation_id)
        .await
        .map_err(Into::into)
}

/// 仅更新标注的笔记文字（不改选区与颜色）。
#[tauri::command]
pub async fn update_annotation(
    state: State<'_, AppState>,
    input: UpdateAnnotationInput,
) -> Result<Annotation, CommandError> {
    reader_service::update_annotation_note(&state.pool, input)
        .await
        .map_err(Into::into)
}

/// 书内全文搜索（Tantivy + 线性兜底）。
#[tauri::command]
pub async fn search_in_book(
    state: State<'_, AppState>,
    book_id: String,
    query: String,
    options: Option<SearchOptions>,
) -> Result<Vec<SearchHit>, CommandError> {
    reader_service::search_in_book(&state.pool, &state.paths, &book_id, &query, options)
        .await
        .map_err(Into::into)
}

/// 查词（本地词典表 + 简单英文词形处理）。
#[tauri::command]
pub async fn lookup_word(
    state: State<'_, AppState>,
    word: String,
    lang: Option<String>,
) -> Result<DictResult, CommandError> {
    dictionary_service::lookup_word(&state.pool, &word, lang.as_deref())
        .await
        .map_err(Into::into)
}

/// 打开阅读器时的初始状态：书籍、目录、上次阅读位置。
#[tauri::command]
pub async fn get_reader_state(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<ReaderState, CommandError> {
    let book = db::get_book(&state.pool, &book_id).await?;
    let chapters = db::list_chapters(&state.pool, &book_id).await?;
    let initial_chapter_id = reader_service::resolve_initial_chapter_id(&book, &chapters);
    let initial_cfi = reader_service::resolve_initial_cfi(&book);
    Ok(ReaderState {
        book,
        chapters,
        initial_chapter_id,
        initial_cfi,
    })
}

/// 读取原始书文件字节（EPUB/PDF/TXT），供前端 foliate 加载。
#[tauri::command]
pub async fn read_book_file(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Vec<u8>, CommandError> {
    let book = db::get_book(&state.pool, &book_id).await?;
    let bytes = fs::read(&book.file_path).map_err(|e| CommandError {
        code: "READ_FILE_FAILED".into(),
        message: e.to_string(),
    })?;
    Ok(bytes)
}

/// 阅读器打开时返回给前端的聚合结构。
#[derive(serde::Serialize)]
pub struct ReaderState {
    pub book: Book,
    pub chapters: Vec<Chapter>,
    pub initial_chapter_id: Option<String>,
    pub initial_cfi: Option<String>,
}

/// 重新解析书籍并写入 chapters 表（修复损坏目录等）。
#[tauri::command]
pub async fn rebuild_book_content(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<(), CommandError> {
    content_service::rebuild_book_content(&state.pool, &state.paths, &book_id)
        .await
        .map_err(Into::into)
}

/// 导出标注为 Markdown；弹出系统保存对话框，用户取消则返回 `None`。
#[tauri::command]
pub async fn export_annotations_markdown(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Option<String>, CommandError> {
    let book = db::get_book(&state.pool, &book_id).await?;
    let chapters = db::list_chapters(&state.pool, &book_id).await?;
    let annotations = db::list_annotations(&state.pool, &book_id).await?;
    let markdown = export_service::render_annotations_markdown(&book, &chapters, &annotations);

    let default_name = format!(
        "{}-annotations.md",
        export_service::sanitize_filename(&book.title)
    );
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
