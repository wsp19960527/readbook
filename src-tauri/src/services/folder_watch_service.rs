//! 文件夹监控：notify 监听配置目录，新书自动导入并向前端 emit 事件。

use crate::db;
use crate::error::{AppError, AppResult};
use crate::models::FolderWatchSettings;
use crate::services::folder_import_service::{canonical_import_key, is_supported_book_file};
use crate::storage::DataPaths;
use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use sqlx::SqlitePool;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Clone)]
pub struct FolderWatchHandle {
    inner: Arc<Mutex<FolderWatchState>>,
}

struct FolderWatchState {
    watcher: Option<RecommendedWatcher>,
    settings: FolderWatchSettings,
}

impl FolderWatchHandle {
    pub fn new(settings: FolderWatchSettings) -> Self {
        Self {
            inner: Arc::new(Mutex::new(FolderWatchState {
                watcher: None,
                settings,
            })),
        }
    }

    pub fn current_settings(&self) -> FolderWatchSettings {
        self.inner
            .lock()
            .map(|state| state.settings.clone())
            .unwrap_or_default()
    }

    pub fn apply_settings(
        &self,
        app: AppHandle,
        pool: SqlitePool,
        paths: &DataPaths,
        settings: FolderWatchSettings,
    ) -> AppResult<FolderWatchSettings> {
        let mut state = self
            .inner
            .lock()
            .map_err(|_| AppError::Other("watch lock poisoned".into()))?;

        state.watcher = None;
        state.settings = settings.clone();

        if settings.enabled {
            if let Some(folder) = settings.path.as_deref().filter(|p| !p.trim().is_empty()) {
                let folder_path = PathBuf::from(folder);
                if !folder_path.is_dir() {
                    return Err(AppError::IoError(format!(
                        "监控目录不存在: {folder}"
                    )));
                }

                let app_handle = app.clone();
                let pool_clone = pool.clone();
                let paths_clone = paths.clone();

                let mut watcher = RecommendedWatcher::new(
                    move |event| {
                        if let Ok(event) = event {
                            handle_watch_event(&app_handle, &pool_clone, &paths_clone, event);
                        }
                    },
                    Config::default(),
                )
                .map_err(|e| AppError::Other(format!("watch init failed: {e}")))?;

                watcher
                    .watch(
                        &folder_path,
                        if settings.recursive {
                            RecursiveMode::Recursive
                        } else {
                            RecursiveMode::NonRecursive
                        },
                    )
                    .map_err(|e| AppError::Other(format!("watch folder failed: {e}")))?;

                state.watcher = Some(watcher);
            }
        }

        Ok(state.settings.clone())
    }
}

fn handle_watch_event(
    app: &AppHandle,
    pool: &SqlitePool,
    paths: &DataPaths,
    event: notify::Event,
) {
    let relevant = matches!(
        event.kind,
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Any
    );
    if !relevant {
        return;
    }

    let mut candidates = HashSet::new();
    for path in event.paths {
        if path.is_file() && is_supported_book_file(&path) {
            candidates.insert(path);
        }
    }
    if candidates.is_empty() {
        return;
    }

    let app = app.clone();
    let pool = pool.clone();
    let paths = paths.clone();

    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(800)).await;
        for path in candidates {
            let key = canonical_import_key(&path);
            if db::find_book_by_source_import_path(&pool, &key)
                .await
                .ok()
                .flatten()
                .is_some()
            {
                continue;
            }

            let path_str = path.to_string_lossy().to_string();
            let result = crate::services::book_service::import_book(&pool, &paths, &path_str).await;
            if result.success {
                let _ = app.emit("books-imported", vec![result]);
            }
        }
    });
}

pub async fn configure_folder_watch(
    app: AppHandle,
    handle: &FolderWatchHandle,
    pool: &SqlitePool,
    paths: &DataPaths,
    settings: FolderWatchSettings,
) -> AppResult<FolderWatchSettings> {
    if settings.enabled && settings.path.as_deref().unwrap_or("").trim().is_empty() {
        return Err(AppError::Other("请先选择要监控的文件夹".into()));
    }

    let applied = handle.apply_settings(app, pool.clone(), paths, settings)?;
    db::save_folder_watch_settings(pool, &applied).await?;
    Ok(applied)
}

pub async fn bootstrap_folder_watch(
    app: AppHandle,
    handle: &FolderWatchHandle,
    pool: &SqlitePool,
    paths: &DataPaths,
) -> AppResult<()> {
    let settings = db::load_folder_watch_settings(pool).await?;
    if settings.enabled {
        let _ = handle.apply_settings(app, pool.clone(), paths, settings)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_watch_settings_are_disabled() {
        let settings = FolderWatchSettings {
            enabled: false,
            path: None,
            recursive: true,
        };
        assert!(!settings.enabled);
    }
}
