//! Tauri 命令层：前端 `invoke` 与 Rust 后端的唯一入口。
//!
//! 按业务拆分子模块，每个 `#[tauri::command]` 函数名即前端调用的命令名。
//! 复杂逻辑放在 `services/`，数据库访问放在 `db/`。

mod ai;
mod import;
mod knowledge;
mod learning;
mod notes;
mod reader;
mod review;
mod stats;

use crate::db;
use crate::error::CommandError;
use crate::models::{AppSettings, BookImportResult, AddBookTagInput, GetBooksFilter, RemoveBookTagInput};
use crate::services::book_service::{delete_book as remove_book, import_book};
use crate::services::tag_service::{add_book_tag, list_books_with_tags, list_tags, remove_book_tag};
use crate::services::folder_watch_service::FolderWatchHandle;
use crate::storage::DataPaths;
use sqlx::SqlitePool;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

/// 应用全局状态，通过 Tauri `State` 注入到每个命令 handler。
pub struct AppState {
    /// SQLite 连接池（`~/.readbook/data/readbook.db`）
    pub pool: SqlitePool,
    /// 用户数据目录：书库文件、数据库、向量索引
    pub paths: DataPaths,
    /// 文件夹监控句柄（notify 监听，应用运行期间有效）
    pub folder_watch: FolderWatchHandle,
}

// —— 书架：导入、标签、删除 ——

#[tauri::command]
pub async fn pick_and_import_books(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<BookImportResult>, CommandError> {
    let paths = app
        .dialog()
        .file()
        .add_filter("Books", &["epub", "pdf", "txt"])
        .blocking_pick_files();

    let Some(selected) = paths else {
        return Ok(vec![]);
    };

    let mut results = Vec::new();
    for file in selected {
        if let Ok(path) = file.into_path() {
            let path_str = path.to_string_lossy().to_string();
            results.push(import_book(&state.pool, &state.paths, &path_str).await);
        }
    }
    Ok(results)
}

/// 按路径列表导入书籍（不弹文件选择框）。
#[tauri::command]
pub async fn import_books(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<Vec<BookImportResult>, CommandError> {
    let mut results = Vec::with_capacity(paths.len());
    for path in paths {
        results.push(import_book(&state.pool, &state.paths, &path).await);
    }
    Ok(results)
}

// —— 书架列表与标签 ——

#[tauri::command]
pub async fn get_books(
    state: State<'_, AppState>,
    filter: Option<GetBooksFilter>,
) -> Result<Vec<crate::models::BookWithTags>, CommandError> {
    list_books_with_tags(&state.pool, filter.unwrap_or_default())
        .await
        .map_err(Into::into)
}

#[tauri::command]
pub async fn get_tags(state: State<'_, AppState>) -> Result<Vec<crate::models::Tag>, CommandError> {
    list_tags(&state.pool).await.map_err(Into::into)
}

#[tauri::command]
pub async fn add_tag(
    state: State<'_, AppState>,
    input: AddBookTagInput,
) -> Result<crate::models::Tag, CommandError> {
    add_book_tag(&state.pool, input).await.map_err(Into::into)
}

#[tauri::command]
pub async fn remove_tag(
    state: State<'_, AppState>,
    input: RemoveBookTagInput,
) -> Result<(), CommandError> {
    remove_book_tag(&state.pool, input).await.map_err(Into::into)
}

#[tauri::command]
pub async fn delete_book(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<(), CommandError> {
    remove_book(&state.pool, &state.paths, &book_id)
        .await
        .map_err(Into::into)
}

// —— 应用设置 ——

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, CommandError> {
    db::load_settings(&state.pool).await.map_err(Into::into)
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, CommandError> {
    let mut settings = settings;
    settings.llm_provider = crate::services::llm_api::infer_llm_provider(&settings.llm_base_url)
        .to_string();
    if let Some(msg) = crate::services::llm_api::validate_llm_settings(&settings) {
        return Err(CommandError {
            code: "INVALID_API_CONFIG".into(),
            message: msg,
        });
    }
    db::save_settings(&state.pool, &settings).await?;
    Ok(settings)
}

/// 返回用户数据根目录（设置页展示用）。
#[tauri::command]
pub async fn get_data_dir(state: State<'_, AppState>) -> Result<String, CommandError> {
    Ok(state.paths.root.to_string_lossy().to_string())
}

// 子模块命令 re-export，供 lib.rs 的 invoke_handler 注册
pub use ai::*;
pub use import::*;
pub use knowledge::*;
pub use learning::*;
pub use notes::*;
pub use reader::*;
pub use review::*;
pub use stats::*;
