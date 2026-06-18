export type ReaderToolId = "search" | "ai" | "summary" | "mindmap" | "notes" | "annotations";

export const READER_TOOLS: Array<{ id: ReaderToolId; label: string }> = [
  { id: "search", label: "搜索" },
  { id: "ai", label: "AI" },
  { id: "summary", label: "摘要" },
  { id: "mindmap", label: "导图" },
  { id: "notes", label: "笔记" },
  { id: "annotations", label: "标注" },
];
