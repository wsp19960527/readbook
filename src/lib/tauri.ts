import { invoke } from "@tauri-apps/api/core";
import type {
  Annotation,
  AppSettings,
  Book,
  BookImportResult,
  Chapter,
  ChapterContent,
  CreateAnnotationInput,
  GetBooksFilter,
  ReaderState,
  ReadingProgressInput,
  SearchHit,
  SearchOptions,
  DictResult,
  Note,
  CreateNoteInput,
  UpdateNoteInput,
  GetNotesFilter,
  NoteLink,
  LinkNotesInput,
  GetNoteGraphFilter,
  GraphData,
  GetKnowledgeFilter,
  KnowledgeItem,
  ExportKnowledgeInput,
  ExportKnowledgeResult,
  UpdateAnnotationInput,
  Tag,
  Summary,
  AiMessage,
  RAGResponse,
  AskQuestionInput,
  AskLibraryQuestionInput,
  LibraryAiMessage,
  GenerateSummaryInput,
  GenerateMindmapInput,
  Mindmap,
  RecordReadingTimeInput,
  GetReadingStatsFilter,
  ReadingStats,
  ReviewCardWithBook,
  GenerateReviewCardsInput,
  GetReviewCardsFilter,
  SubmitReviewInput,
  ReviewQueueSummary,
  LearningGoalWithProgress,
  PlanItemWithBook,
  PlanItem,
  CreateLearningGoalInput,
  UpdatePlanItemInput,
  UserReadingProfile,
  ReminderSettings,
  ReminderCheckResult,
  FolderWatchSettings,
  ImportFolderInput,
  ImportFolderResult,
  IndexProgress,
} from "../types";

export async function pickAndImportBooks(): Promise<BookImportResult[]> {
  return invoke("pick_and_import_books");
}

export async function pickAndImportFolder(): Promise<ImportFolderResult | null> {
  return invoke("pick_and_import_folder");
}

export async function importFolder(input: ImportFolderInput): Promise<ImportFolderResult> {
  return invoke("import_folder", { input });
}

export async function getFolderWatchSettings(): Promise<FolderWatchSettings> {
  return invoke("get_folder_watch_settings");
}

export async function setFolderWatchSettings(
  settings: FolderWatchSettings,
): Promise<FolderWatchSettings> {
  return invoke("set_folder_watch_settings", { settings });
}

export async function pickWatchFolder(): Promise<string | null> {
  return invoke("pick_watch_folder");
}

export async function scanWatchedFolderNow(): Promise<ImportFolderResult | null> {
  return invoke("scan_watched_folder_now");
}

export async function getBooks(filter: GetBooksFilter = {}): Promise<Book[]> {
  return invoke("get_books", { filter });
}

export async function getTags(): Promise<Tag[]> {
  return invoke("get_tags");
}

export async function addBookTag(bookId: string, name: string): Promise<Tag> {
  return invoke("add_tag", { input: { book_id: bookId, name } });
}

export async function removeBookTag(bookId: string, tagId: string): Promise<void> {
  return invoke("remove_tag", { input: { book_id: bookId, tag_id: tagId } });
}

export async function getBook(bookId: string): Promise<Book> {
  return invoke("get_book", { bookId });
}

export async function getReaderState(bookId: string): Promise<ReaderState> {
  return invoke("get_reader_state", { bookId });
}

export async function getChapters(bookId: string): Promise<Chapter[]> {
  return invoke("get_chapters", { bookId });
}

export async function getChapterContent(chapterId: string): Promise<ChapterContent> {
  return invoke("get_chapter_content", { chapterId });
}

export async function saveReadingProgress(input: ReadingProgressInput): Promise<void> {
  return invoke("save_reading_progress", { input });
}

export async function createAnnotation(input: CreateAnnotationInput): Promise<Annotation> {
  return invoke("create_annotation", { input });
}

export async function getAnnotations(bookId: string): Promise<Annotation[]> {
  return invoke("get_annotations", { bookId });
}

export async function deleteAnnotation(annotationId: string): Promise<void> {
  return invoke("delete_annotation", { annotationId });
}

export async function updateAnnotation(input: UpdateAnnotationInput): Promise<Annotation> {
  return invoke("update_annotation", { input });
}

export async function deleteBook(bookId: string): Promise<void> {
  return invoke("delete_book", { bookId });
}

export async function searchInBook(
  bookId: string,
  query: string,
  options?: SearchOptions,
): Promise<SearchHit[]> {
  return invoke("search_in_book", { bookId, query, options });
}

export async function lookupWord(word: string, lang?: string): Promise<DictResult> {
  return invoke("lookup_word", { word, lang });
}

export async function createNote(input: CreateNoteInput): Promise<Note> {
  return invoke("create_note", { input });
}

export async function updateNote(input: UpdateNoteInput): Promise<Note> {
  return invoke("update_note", { input });
}

export async function deleteNote(noteId: string): Promise<void> {
  return invoke("delete_note", { noteId });
}

export async function getNotes(filter: GetNotesFilter = {}): Promise<Note[]> {
  return invoke("get_notes", { filter });
}

export async function linkNotes(input: LinkNotesInput): Promise<NoteLink> {
  return invoke("link_notes", { input });
}

export async function unlinkNotes(
  sourceId: string,
  targetId: string,
  linkType?: string | null,
): Promise<void> {
  return invoke("unlink_notes", { sourceId, targetId, linkType });
}

export async function getNoteGraph(filter: GetNoteGraphFilter = {}): Promise<GraphData> {
  return invoke("get_note_graph", { filter });
}

export async function getKnowledgeItems(
  filter: GetKnowledgeFilter = {},
): Promise<KnowledgeItem[]> {
  return invoke("get_knowledge_items", { filter });
}

export async function exportKnowledge(
  input: ExportKnowledgeInput,
): Promise<ExportKnowledgeResult | null> {
  return invoke("export_knowledge", { input });
}

export async function exportNotesMarkdown(bookId: string): Promise<string | null> {
  return invoke("export_notes_markdown", { bookId });
}

export async function rebuildBookContent(bookId: string): Promise<void> {
  return invoke("rebuild_book_content", { bookId });
}

/** Returns saved file path, or null if user cancelled. */
export async function exportAnnotationsMarkdown(bookId: string): Promise<string | null> {
  return invoke("export_annotations_markdown", { bookId });
}

export async function readBookFile(bookId: string): Promise<number[]> {
  return invoke("read_book_file", { bookId });
}

export const FOLIATE_FORMATS = new Set(["epub", "pdf", "mobi", "azw", "azw3", "cbz", "fb2"]);

export function usesFoliateRenderer(format: string): boolean {
  return FOLIATE_FORMATS.has(format.toLowerCase());
}

export async function getSettings(): Promise<AppSettings> {
  return invoke("get_settings");
}

export async function updateSettings(settings: AppSettings): Promise<AppSettings> {
  return invoke("update_settings", { settings });
}

export async function getDataDir(): Promise<string> {
  return invoke("get_data_dir");
}

export function formatAuthor(author?: string | null): string {
  return author?.trim() || "未知作者";
}

export function formatIndexStatus(status: string): string {
  const map: Record<string, string> = {
    pending: "待索引",
    parsing: "解析中",
    chunking: "分块中",
    embedding: "向量化",
    indexing: "索引中",
    completed: "已完成",
    failed: "失败",
  };
  return map[status] ?? status;
}

export function calcChapterProgress(index: number, total: number): number {
  if (total <= 1) return 1;
  return Math.min(1, (index + 1) / total);
}

export async function indexBook(bookId: string): Promise<IndexProgress> {
  return invoke("index_book", { bookId });
}

export async function getIndexStatus(bookId: string): Promise<IndexProgress> {
  return invoke("get_index_status", { bookId });
}

export async function askBookQuestion(input: AskQuestionInput): Promise<RAGResponse> {
  return invoke("ask_book_question", { input });
}

export async function askLibraryQuestion(input: AskLibraryQuestionInput): Promise<RAGResponse> {
  return invoke("ask_library_question", { input });
}

export async function getLibraryAiMessages(): Promise<LibraryAiMessage[]> {
  return invoke("get_library_ai_messages");
}

export async function getSearchableBookCount(): Promise<number> {
  return invoke("get_searchable_book_count");
}

export async function getAiMessages(bookId: string): Promise<AiMessage[]> {
  return invoke("get_ai_messages", { bookId });
}

export async function generateBookSummary(input: GenerateSummaryInput): Promise<Summary> {
  return invoke("generate_book_summary", { input });
}

export async function getBookSummaries(bookId: string): Promise<Summary[]> {
  return invoke("get_book_summaries", { bookId });
}

export async function generateBookMindmap(input: GenerateMindmapInput): Promise<Mindmap> {
  return invoke("generate_book_mindmap", { input });
}

export async function getBookMindmap(bookId: string): Promise<Mindmap | null> {
  return invoke("get_book_mindmap", { bookId });
}

export async function recordReadingTime(input: RecordReadingTimeInput): Promise<void> {
  return invoke("record_reading_time", { input });
}

export async function getReadingStats(
  filter: GetReadingStatsFilter = {},
): Promise<ReadingStats> {
  return invoke("get_reading_stats", { filter });
}

export async function generateReviewCards(
  input: GenerateReviewCardsInput = {},
): Promise<number> {
  return invoke("generate_review_cards", { input });
}

export async function getReviewCards(
  filter: GetReviewCardsFilter = {},
): Promise<ReviewCardWithBook[]> {
  return invoke("get_review_cards", { filter });
}

export async function getReviewQueueSummary(): Promise<ReviewQueueSummary> {
  return invoke("get_review_queue_summary");
}

export async function submitReview(input: SubmitReviewInput): Promise<ReviewCardWithBook> {
  return invoke("submit_review", { input });
}

export async function createLearningGoal(
  input: CreateLearningGoalInput,
): Promise<LearningGoalWithProgress> {
  return invoke("create_learning_goal", { input });
}

export async function regenerateLearningPlan(
  goalId: string,
): Promise<LearningGoalWithProgress> {
  return invoke("regenerate_learning_plan", { goalId });
}

export async function getLearningGoals(): Promise<LearningGoalWithProgress[]> {
  return invoke("get_learning_goals");
}

export async function getPlanItems(goalId: string): Promise<PlanItemWithBook[]> {
  return invoke("get_plan_items", { goalId });
}

export async function updatePlanItem(input: UpdatePlanItemInput): Promise<PlanItem> {
  return invoke("update_plan_item", { input });
}

export async function deleteLearningGoal(goalId: string): Promise<void> {
  return invoke("delete_learning_goal", { goalId });
}

export async function getUserReadingProfile(): Promise<UserReadingProfile> {
  return invoke("get_user_reading_profile");
}

export async function getReminderSettings(): Promise<ReminderSettings> {
  return invoke("get_reminder_settings");
}

export async function updateReminderSettings(
  settings: ReminderSettings,
): Promise<ReminderSettings> {
  return invoke("update_reminder_settings", { settings });
}

export async function checkDueReminders(): Promise<ReminderCheckResult> {
  return invoke("check_due_reminders");
}

export interface RecordReadingPassageInput {
  book_id: string;
  section: string;
  anchor: string;
  start_offset: number;
  text: string;
}

export interface ReadingPassage extends RecordReadingPassageInput {
  id: string;
  end_offset: number;
  summary_id: string | null;
  created_at: string;
}

export async function recordReadingPassage(input: RecordReadingPassageInput): Promise<void> {
  await invoke("record_reading_passage", { input });
}

export async function getReadingPassages(bookId: string): Promise<ReadingPassage[]> {
  return invoke("get_reading_passages", { bookId });
}
