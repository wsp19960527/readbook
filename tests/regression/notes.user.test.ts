import { describe, expect, it } from "vitest";
import {
  deriveNoteTitle,
  emptyTiptapDoc,
  tiptapDocToPlainText,
} from "../../src/lib/notes/tiptap-doc";

describe("用户故事：创建书籍笔记时应有可读标题与正文", () => {
  it("空笔记默认标题为「无标题笔记」", () => {
    expect(deriveNoteTitle(emptyTiptapDoc())).toBe("无标题笔记");
  });

  it("首段文字应成为笔记标题", () => {
    const doc = {
      type: "doc" as const,
      content: [
        {
          type: "paragraph",
          content: [{ type: "text", text: "关于并发测试的思考" }],
        },
      ],
    };
    expect(deriveNoteTitle(doc)).toBe("关于并发测试的思考");
  });

  it("标题节点优先于正文作为笔记标题", () => {
    const doc = {
      type: "doc" as const,
      content: [
        {
          type: "heading",
          attrs: { level: 2 },
          content: [{ type: "text", text: "第十三章小结" }],
        },
        {
          type: "paragraph",
          content: [{ type: "text", text: "正文内容" }],
        },
      ],
    };
    expect(deriveNoteTitle(doc)).toBe("第十三章小结");
  });

  it("导出纯文本用于搜索预览", () => {
    const doc = {
      type: "doc" as const,
      content: [
        {
          type: "paragraph",
          content: [
            { type: "text", text: "ThreadJigglePoint.jiggle" },
            { type: "text", text: " 很重要" },
          ],
        },
      ],
    };
    expect(tiptapDocToPlainText(doc)).toContain("ThreadJigglePoint.jiggle");
  });
});
