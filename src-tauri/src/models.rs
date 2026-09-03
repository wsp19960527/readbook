//! 共享数据模型：与 SQLite 表、前端 JSON 对应的 struct 定义。

use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Book {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub publisher: Option<String>,
    pub isbn: Option<String>,
    pub language: Option<String>,
    pub format: String,
    pub file_path: String,
    pub source_import_path: Option<String>,
    pub cover_path: Option<String>,
    pub page_count: Option<i64>,
    pub progress: f64,
    pub current_anchor: Option<String>,
    pub index_status: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookWithTags {
    #[serde(flatten)]
    pub book: Book,
    pub tags: Vec<Tag>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GetBooksFilter {
    pub tag_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddBookTagInput {
    pub book_id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoveBookTagInput {
    pub book_id: String,
    pub tag_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Chapter {
    pub id: String,
    pub book_id: String,
    pub title: String,
    pub chapter_index: i64,
    pub anchor_start: Option<String>,
    pub text_cache_path: String,
    pub html_cache_path: Option<String>,
    pub word_count: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterContent {
    pub chapter: Chapter,
    pub html: Option<String>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Annotation {
    pub id: String,
    pub book_id: String,
    pub chapter_id: Option<String>,
    pub anchor_type: String,
    pub anchor_value: String,
    pub color: String,
    pub mark_type: String,
    pub selected_text: String,
    pub note_text: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAnnotationInput {
    pub book_id: String,
    pub chapter_id: Option<String>,
    pub anchor_type: String,
    pub anchor_value: String,
    pub color: String,
    #[serde(default = "default_mark_type")]
    pub mark_type: String,
    pub selected_text: String,
    pub note_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAnnotationInput {
    pub id: String,
    pub note_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadingProgressInput {
    pub book_id: String,
    pub chapter_id: Option<String>,
    pub progress: f64,
    pub cfi: Option<String>,
    pub page_index: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub chapter_id: String,
    pub chapter_title: String,
    pub snippet: String,
    pub match_offset: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchOptions {
    #[serde(default = "default_true")]
    pub case_insensitive: bool,
    #[serde(default)]
    pub whole_word: bool,
    #[serde(default = "default_search_limit")]
    pub limit: usize,
}

fn default_true() -> bool {
    true
}

fn default_search_limit() -> usize {
    50
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            case_insensitive: true,
            whole_word: false,
            limit: 50,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DictResult {
    pub word: String,
    pub phonetic: Option<String>,
    pub definitions: Vec<String>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Note {
    pub id: String,
    pub book_id: Option<String>,
    pub anchor: Option<String>,
    pub title: String,
    pub content_json: String,
    pub content_md: String,
    pub is_card: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateNoteInput {
    pub book_id: Option<String>,
    pub anchor: Option<String>,
    pub title: Option<String>,
    pub content_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateNoteInput {
    pub id: String,
    pub title: Option<String>,
    pub content_json: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GetNotesFilter {
    pub book_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeItem {
    pub id: String,
    /// `note` | `annotation`
    pub kind: String,
    pub book_id: Option<String>,
    pub book_title: Option<String>,
    pub title: String,
    pub preview: String,
    pub anchor: Option<String>,
    pub mark_type: Option<String>,
    pub color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GetKnowledgeFilter {
    pub book_id: Option<String>,
    pub tag_id: Option<String>,
    /// `note` | `annotation`
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportKnowledgeInput {
    #[serde(default)]
    pub filter: GetKnowledgeFilter,
    /// `markdown` | `obsidian` | `csv`
    pub format: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExportKnowledgeResult {
    pub path: String,
    pub file_count: usize,
    pub item_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FolderWatchSettings {
    pub enabled: bool,
    pub path: Option<String>,
    #[serde(default = "default_true")]
    pub recursive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportFolderInput {
    pub path: String,
    pub recursive: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportFolderResult {
    pub scanned: usize,
    pub imported: usize,
    pub skipped: usize,
    pub results: Vec<BookImportResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct NoteLink {
    pub id: String,
    pub source_id: String,
    pub target_id: String,
    pub link_type: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkNotesInput {
    pub source_id: String,
    pub target_id: String,
    pub link_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GetNoteGraphFilter {
    pub book_id: Option<String>,
    pub center_id: Option<String>,
    pub depth: Option<i64>,
    pub include_annotations: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub label: String,
    pub node_type: String,
    pub book_id: Option<String>,
    pub book_title: Option<String>,
    pub preview: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub id: String,
    pub source: String,
    pub target: String,
    pub edge_type: String,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphData {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BookImportResult {
    pub success: bool,
    pub book: Option<Book>,
    pub path: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSettings {
    pub llm_provider: String,
    pub llm_base_url: String,
    pub llm_model: String,
    pub llm_api_key: String,
    pub llm_max_tokens: i64,
    pub llm_temperature: f64,
    pub embed_provider: String,
    pub embed_base_url: String,
    pub embed_model: String,
    pub embed_dim: i64,
}

impl AppSettings {
    pub fn defaults() -> Self {
        Self {
            llm_provider: "openai_compatible".to_string(),
            llm_base_url: String::new(),
            llm_model: String::new(),
            llm_api_key: String::new(),
            llm_max_tokens: 2048,
            llm_temperature: 0.3,
            embed_provider: "ollama".to_string(),
            embed_base_url: "http://127.0.0.1:11434".to_string(),
            embed_model: "nomic-embed-text".to_string(),
            embed_dim: 768,
        }
    }
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ChunkRecord {
    pub id: String,
    pub book_id: String,
    pub chapter_id: String,
    pub chunk_index: i64,
    pub anchor: Option<String>,
    pub text_preview: String,
    pub token_count: i64,
    pub vector_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Summary {
    pub id: String,
    pub book_id: String,
    pub chapter_id: Option<String>,
    pub summary_type: String,
    pub content: String,
    pub token_count: i64,
    pub model: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MindmapNode {
    pub title: String,
    #[serde(default)]
    pub children: Vec<MindmapNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Mindmap {
    pub id: String,
    pub book_id: String,
    pub content_json: String,
    pub model: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateMindmapInput {
    pub book_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AiMessage {
    pub id: String,
    pub book_id: String,
    pub role: String,
    pub content: String,
    pub citations_json: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AskQuestionInput {
    pub book_id: String,
    pub query: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AskLibraryQuestionInput {
    pub query: String,
    pub book_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Citation {
    pub index: usize,
    pub book_id: String,
    pub book_title: Option<String>,
    pub chapter_id: String,
    pub chapter_title: String,
    pub text_preview: String,
    pub anchor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LibraryAiMessage {
    pub id: String,
    pub role: String,
    pub content: String,
    pub citations_json: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RAGResponse {
    pub answer: String,
    pub citations: Vec<Citation>,
    pub degraded: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateSummaryInput {
    pub book_id: String,
    pub summary_type: String,
    pub chapter_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexProgress {
    pub book_id: String,
    pub index_status: String,
    pub chunk_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ReadingSession {
    pub id: String,
    pub book_id: String,
    pub day: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_seconds: i64,
    pub pages_read: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordReadingTimeInput {
    pub book_id: String,
    pub duration_seconds: i64,
    /// Local calendar date `YYYY-MM-DD` from the client.
    pub local_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GetReadingStatsFilter {
    pub days: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyReadingStat {
    pub date: String,
    pub seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookReadingStat {
    pub book_id: String,
    pub title: String,
    pub seconds: i64,
    pub progress: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadingStats {
    pub total_seconds: i64,
    pub today_seconds: i64,
    pub week_seconds: i64,
    pub streak_days: i64,
    pub daily: Vec<DailyReadingStat>,
    pub by_book: Vec<BookReadingStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ReviewCard {
    pub id: String,
    pub book_id: String,
    pub source_type: String,
    pub source_id: Option<String>,
    pub source_anchor: Option<String>,
    pub front: String,
    pub back: String,
    pub ease_factor: f64,
    pub interval_days: i64,
    pub repetitions: i64,
    pub next_review: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewCardWithBook {
    #[serde(flatten)]
    pub card: ReviewCard,
    pub book_title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GenerateReviewCardsInput {
    pub book_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GetReviewCardsFilter {
    pub due_only: Option<bool>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitReviewInput {
    pub card_id: String,
    /// SM-2 quality rating 0-5.
    pub quality: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewQueueSummary {
    pub due_count: i64,
    pub total_count: i64,
}

/// `daily` | `weekly` | `monthly` | `yearly`
pub type PlanCadence = String;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LearningGoal {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub target_date: Option<String>,
    pub cadence: String,
    pub daily_minutes: i64,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct PlanItem {
    pub id: String,
    pub goal_id: String,
    pub book_id: Option<String>,
    pub external_book_title: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub phase: Option<String>,
    pub target_minutes: i64,
    pub due_date: Option<String>,
    pub sort_order: i64,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateLearningGoalInput {
    pub title: String,
    pub description: Option<String>,
    pub target_date: Option<String>,
    pub cadence: Option<String>,
    pub daily_minutes: Option<i64>,
    pub generate_plan: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningGoalWithProgress {
    #[serde(flatten)]
    pub goal: LearningGoal,
    pub item_count: i64,
    pub done_count: i64,
    pub period_target_seconds: i64,
    pub period_actual_seconds: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanItemWithBook {
    #[serde(flatten)]
    pub item: PlanItem,
    pub book_title: Option<String>,
    pub book_progress: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePlanItemInput {
    pub item_id: String,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserMemory {
    pub id: String,
    pub memory_type: String,
    pub book_id: Option<String>,
    pub content: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserReadingProfile {
    pub recent_books: Vec<String>,
    pub completed_books: Vec<String>,
    pub active_goals: Vec<String>,
    pub memory_snippets: Vec<String>,
    pub total_reading_hours: f64,
    pub prompt_context: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReminderSettings {
    pub enabled: bool,
    /// HH:MM local time
    pub time: String,
    pub remind_reading: bool,
    pub remind_review: bool,
    pub remind_plan: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReminderCheckResult {
    pub should_notify: bool,
    pub title: String,
    pub body: String,
    pub route: String,
}

fn default_mark_type() -> String {
    "highlight".to_string()
}
