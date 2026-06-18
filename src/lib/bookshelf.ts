import type { Book } from "../types";

export function formatLastReadLabel(updatedAt: string, progress: number): string | null {
  if (progress <= 0) return null;

  const date = new Date(updatedAt);
  if (Number.isNaN(date.getTime())) return null;

  const now = new Date();
  const startOfToday = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const startOfDate = new Date(date.getFullYear(), date.getMonth(), date.getDate());
  const diffDays = Math.floor((startOfToday.getTime() - startOfDate.getTime()) / 86_400_000);

  if (diffDays === 0) {
    return `今天 ${date.toLocaleTimeString("zh-CN", { hour: "2-digit", minute: "2-digit" })}`;
  }
  if (diffDays === 1) return "昨天";
  if (diffDays < 7) return `${diffDays} 天前`;
  return date.toLocaleDateString("zh-CN", { month: "short", day: "numeric" });
}

export function filterBooksByQuery(books: Book[], query: string): Book[] {
  const needle = query.trim().toLowerCase();
  if (!needle) return books;

  return books.filter((book) => {
    const title = book.title.toLowerCase();
    const author = (book.author ?? "").toLowerCase();
    const tagNames = (book.tags ?? []).map((tag) => tag.name.toLowerCase()).join(" ");
    return title.includes(needle) || author.includes(needle) || tagNames.includes(needle);
  });
}
