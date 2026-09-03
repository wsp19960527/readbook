//! 批量导入与文件夹监控命令。

use crate::error::CommandError;
use crate::models::{FolderWatchSettings, ImportFolderInput, ImportFolderResult};
use crate::services::{
    folder_import_service, folder_watch_service,
};
use tauri::State;
use tauri_plugin_dialog::DialogExt;

use super::AppState;

/// 扫描指定目录并导入 EPUB/PDF/TXT（按路径去重）。
#[tauri::command]
pub async fn import_folder(
    state: State<'_, AppState>,
    input: ImportFolderInput,
) -> Result<ImportFolderResult, CommandError> {
    folder_import_service::import_folder(
        &state.pool,
        &state.paths,
        &input.path,
        input.recursive.unwrap_or(true),
    )
    .await
    .map_err(Into::into)
}

/// 弹出文件夹选择框并导入。
#[tauri::command]
pub async fn pick_and_import_folder(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<ImportFolderResult>, CommandError> {
    let picked = app.dialog().file().blocking_pick_folder();
    let Some(picked) = picked else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|e| CommandError {
        code: "INVALID_PATH".into(),
        message: e.to_string(),
    })?;
    let result = folder_import_service::import_folder(
        &state.pool,
        &state.paths,
        &path.to_string_lossy(),
        true,
    )
    .await?;
    Ok(Some(result))
}

/// 读取文件夹监控配置。
#[tauri::command]
pub async fn get_folder_watch_settings(
    state: State<'_, AppState>,
) -> Result<FolderWatchSettings, CommandError> {
    crate::db::load_folder_watch_settings(&state.pool)
        .await
        .map_err(Into::into)
}

/// 保存监控配置并启动/停止 `notify` 监听（应用运行期间生效）。
#[tauri::command]
pub async fn set_folder_watch_settings(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    settings: FolderWatchSettings,
) -> Result<FolderWatchSettings, CommandError> {
    folder_watch_service::configure_folder_watch(
        app,
        &state.folder_watch,
        &state.pool,
        &state.paths,
        settings,
    )
    .await
    .map_err(Into::into)
}

/// 仅选择监控目录路径（不立即导入）。
#[tauri::command]
pub async fn pick_watch_folder(
    app: tauri::AppHandle,
) -> Result<Option<String>, CommandError> {
    let picked = app.dialog().file().blocking_pick_folder();
    let Some(picked) = picked else {
        return Ok(None);
    };
    let path = picked.into_path().map_err(|e| CommandError {
        code: "INVALID_PATH".into(),
        message: e.to_string(),
    })?;
    Ok(Some(path.to_string_lossy().to_string()))
}

/// 手动触发一次监控目录扫描（设置页「立即扫描」）。
#[tauri::command]
pub async fn scan_watched_folder_now(
    state: State<'_, AppState>,
) -> Result<Option<ImportFolderResult>, CommandError> {
    let settings = crate::db::load_folder_watch_settings(&state.pool).await?;
    let Some(path) = settings.path.filter(|p| !p.trim().is_empty()) else {
        return Ok(None);
    };
    let result = folder_import_service::import_folder(
        &state.pool,
        &state.paths,
        &path,
        settings.recursive,
    )
    .await?;
    Ok(Some(result))
}
