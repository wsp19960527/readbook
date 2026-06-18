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
            llm_provider: "dashscope_payg".to_string(),
            llm_base_url: "https://dashscope.aliyuncs.com/compatible-mode/v1".to_string(),
            llm_model: "qwen-plus".to_string(),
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Citation {
    pub index: usize,
    pub book_id: String,
    pub chapter_id: String,
    pub chapter_title: String,
    pub text_preview: String,
    pub anchor: Option<String>,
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

fn default_mark_type() -> String {
    "highlight".to_string()
}
