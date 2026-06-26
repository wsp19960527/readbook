use crate::error::CommandError;
use crate::models::{
    AiMessage, AskLibraryQuestionInput, AskQuestionInput, GenerateMindmapInput,
    GenerateSummaryInput, IndexProgress, LibraryAiMessage, Mindmap, RAGResponse, Summary,
};
use crate::services::index_pipeline::{get_index_progress, index_book_vectors};
use crate::services::mindmap_service::{generate_mindmap, get_book_mindmap as fetch_book_mindmap};
use crate::services::rag_service::{
    ask_library_question as run_library_question, ask_question, count_searchable_books,
    list_chat_history, list_library_chat_history,
};
use crate::services::summary_service::{generate_summary, list_summaries};
use crate::commands::AppState;
use tauri::State;

#[tauri::command]
pub async fn index_book(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<IndexProgress, CommandError> {
    let count = index_book_vectors(&state.pool, &state.paths, &book_id)
        .await
        .map_err(CommandError::from)?;
    let (index_status, _) = get_index_progress(&state.pool, &book_id)
        .await
        .map_err(CommandError::from)?;
    Ok(IndexProgress {
        book_id,
        index_status,
        chunk_count: count,
    })
}

#[tauri::command]
pub async fn get_index_status(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<IndexProgress, CommandError> {
    let (index_status, chunk_count) = get_index_progress(&state.pool, &book_id)
        .await
        .map_err(CommandError::from)?;
    Ok(IndexProgress {
        book_id,
        index_status,
        chunk_count,
    })
}

#[tauri::command]
pub async fn ask_book_question(
    state: State<'_, AppState>,
    input: AskQuestionInput,
) -> Result<RAGResponse, CommandError> {
    ask_question(&state.pool, &state.paths, input)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn get_ai_messages(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Vec<AiMessage>, CommandError> {
    list_chat_history(&state.pool, &book_id)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn ask_library_question(
    state: State<'_, AppState>,
    input: AskLibraryQuestionInput,
) -> Result<RAGResponse, CommandError> {
    run_library_question(&state.pool, &state.paths, input)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn get_library_ai_messages(
    state: State<'_, AppState>,
) -> Result<Vec<LibraryAiMessage>, CommandError> {
    list_library_chat_history(&state.pool)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn get_searchable_book_count(state: State<'_, AppState>) -> Result<i64, CommandError> {
    count_searchable_books(&state.pool)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn generate_book_summary(
    state: State<'_, AppState>,
    input: GenerateSummaryInput,
) -> Result<Summary, CommandError> {
    generate_summary(&state.pool, input)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn get_book_summaries(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Vec<Summary>, CommandError> {
    list_summaries(&state.pool, &book_id)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn generate_book_mindmap(
    state: State<'_, AppState>,
    input: GenerateMindmapInput,
) -> Result<Mindmap, CommandError> {
    generate_mindmap(&state.pool, input)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn get_book_mindmap(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Option<Mindmap>, CommandError> {
    fetch_book_mindmap(&state.pool, &book_id)
        .await
        .map_err(CommandError::from)
}
