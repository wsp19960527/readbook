import { describe, expect, it } from "vitest";
import {
  filterKnowledgeByQuery,
  groupKnowledgeByBook,
  buildKnowledgeFilterInput,
  countByKind,
  viewModeLabel,
} from "./knowledge";
import type { KnowledgeItem } from "../types";

const sampleItems: KnowledgeItem[] = [
  {
    id: "n1",
    kind: "note",
    book_id: "b1",
    book_title: "娱乐至死",
    title: "媒介即隐喻",
    preview: "电视改变了公共话语",
    created_at: "2026-06-10T10:00:00Z",
    updated_at: "2026-06-10T10:00:00Z",
  },
  {
    id: "a1",
    kind: "annotation",
    book_id: "b2",
    book_title: "Deep Work",
    title: "深度工作",
    preview: "highlight text",
    mark_type: "highlight",
    color: "#f4d03f",
    created_at: "2026-06-11T10:00:00Z",
    updated_at: "2026-06-11T10:00:00Z",
  },
  {
    id: "n2",
    kind: "note",
    book_id: null,
    book_title: null,
    title: "独立想法",
    preview: "不关联书籍",
    created_at: "2026-06-12T10:00:00Z",
    updated_at: "2026-06-12T10:00:00Z",
  },
];

describe("filterKnowledgeByQuery", () => {
  it("returns all items when query is empty", () => {
    expect(filterKnowledgeByQuery(sampleItems, "")).toHaveLength(3);
  });

  it("matches title, preview, and book title", () => {
    expect(filterKnowledgeByQuery(sampleItems, "媒介")).toHaveLength(1);
    expect(filterKnowledgeByQuery(sampleItems, "deep")).toHaveLength(1);
    expect(filterKnowledgeByQuery(sampleItems, "独立")).toHaveLength(1);
  });
});

describe("groupKnowledgeByBook", () => {
  it("groups by book and keeps standalone notes", () => {
    const groups = groupKnowledgeByBook(sampleItems);
    expect(groups).toHaveLength(3);
    expect(groups.find((g) => g.bookTitle === "独立笔记")?.items).toHaveLength(1);
    expect(groups.find((g) => g.bookTitle === "娱乐至死")?.items).toHaveLength(1);
  });
});

describe("buildKnowledgeFilterInput", () => {
  it("omits empty filters", () => {
    expect(buildKnowledgeFilterInput({ bookId: null, tagId: null, kind: null })).toEqual({});
    expect(
      buildKnowledgeFilterInput({ bookId: "b1", tagId: "t1", kind: "note" }),
    ).toEqual({ book_id: "b1", tag_id: "t1", kind: "note" });
  });
});

describe("countByKind", () => {
  it("counts notes and annotations", () => {
    expect(countByKind(sampleItems)).toEqual({ notes: 2, annotations: 1 });
  });
});

describe("viewModeLabel", () => {
  it("labels graph mode", () => {
    expect(viewModeLabel("graph")).toBe("图谱");
  });
});
