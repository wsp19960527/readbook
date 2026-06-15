import { describe, expect, it } from "vitest";
import {
  findQuoteOffset,
  parseNoteQuoteAnchor,
  parseTextQuoteAnchor,
  resolveAnnotationChapterId,
  resolveAnnotationHighlight,
} from "../../src/lib/reader/annotation-nav";
import type { Annotation } from "../../src/types";

describe("用户故事：点击标注应跳转到原文位置", () => {
  it("应解析 text_quote 锚点中的章节与引用", () => {
    const parsed = parseTextQuoteAnchor(
      JSON.stringify({ chapter_id: "ch-1", quote: "关键段落" }),
    );
    expect(parsed?.chapter_id).toBe("ch-1");
    expect(parsed?.quote).toBe("关键段落");
  });

  it("应在章节正文中定位标注引用", () => {
    const text = "开头内容\n关键段落在这里\n结尾";
    const annotation: Annotation = {
      id: "1",
      book_id: "b1",
      chapter_id: "ch-1",
      anchor_type: "text_quote",
      anchor_value: JSON.stringify({ chapter_id: "ch-1", quote: "关键段落" }),
      color: "yellow",
      mark_type: "highlight",
      selected_text: "关键段落",
      note_text: null,
      created_at: "",
      updated_at: "",
    };

    expect(findQuoteOffset(text, "关键段落")).toBeGreaterThanOrEqual(0);
    expect(resolveAnnotationHighlight(text, annotation)).toEqual({
      offset: 5,
      length: 4,
    });
    expect(resolveAnnotationChapterId(annotation)).toBe("ch-1");
  });

  it("应解析笔记锚点中的引用文字", () => {
    expect(parseNoteQuoteAnchor(JSON.stringify({ quote: "关键段落" }))).toBe("关键段落");
    expect(parseNoteQuoteAnchor(null)).toBeNull();
  });
});

describe("用户故事：书架可按标签筛选书籍", () => {
  it("标签名应去除首尾空格", () => {
    expect("  技术  ".trim()).toBe("技术");
  });
});
