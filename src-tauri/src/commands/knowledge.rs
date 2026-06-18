use crate::error::CommandError;
use crate::models::{GetKnowledgeFilter, KnowledgeItem};
use crate::services::knowledge_service;
use tauri::State;

use super::AppState;

#[tauri::command]
pub async fn get_knowledge_items(
    state: State<'_, AppState>,
    filter: GetKnowledgeFilter,
) -> Result<Vec<KnowledgeItem>, CommandError> {
    knowledge_service::list_knowledge_items(&state.pool, filter)
        .await
        .map_err(Into::into)
}
