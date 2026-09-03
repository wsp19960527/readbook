//! 知识库聚合视图与多格式导出。

use crate::error::CommandError;
use crate::models::{ExportKnowledgeInput, ExportKnowledgeResult, GetKnowledgeFilter, KnowledgeItem};
use crate::services::export_service::{self, ExportBundle};
use crate::services::knowledge_service;
use std::fs;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

use super::AppState;

/// 合并笔记与标注为统一列表（支持按书/标签/类型筛选）。
#[tauri::command]
pub async fn get_knowledge_items(
    state: State<'_, AppState>,
    filter: GetKnowledgeFilter,
) -> Result<Vec<KnowledgeItem>, CommandError> {
    knowledge_service::list_knowledge_items(&state.pool, filter)
        .await
        .map_err(Into::into)
}

/// 导出知识库：Markdown/CSV 单文件，或 Obsidian  vault 目录结构。
#[tauri::command]
pub async fn export_knowledge(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    input: ExportKnowledgeInput,
) -> Result<Option<ExportKnowledgeResult>, CommandError> {
    let data = knowledge_service::load_knowledge_export_data(&state.pool, input.filter).await?;
    let item_count = export_service::item_count(&data);
    let bundle = export_service::build_knowledge_export(&data, input.format.as_str());

    match bundle {
        ExportBundle::Single {
            content,
            default_name,
        } => {
            let filter_label = if input.format == "csv" {
                "CSV"
            } else {
                "Markdown"
            };
            let save_path = app
                .dialog()
                .file()
                .set_file_name(&default_name)
                .add_filter(filter_label, &[default_name.rsplit('.').next().unwrap_or("md")])
                .blocking_save_file();

            let Some(path) = save_path else {
                return Ok(None);
            };

            let path = path.into_path().map_err(|e| CommandError {
                code: "INVALID_PATH".into(),
                message: e.to_string(),
            })?;
            fs::write(&path, content).map_err(|e| CommandError {
                code: "WRITE_FAILED".into(),
                message: e.to_string(),
            })?;
            Ok(Some(ExportKnowledgeResult {
                path: path.to_string_lossy().to_string(),
                file_count: 1,
                item_count,
            }))
        }
        ExportBundle::Vault { folder_name, files } => {
            let picked = app.dialog().file().blocking_pick_folder();
            let Some(picked) = picked else {
                return Ok(None);
            };
            let base_path = picked.into_path().map_err(|e| CommandError {
                code: "INVALID_PATH".into(),
                message: e.to_string(),
            })?;
            let export_dir = base_path.join(&folder_name);
            fs::create_dir_all(&export_dir).map_err(|e| CommandError {
                code: "WRITE_FAILED".into(),
                message: e.to_string(),
            })?;

            for file in &files {
                let file_path = export_dir.join(&file.relative_path);
                if let Some(parent) = file_path.parent() {
                    fs::create_dir_all(parent).map_err(|e| CommandError {
                        code: "WRITE_FAILED".into(),
                        message: e.to_string(),
                    })?;
                }
                fs::write(&file_path, &file.content).map_err(|e| CommandError {
                    code: "WRITE_FAILED".into(),
                    message: e.to_string(),
                })?;
            }

            Ok(Some(ExportKnowledgeResult {
                path: export_dir.to_string_lossy().to_string(),
                file_count: files.len(),
                item_count,
            }))
        }
    }
}
