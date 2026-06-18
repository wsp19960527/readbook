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
use storage::DataPaths;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let paths = DataPaths::init().map_err(|e| e.to_string())?;
            let db_path = paths
                .db_path
                .to_str()
                .ok_or("invalid db path")?
                .to_string();
            let pool = tauri::async_runtime::block_on(init_pool(&db_path))
                .map_err(|e| e.to_string())?;
            app.manage(AppState { pool, paths });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::pick_and_import_books,
            commands::import_books,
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
            commands::get_book_summaries,
            commands::get_knowledge_items,
            commands::generate_book_mindmap,
            commands::get_book_mindmap,
            commands::record_reading_time,
            commands::get_reading_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
