import { describe, expect, it } from "vitest";
import { groupCitationsByBook } from "./group-citations";
import type { Citation } from "../../types";

describe("groupCitationsByBook", () => {
  it("groups citations by book_id", () => {
    const citations: Citation[] = [
      {
        index: 1,
        book_id: "a",
        book_title: "书A",
        chapter_id: "c1",
        chapter_title: "章1",
        text_preview: "p1",
      },
      {
        index: 2,
        book_id: "b",
        book_title: "书B",
        chapter_id: "c2",
        chapter_title: "章2",
        text_preview: "p2",
      },
      {
        index: 3,
        book_id: "a",
        book_title: "书A",
        chapter_id: "c3",
        chapter_title: "章3",
        text_preview: "p3",
      },
    ];
    const groups = groupCitationsByBook(citations);
    expect(groups).toHaveLength(2);
    expect(groups.find((g) => g.bookId === "a")?.citations).toHaveLength(2);
  });
});
