//! SM-2 间隔重复复习卡片。

use crate::error::CommandError;
use crate::models::{
    GenerateReviewCardsInput, GetReviewCardsFilter, ReviewCardWithBook, ReviewQueueSummary,
    SubmitReviewInput,
};
use crate::services::review_service;
use tauri::State;

use super::AppState;

/// 从标注/摘要自动生成复习卡片。
#[tauri::command]
pub async fn generate_review_cards(
    state: State<'_, AppState>,
    input: GenerateReviewCardsInput,
) -> Result<i64, CommandError> {
    review_service::generate_review_cards(&state.pool, input)
        .await
        .map_err(Into::into)
}

/// 获取复习卡片列表（可仅到期卡片）。
#[tauri::command]
pub async fn get_review_cards(
    state: State<'_, AppState>,
    filter: GetReviewCardsFilter,
) -> Result<Vec<ReviewCardWithBook>, CommandError> {
    review_service::get_review_cards(&state.pool, filter)
        .await
        .map_err(Into::into)
}

/// 复习队列概览：到期数 / 总数。
#[tauri::command]
pub async fn get_review_queue_summary(
    state: State<'_, AppState>,
) -> Result<ReviewQueueSummary, CommandError> {
    review_service::get_review_queue_summary(&state.pool)
        .await
        .map_err(Into::into)
}

/// 提交一次复习评分（0–5），更新 SM-2 下次复习时间。
#[tauri::command]
pub async fn submit_review(
    state: State<'_, AppState>,
    input: SubmitReviewInput,
) -> Result<ReviewCardWithBook, CommandError> {
    review_service::submit_review(&state.pool, input)
        .await
        .map_err(Into::into)
}
