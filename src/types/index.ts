export interface Book {
  id: string;
  title: string;
  author?: string | null;
  publisher?: string | null;
  isbn?: string | null;
  language?: string | null;
  format: string;
  file_path: string;
  cover_path?: string | null;
  page_count?: number | null;
  progress: number;
  current_anchor?: string | null;
  index_status: string;
  status: string;
  created_at: string;
  updated_at: string;
  tags?: Tag[];
}

export interface Tag {
  id: string;
  name: string;
  color: string;
}

export interface GetBooksFilter {
  tag_id?: string | null;
}

export interface Chapter {
  id: string;
  book_id: string;
  title: string;
  chapter_index: number;
  anchor_start?: string | null;
  text_cache_path: string;
  html_cache_path?: string | null;
  word_count?: number | null;
}

export interface ChapterContent {
  chapter: Chapter;
  html?: string | null;
  text: string;
}

export interface Annotation {
  id: string;
  book_id: string;
  chapter_id?: string | null;
  anchor_type: string;
  anchor_value: string;
  color: string;
  mark_type: string;
  selected_text: string;
  note_text?: string | null;
  created_at: string;
  updated_at: string;
}

export interface CreateAnnotationInput {
  book_id: string;
  chapter_id?: string | null;
  anchor_type: string;
  anchor_value: string;
  color: string;
  mark_type: string;
  selected_text: string;
  note_text?: string | null;
}

export interface UpdateAnnotationInput {
  id: string;
  note_text?: string | null;
}

export type ReaderFlow = "paginated" | "scrolled";

export interface ReadingProgressInput {
  book_id: string;
  chapter_id?: string | null;
  progress: number;
  cfi?: string | null;
  page_index?: number | null;
}

export interface SearchHit {
  chapter_id: string;
  chapter_title: string;
  snippet: string;
  match_offset: number;
}

export interface SearchOptions {
  case_insensitive?: boolean;
  whole_word?: boolean;
  limit?: number;
}

export interface DictResult {
  word: string;
  phonetic?: string | null;
  definitions: string[];
  source: string;
}

export interface Note {
  id: string;
  book_id?: string | null;
  anchor?: string | null;
  title: string;
  content_json: string;
  content_md: string;
  is_card: number;
  created_at: string;
  updated_at: string;
}

export interface CreateNoteInput {
  book_id?: string | null;
  anchor?: string | null;
  title?: string | null;
  content_json: string;
}

export interface UpdateNoteInput {
  id: string;
  title?: string | null;
  content_json: string;
}

export interface GetNotesFilter {
  book_id?: string | null;
}

export type KnowledgeKind = "note" | "annotation";

export interface KnowledgeItem {
  id: string;
  kind: KnowledgeKind;
  book_id?: string | null;
  book_title?: string | null;
  title: string;
  preview: string;
  anchor?: string | null;
  mark_type?: string | null;
  color?: string | null;
  created_at: string;
  updated_at: string;
}

export interface GetKnowledgeFilter {
  book_id?: string | null;
  tag_id?: string | null;
  kind?: KnowledgeKind | null;
}

export type KnowledgeViewMode = "timeline" | "by-book";

export interface ReaderState {
  book: Book;
  chapters: Chapter[];
  initial_chapter_id?: string | null;
  initial_cfi?: string | null;
}

export interface BookImportResult {
  success: boolean;
  book?: Book | null;
  path: string;
  error?: string | null;
}

export interface AppSettings {
  llm_provider: string;
  llm_base_url: string;
  llm_model: string;
  llm_api_key: string;
  llm_max_tokens: number;
  llm_temperature: number;
  embed_provider: string;
  embed_base_url: string;
  embed_model: string;
  embed_dim: number;
}

export type Page =
  | { name: "bookshelf" }
  | { name: "knowledge" }
  | { name: "stats" }
  | { name: "settings" }
  | { name: "reader"; bookId: string };

export type ReaderTheme = "light" | "dark" | "sepia";

export interface Summary {
  id: string;
  book_id: string;
  chapter_id?: string | null;
  summary_type: string;
  content: string;
  token_count: number;
  model: string;
  created_at: string;
}

export interface AiMessage {
  id: string;
  book_id: string;
  role: string;
  content: string;
  citations_json?: string | null;
  created_at: string;
}

export interface Citation {
  index: number;
  book_id: string;
  chapter_id: string;
  chapter_title: string;
  text_preview: string;
  anchor?: string | null;
}

export interface RAGResponse {
  answer: string;
  citations: Citation[];
  degraded: boolean;
}

export interface AskQuestionInput {
  book_id: string;
  query: string;
}

export interface GenerateSummaryInput {
  book_id: string;
  summary_type: string;
  chapter_id?: string | null;
}

export interface MindmapTreeNode {
  title: string;
  children?: MindmapTreeNode[];
}

export interface Mindmap {
  id: string;
  book_id: string;
  content_json: string;
  model: string;
  created_at: string;
}

export interface GenerateMindmapInput {
  book_id: string;
}

export interface RecordReadingTimeInput {
  book_id: string;
  duration_seconds: number;
  local_date: string;
}

export interface GetReadingStatsFilter {
  days?: number | null;
}

export interface DailyReadingStat {
  date: string;
  seconds: number;
}

export interface BookReadingStat {
  book_id: string;
  title: string;
  seconds: number;
  progress: number;
}

export interface ReadingStats {
  total_seconds: number;
  today_seconds: number;
  week_seconds: number;
  streak_days: number;
  daily: DailyReadingStat[];
  by_book: BookReadingStat[];
}

export interface IndexProgress {
  book_id: string;
  index_status: string;
  chunk_count: number;
}
