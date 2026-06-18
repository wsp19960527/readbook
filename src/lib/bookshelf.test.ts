import { describe, expect, it } from "vitest";
import { filterBooksByQuery } from "./bookshelf";
import type { Book } from "../types";

const sampleBooks: Book[] = [
  {
    id: "1",
    title: "娱乐至死",
    author: "尼尔·波兹曼",
    format: "epub",
    file_path: "/a.epub",
    progress: 0.1,
    index_status: "completed",
    status: "active",
    created_at: "",
    updated_at: "",
    tags: [{ id: "t1", name: "媒介", color: "#2d6a4f" }],
  },
  {
    id: "2",
    title: "Deep Work",
    author: "Cal Newport",
    format: "pdf",
    file_path: "/b.pdf",
    progress: 0,
    index_status: "pending",
    status: "active",
    created_at: "",
    updated_at: "",
  },
];

describe("filterBooksByQuery", () => {
  it("returns all books when query is empty", () => {
    expect(filterBooksByQuery(sampleBooks, "")).toHaveLength(2);
    expect(filterBooksByQuery(sampleBooks, "   ")).toHaveLength(2);
  });

  it("matches title, author, and tag names", () => {
    expect(filterBooksByQuery(sampleBooks, "娱乐")).toHaveLength(1);
    expect(filterBooksByQuery(sampleBooks, "newport")).toHaveLength(1);
    expect(filterBooksByQuery(sampleBooks, "媒介")).toHaveLength(1);
  });

  it("returns empty list when nothing matches", () => {
    expect(filterBooksByQuery(sampleBooks, "不存在")).toHaveLength(0);
  });
});
