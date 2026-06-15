import { describe, expect, it } from "vitest";
import { citationJumpQuote, parseAiCitations } from "../../src/lib/ai/citations";
import type { Citation } from "../../src/types";

describe("parseAiCitations", () => {
  it("returns empty array for invalid json", () => {
    expect(parseAiCitations(null)).toEqual([]);
    expect(parseAiCitations("not-json")).toEqual([]);
  });

  it("parses citation list from assistant message", () => {
    const citations: Citation[] = [
      {
        index: 1,
        book_id: "b1",
        chapter_id: "c1",
        chapter_title: "第一章",
        text_preview: "关键段落内容",
        anchor: null,
      },
    ];
    expect(parseAiCitations(JSON.stringify(citations))).toEqual(citations);
  });
});

describe("citationJumpQuote", () => {
  it("clips long preview for search jump", () => {
    const long = "a".repeat(200);
    expect(citationJumpQuote({
      index: 1,
      book_id: "b1",
      chapter_id: "c1",
      chapter_title: "章",
      text_preview: long,
    }).length).toBe(120);
  });
});
