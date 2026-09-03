//! 阅读时长统计与日历热力图数据。

use crate::error::CommandError;
use crate::models::{
    GetReadingStatsFilter, ReadingStats, RecordReadingTimeInput,
};
use crate::services::stats_service;
use tauri::State;

use super::AppState;

/// 记录一段阅读时长（前端阅读器打开期间定时上报）。
#[tauri::command]
pub async fn record_reading_time(
    state: State<'_, AppState>,
    input: RecordReadingTimeInput,
) -> Result<(), CommandError> {
    stats_service::record_reading_time(&state.pool, input)
        .await
        .map_err(Into::into)
}

/// 聚合今日/本周/连续天数/按书统计与日历数据。
#[tauri::command]
pub async fn get_reading_stats(
    state: State<'_, AppState>,
    filter: GetReadingStatsFilter,
) -> Result<ReadingStats, CommandError> {
    stats_service::get_reading_stats(&state.pool, filter)
        .await
        .map_err(Into::into)
}
