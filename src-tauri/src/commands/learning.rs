//! 学习规划与提醒相关的 Tauri 命令。
//!
//! 本模块只做「参数接收 → 调用 service → 错误转换」，业务逻辑在
//! `learning_plan_service` / `reminder_service` / `user_profile_service`。

use crate::error::CommandError;
use crate::models::{
    CreateLearningGoalInput, LearningGoalWithProgress, PlanItem, PlanItemWithBook,
    ReminderCheckResult, ReminderSettings, UpdatePlanItemInput, UserReadingProfile,
};
use crate::services::{
    learning_plan_service, reminder_service, user_profile_service,
};
use tauri::State;

use super::AppState;

/// 创建学习目标；默认会调用 LLM 生成计划任务项。
#[tauri::command]
pub async fn create_learning_goal(
    state: State<'_, AppState>,
    input: CreateLearningGoalInput,
) -> Result<LearningGoalWithProgress, CommandError> {
    learning_plan_service::create_learning_goal(&state.pool, input)
        .await
        .map_err(Into::into)
}

/// 删除旧计划任务并重新用 AI 生成。
#[tauri::command]
pub async fn regenerate_learning_plan(
    state: State<'_, AppState>,
    goal_id: String,
) -> Result<LearningGoalWithProgress, CommandError> {
    learning_plan_service::regenerate_learning_plan(&state.pool, &goal_id)
        .await
        .map_err(Into::into)
}

/// 列出所有学习目标及本周期进度统计。
#[tauri::command]
pub async fn get_learning_goals(
    state: State<'_, AppState>,
) -> Result<Vec<LearningGoalWithProgress>, CommandError> {
    learning_plan_service::list_goals_with_progress(&state.pool)
        .await
        .map_err(Into::into)
}

/// 获取某目标下的计划任务（含关联书名）。
#[tauri::command]
pub async fn get_plan_items(
    state: State<'_, AppState>,
    goal_id: String,
) -> Result<Vec<PlanItemWithBook>, CommandError> {
    learning_plan_service::list_plan_items_with_books(&state.pool, &goal_id)
        .await
        .map_err(Into::into)
}

/// 更新计划任务状态（如勾选完成）。
#[tauri::command]
pub async fn update_plan_item(
    state: State<'_, AppState>,
    input: UpdatePlanItemInput,
) -> Result<PlanItem, CommandError> {
    learning_plan_service::update_plan_item(&state.pool, input)
        .await
        .map_err(Into::into)
}

/// 删除学习目标及其全部计划任务。
#[tauri::command]
pub async fn delete_learning_goal(
    state: State<'_, AppState>,
    goal_id: String,
) -> Result<(), CommandError> {
    learning_plan_service::delete_goal(&state.pool, &goal_id)
        .await
        .map_err(Into::into)
}

/// 聚合阅读时长、目标、在读书籍等，供 RAG 画像与 UI 展示。
#[tauri::command]
pub async fn get_user_reading_profile(
    state: State<'_, AppState>,
) -> Result<UserReadingProfile, CommandError> {
    user_profile_service::get_reading_profile(&state.pool)
        .await
        .map_err(Into::into)
}

/// 读取学习提醒配置（时间、提醒项开关）。
#[tauri::command]
pub async fn get_reminder_settings(
    state: State<'_, AppState>,
) -> Result<ReminderSettings, CommandError> {
    reminder_service::get_reminder_settings(&state.pool)
        .await
        .map_err(Into::into)
}

/// 保存学习提醒配置。
#[tauri::command]
pub async fn update_reminder_settings(
    state: State<'_, AppState>,
    settings: ReminderSettings,
) -> Result<ReminderSettings, CommandError> {
    reminder_service::update_reminder_settings(&state.pool, settings)
        .await
        .map_err(Into::into)
}

/// 检查当前是否应推送提醒（阅读/复习/计划落后）。
#[tauri::command]
pub async fn check_due_reminders(
    state: State<'_, AppState>,
) -> Result<ReminderCheckResult, CommandError> {
    reminder_service::check_due_reminders(&state.pool)
        .await
        .map_err(Into::into)
}
