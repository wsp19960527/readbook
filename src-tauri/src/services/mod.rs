//! 业务逻辑层：各 domain 的 service 实现，供 `commands/` 调用。

pub mod llm_api;
pub mod ai_service;
pub mod book_service;
pub mod content_service;
pub mod dictionary_service;
pub mod export_service;
pub mod index_pipeline;
pub mod knowledge_service;
pub mod mindmap_service;
pub mod note_graph_service;
pub mod note_service;
pub mod rag_service;
pub mod reader_service;
pub mod summary_service;
pub mod review_service;
pub mod sm2;
pub mod folder_import_service;
pub mod folder_watch_service;
pub mod learning_plan_service;
pub mod user_profile_service;
pub mod reminder_service;
pub mod stats_service;
pub mod tag_service;

pub mod reading_summary_service;
