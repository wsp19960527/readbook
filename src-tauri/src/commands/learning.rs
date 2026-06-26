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

#[tauri::command]
pub async fn create_learning_goal(
    state: State<'_, AppState>,
    input: CreateLearningGoalInput,
) -> Result<LearningGoalWithProgress, CommandError> {
    learning_plan_service::create_learning_goal(&state.pool, input)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn regenerate_learning_plan(
    state: State<'_, AppState>,
    goal_id: String,
) -> Result<LearningGoalWithProgress, CommandError> {
    learning_plan_service::regenerate_learning_plan(&state.pool, &goal_id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_learning_goals(
    state: State<'_, AppState>,
) -> Result<Vec<LearningGoalWithProgress>, CommandError> {
    learning_plan_service::list_goals_with_progress(&state.pool)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_plan_items(
    state: State<'_, AppState>,
    goal_id: String,
) -> Result<Vec<PlanItemWithBook>, CommandError> {
    learning_plan_service::list_plan_items_with_books(&state.pool, &goal_id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn update_plan_item(
    state: State<'_, AppState>,
    input: UpdatePlanItemInput,
) -> Result<PlanItem, CommandError> {
    learning_plan_service::update_plan_item(&state.pool, input)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn delete_learning_goal(
    state: State<'_, AppState>,
    goal_id: String,
) -> Result<(), CommandError> {
    learning_plan_service::delete_goal(&state.pool, &goal_id)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_user_reading_profile(
    state: State<'_, AppState>,
) -> Result<UserReadingProfile, CommandError> {
    user_profile_service::get_reading_profile(&state.pool)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_reminder_settings(
    state: State<'_, AppState>,
) -> Result<ReminderSettings, CommandError> {
    reminder_service::get_reminder_settings(&state.pool)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn update_reminder_settings(
    state: State<'_, AppState>,
    settings: ReminderSettings,
) -> Result<ReminderSettings, CommandError> {
    reminder_service::update_reminder_settings(&state.pool, settings)
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn check_due_reminders(
    state: State<'_, AppState>,
) -> Result<ReminderCheckResult, CommandError> {
    reminder_service::check_due_reminders(&state.pool)
        .await
        .map_err(Into::into)
}
