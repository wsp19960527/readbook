use crate::error::CommandError;
use crate::models::{
    GetReadingStatsFilter, ReadingStats, RecordReadingTimeInput,
};
use crate::services::stats_service;
use tauri::State;

use super::AppState;

#[tauri::command]
pub async fn record_reading_time(
    state: State<'_, AppState>,
    input: RecordReadingTimeInput,
) -> Result<(), CommandError> {
    stats_service::record_reading_time(&state.pool, input)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_reading_stats(
    state: State<'_, AppState>,
    filter: GetReadingStatsFilter,
) -> Result<ReadingStats, CommandError> {
    stats_service::get_reading_stats(&state.pool, filter)
        .await
        .map_err(Into::into)
}
