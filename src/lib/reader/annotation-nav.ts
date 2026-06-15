import type { Annotation } from "../../types";
import { buildTextHighlightHtml } from "./search-highlight";

export interface TextQuoteAnchor {
  chapter_id?: string;
  quote?: string;
}

export function parseTextQuoteAnchor(anchorValue: string): TextQuoteAnchor | null {
  try {
    const parsed = JSON.parse(anchorValue) as unknown;
    if (!parsed || typeof parsed !== "object") return null;
    return parsed as TextQuoteAnchor;
  } catch {
    return null;
  }
}

export function findQuoteOffset(text: string, quote: string): number {
  if (!quote) return -1;
  const direct = text.indexOf(quote);
  if (direct >= 0) return direct;

  const normalizedText = text.replace(/\s+/g, " ");
  const normalizedQuote = quote.replace(/\s+/g, " ");
  const normalizedIndex = normalizedText.indexOf(normalizedQuote);
  if (normalizedIndex < 0) return -1;

  let normalizedPos = 0;
  for (let i = 0; i < text.length; i += 1) {
    if (/\s/.test(text[i] ?? "")) {
      if (normalizedText[normalizedPos] === " ") normalizedPos += 1;
      continue;
    }
    if (normalizedPos === normalizedIndex) return i;
    normalizedPos += 1;
  }
  return -1;
}

export function resolveAnnotationHighlight(
  text: string,
  annotation: Annotation,
): { offset: number; length: number } | null {
  const quote = annotation.selected_text?.trim();
  if (!quote) return null;

  if (annotation.anchor_type === "text_quote") {
    const parsed = parseTextQuoteAnchor(annotation.anchor_value);
    const anchorQuote = parsed?.quote?.trim();
    const needle = anchorQuote || quote;
    const offset = findQuoteOffset(text, needle);
    if (offset < 0) return null;
    return { offset, length: needle.length };
  }

  const offset = findQuoteOffset(text, quote);
  if (offset < 0) return null;
  return { offset, length: quote.length };
}

export function buildAnnotationHighlightHtml(text: string, annotation: Annotation): string | null {
  const highlight = resolveAnnotationHighlight(text, annotation);
  if (!highlight) return null;
  return buildTextHighlightHtml(text, highlight.offset, highlight.length);
}

export function resolveAnnotationChapterId(annotation: Annotation): string | null {
  if (annotation.chapter_id) return annotation.chapter_id;
  if (annotation.anchor_type !== "text_quote") return null;
  return parseTextQuoteAnchor(annotation.anchor_value)?.chapter_id ?? null;
}

export function parseNoteQuoteAnchor(anchor?: string | null): string | null {
  if (!anchor) return null;
  try {
    const parsed = JSON.parse(anchor) as { quote?: string };
    const quote = parsed.quote?.trim();
    return quote || null;
  } catch {
    return null;
  }
}
