mod commands;
mod db;
mod error;
mod models;
mod parser;
mod rag;
mod search;
mod services;
mod storage;

use commands::AppState;
use db::init_pool;
use services::folder_watch_service::{self, FolderWatchHandle};
use storage::DataPaths;
use tauri::Manager;

/// Tauri 应用入口：初始化插件、数据库、文件夹监控，并注册全部 IPC 命令。
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // 1. 创建 ~/.readbook 目录结构
            let paths = DataPaths::init().map_err(|e| e.to_string())?;
            let db_path = paths
                .db_path
                .to_str()
                .ok_or("invalid db path")?
                .to_string();
            // 2. 打开 SQLite 并执行 migration（自动建表）
            let pool = tauri::async_runtime::block_on(init_pool(&db_path))
                .map_err(|e| e.to_string())?;
            let watch_settings = tauri::async_runtime::block_on(db::load_folder_watch_settings(&pool))
                .unwrap_or_default();
            let folder_watch = FolderWatchHandle::new(watch_settings);
            let app_handle = app.handle().clone();
            // 3. 若已配置监控目录，启动 notify 监听
            tauri::async_runtime::block_on(folder_watch_service::bootstrap_folder_watch(
                app_handle,
                &folder_watch,
                &pool,
                &paths,
            ))
            .map_err(|e| e.to_string())?;
            // 4. 注入全局状态，供各 command 通过 State<AppState> 访问
            app.manage(AppState {
                pool,
                paths,
                folder_watch,
            });
            Ok(())
        })
        // 注册全部 IPC 命令；名称与前端 invoke("xxx") 一一对应
        .invoke_handler(tauri::generate_handler![
            commands::pick_and_import_books,
            commands::import_books,
            commands::pick_and_import_folder,
            commands::import_folder,
            commands::get_folder_watch_settings,
            commands::set_folder_watch_settings,
            commands::pick_watch_folder,
            commands::scan_watched_folder_now,
            commands::get_books,
            commands::get_tags,
            commands::add_tag,
            commands::remove_tag,
            commands::delete_book,
            commands::get_book,
            commands::get_chapters,
            commands::get_chapter_content,
            commands::get_reader_state,
            commands::save_reading_progress,
            commands::create_annotation,
            commands::get_annotations,
            commands::delete_annotation,
            commands::update_annotation,
            commands::search_in_book,
            commands::lookup_word,
            commands::create_note,
            commands::update_note,
            commands::delete_note,
            commands::get_notes,
            commands::link_notes,
            commands::unlink_notes,
            commands::get_note_graph,
            commands::export_notes_markdown,
            commands::rebuild_book_content,
            commands::export_annotations_markdown,
            commands::read_book_file,
            commands::get_settings,
            commands::update_settings,
            commands::get_data_dir,
            commands::index_book,
            commands::get_index_status,
            commands::ask_book_question,
            commands::get_ai_messages,
            commands::generate_book_summary,
            commands::record_reading_passage,
            commands::get_reading_passages,
            commands::get_book_summaries,
            commands::get_knowledge_items,
            commands::export_knowledge,
            commands::create_learning_goal,
            commands::regenerate_learning_plan,
            commands::get_learning_goals,
            commands::get_plan_items,
            commands::update_plan_item,
            commands::delete_learning_goal,
            commands::get_user_reading_profile,
            commands::get_reminder_settings,
            commands::update_reminder_settings,
            commands::check_due_reminders,
            commands::generate_book_mindmap,
            commands::get_book_mindmap,
            commands::record_reading_time,
            commands::get_reading_stats,
            commands::generate_review_cards,
            commands::get_review_cards,
            commands::get_review_queue_summary,
            commands::submit_review,
            commands::ask_library_question,
            commands::get_library_ai_messages,
            commands::get_searchable_book_count,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
