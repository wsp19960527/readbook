import { describe, expect, it } from "vitest";
import { hasActiveTextSelection, SELECTION_PROGRESS_SUPPRESS_MS } from "../../src/lib/foliate/active-selection";
import { shouldPersistReadingProgress } from "../../src/lib/reader/reading-progress-policy";
import type { FoliateViewElement } from "../../src/lib/foliate/types";

describe("用户故事：选中文字时阅读进度不应改变", () => {
  it("当用户正在拖拽选中文字时，不应写入阅读进度", () => {
    expect(
      shouldPersistReadingProgress({
        suppressProgress: true,
        hasActiveTextSelection: false,
      }),
    ).toBe(false);
  });

  it("当文档内仍有未折叠选区时，不应写入阅读进度", () => {
    const doc = {
      getSelection: () => ({
        type: "Range",
        rangeCount: 1,
        isCollapsed: false,
      }),
    } as unknown as Document;

    const view = {
      renderer: {
        getContents: () => [{ doc, index: 0 }],
      },
    } as unknown as FoliateViewElement;

    expect(hasActiveTextSelection(view)).toBe(true);
    expect(
      shouldPersistReadingProgress({
        suppressProgress: false,
        hasActiveTextSelection: true,
      }),
    ).toBe(false);
  });

  it("当用户正常翻页且没有选中文字时，应允许保存进度", () => {
    expect(
      shouldPersistReadingProgress({
        suppressProgress: false,
        hasActiveTextSelection: false,
      }),
    ).toBe(true);
  });

  it("松手后短暂窗口内仍抑制进度，避免选区触发的延迟 relocate", () => {
    expect(SELECTION_PROGRESS_SUPPRESS_MS).toBeGreaterThanOrEqual(700);
  });
});

describe("用户故事：选中后查词应使用当前选区", () => {
  it("从代码标识符选区中提取查词 token", async () => {
    const { extractLookupWord } = await import("../../src/lib/lookup-word");
    expect(extractLookupWord("ThreadJigglePoint.jiggle")).toBe("ThreadJigglePoint.jiggle");
  });

  it("从中文选区中提取查词 token", async () => {
    const { extractLookupWord } = await import("../../src/lib/lookup-word");
    expect(extractLookupWord("从而使线程以不同")).toBe("从而使线程以不同");
  });
});
