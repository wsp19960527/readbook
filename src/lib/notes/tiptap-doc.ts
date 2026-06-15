/** Minimal TipTap / ProseMirror document helpers (no editor runtime). */

export interface TiptapDoc {
  type: "doc";
  content?: TiptapNode[];
}

export interface TiptapNode {
  type: string;
  text?: string;
  content?: TiptapNode[];
  attrs?: Record<string, unknown>;
}

export function emptyTiptapDoc(): TiptapDoc {
  return { type: "doc", content: [{ type: "paragraph" }] };
}

export function tiptapDocToPlainText(doc: TiptapDoc): string {
  const parts: string[] = [];
  const walk = (node: TiptapNode) => {
    if (node.text) parts.push(node.text);
    node.content?.forEach(walk);
  };
  doc.content?.forEach(walk);
  return parts.join(" ").replace(/\s+/g, " ").trim();
}

export function deriveNoteTitle(doc: TiptapDoc, fallback = "无标题笔记"): string {
  for (const node of doc.content ?? []) {
    if (node.type === "heading") {
      const text = tiptapDocToPlainText({ type: "doc", content: [node] });
      if (text) return text.slice(0, 120);
    }
  }
  const plain = tiptapDocToPlainText(doc);
  if (!plain) return fallback;
  const firstLine = plain.split(/\n/)[0]?.trim() ?? "";
  return (firstLine || fallback).slice(0, 120);
}

export function parseTiptapDoc(json: string): TiptapDoc {
  try {
    const parsed = JSON.parse(json) as TiptapDoc;
    if (parsed?.type === "doc") return parsed;
  } catch {
    /* fall through */
  }
  return emptyTiptapDoc();
}
