import type { Citation } from "../../types";

export interface CitationGroup {
  bookId: string;
  bookTitle: string;
  citations: Citation[];
}

export function groupCitationsByBook(citations: Citation[]): CitationGroup[] {
  const groups = new Map<string, CitationGroup>();

  for (const citation of citations) {
    const bookId = citation.book_id;
    const bookTitle = citation.book_title?.trim() || "未知书籍";
    const existing = groups.get(bookId);
    if (existing) {
      existing.citations.push(citation);
    } else {
      groups.set(bookId, { bookId, bookTitle, citations: [citation] });
    }
  }

  return [...groups.values()];
}
