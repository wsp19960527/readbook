import type { Citation } from "../../types";

export function parseAiCitations(json: string | null | undefined): Citation[] {
  if (!json?.trim()) return [];
  try {
    const parsed = JSON.parse(json) as unknown;
    if (!Array.isArray(parsed)) return [];
    return parsed.filter(
      (item): item is Citation =>
        Boolean(item) &&
        typeof item === "object" &&
        typeof (item as Citation).chapter_id === "string" &&
        typeof (item as Citation).text_preview === "string",
    );
  } catch {
    return [];
  }
}

export function citationJumpQuote(citation: Citation): string {
  return citation.text_preview.trim().slice(0, 120);
}
