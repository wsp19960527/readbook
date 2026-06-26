import type { Book, KnowledgeItem, KnowledgeKind, KnowledgeViewMode } from "../types";

export interface KnowledgeBookGroup {
  bookId: string | null;
  bookTitle: string;
  items: KnowledgeItem[];
}

export function filterKnowledgeByQuery(items: KnowledgeItem[], query: string): KnowledgeItem[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return items;

  return items.filter((item) => {
    const title = item.title.toLowerCase();
    const preview = item.preview.toLowerCase();
    const bookTitle = (item.book_title ?? "").toLowerCase();
    return title.includes(needle) || preview.includes(needle) || bookTitle.includes(needle);
  });
}

export function groupKnowledgeByBook(items: KnowledgeItem[]): KnowledgeBookGroup[] {
  const groups = new Map<string, KnowledgeBookGroup>();

  for (const item of items) {
    const bookId = item.book_id ?? null;
    const key = bookId ?? "__standalone__";
    const bookTitle = item.book_title?.trim() || (bookId ? "未知书籍" : "独立笔记");

    const existing = groups.get(key);
    if (existing) {
      existing.items.push(item);
    } else {
      groups.set(key, { bookId, bookTitle, items: [item] });
    }
  }

  return [...groups.values()].sort((a, b) => a.bookTitle.localeCompare(b.bookTitle, "zh-CN"));
}

export function formatKnowledgeDate(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;

  const now = new Date();
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const startOfDate = new Date(date.getFullYear(), date.getMonth(), date.getDate());
  const diffDays = Math.floor((startOfToday.getTime() - startOfDate.getTime()) / 86_400_000);

  if (diffDays === 0) {
    return `今天 ${date.toLocaleTimeString("zh-CN", { hour: "2-digit", minute: "2-digit" })}`;
  }
  if (diffDays === 1) return "昨天";
  if (diffDays < 7) return `${diffDays} 天前`;
  return date.toLocaleDateString("zh-CN", { year: "numeric", month: "short", day: "numeric" });
}

export function knowledgeKindLabel(kind: KnowledgeKind): string {
  return kind === "note" ? "笔记" : "标注";
}

export function buildKnowledgeFilterInput(options: {
  bookId: string | null;
  tagId: string | null;
  kind: KnowledgeKind | null;
}): { book_id?: string; tag_id?: string; kind?: KnowledgeKind } {
  const filter: { book_id?: string; tag_id?: string; kind?: KnowledgeKind } = {};
  if (options.bookId) filter.book_id = options.bookId;
  if (options.tagId) filter.tag_id = options.tagId;
  if (options.kind) filter.kind = options.kind;
  return filter;
}

export function bookOptionsFromItems(items: KnowledgeItem[], books: Book[]): Book[] {
  const ids = new Set(items.map((item) => item.book_id).filter(Boolean) as string[]);
  return books.filter((book) => ids.has(book.id)).sort((a, b) => a.title.localeCompare(b.title, "zh-CN"));
}

export function countByKind(items: KnowledgeItem[]): { notes: number; annotations: number } {
  let notes = 0;
  let annotations = 0;
  for (const item of items) {
    if (item.kind === "note") notes += 1;
    else annotations += 1;
  }
  return { notes, annotations };
}

export function viewModeLabel(mode: KnowledgeViewMode): string {
  if (mode === "timeline") return "时间线";
  if (mode === "graph") return "图谱";
  return "按书";
}
