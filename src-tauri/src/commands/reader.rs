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

#[tauri::command]
pub async fn get_book(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Book, CommandError> {
    db::get_book(&state.pool, &book_id).await.map_err(Into::into)
}

#[tauri::command]
pub async fn get_chapters(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Vec<Chapter>, CommandError> {
    db::list_chapters(&state.pool, &book_id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_chapter_content(
    state: State<'_, AppState>,
    chapter_id: String,
) -> Result<ChapterContent, CommandError> {
    reader_service::get_chapter_content(&state.pool, &chapter_id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn save_reading_progress(
    state: State<'_, AppState>,
    input: ReadingProgressInput,
) -> Result<(), CommandError> {
    reader_service::save_progress(&state.pool, input)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn create_annotation(
    state: State<'_, AppState>,
    input: CreateAnnotationInput,
) -> Result<Annotation, CommandError> {
    reader_service::create_annotation(&state.pool, input)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_annotations(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Vec<Annotation>, CommandError> {
    db::list_annotations(&state.pool, &book_id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn delete_annotation(
    state: State<'_, AppState>,
    annotation_id: String,
) -> Result<(), CommandError> {
    db::delete_annotation(&state.pool, &annotation_id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn update_annotation(
    state: State<'_, AppState>,
    input: UpdateAnnotationInput,
) -> Result<Annotation, CommandError> {
    reader_service::update_annotation_note(&state.pool, input)
        .await
        .map_err(Into::into)
}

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

#[derive(serde::Serialize)]
pub struct ReaderState {
    pub book: Book,
    pub chapters: Vec<Chapter>,
    pub initial_chapter_id: Option<String>,
    pub initial_cfi: Option<String>,
}

#[tauri::command]
pub async fn rebuild_book_content(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<(), CommandError> {
    content_service::rebuild_book_content(&state.pool, &state.paths, &book_id)
        .await
        .map_err(Into::into)
}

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
        sanitize_filename(&book.title)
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

fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect()
}
