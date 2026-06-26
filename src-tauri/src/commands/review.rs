use crate::error::CommandError;
use crate::models::{
    GenerateReviewCardsInput, GetReviewCardsFilter, ReviewCardWithBook, ReviewQueueSummary,
    SubmitReviewInput,
};
use crate::services::review_service;
use tauri::State;

use super::AppState;

#[tauri::command]
pub async fn generate_review_cards(
    state: State<'_, AppState>,
    input: GenerateReviewCardsInput,
) -> Result<i64, CommandError> {
    review_service::generate_review_cards(&state.pool, input)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_review_cards(
    state: State<'_, AppState>,
    filter: GetReviewCardsFilter,
) -> Result<Vec<ReviewCardWithBook>, CommandError> {
    review_service::get_review_cards(&state.pool, filter)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_review_queue_summary(
    state: State<'_, AppState>,
) -> Result<ReviewQueueSummary, CommandError> {
    review_service::get_review_queue_summary(&state.pool)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn submit_review(
    state: State<'_, AppState>,
    input: SubmitReviewInput,
) -> Result<ReviewCardWithBook, CommandError> {
    review_service::submit_review(&state.pool, input)
        .await
        .map_err(Into::into)
}
