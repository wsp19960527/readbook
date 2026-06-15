import { describe, expect, it } from "vitest";
import { formatLastReadLabel } from "../../src/lib/bookshelf";
import {
  buildTextHighlightHtml,
  escapeHtml,
} from "../../src/lib/reader/search-highlight";

describe("用户故事：点击搜索结果应高亮匹配文字", () => {
  it("应在正文中插入 search-hit 标记", () => {
    const html = buildTextHighlightHtml("hello world", 6, 5);
    expect(html).toContain('<mark class="search-hit">world</mark>');
    expect(html).not.toContain("<script>");
  });

  it("应转义 HTML 特殊字符", () => {
    expect(escapeHtml("<b>")).toBe("&lt;b&gt;");
  });
});

describe("用户故事：书架应显示最近阅读时间", () => {
  it("未读书籍不显示阅读时间", () => {
    expect(formatLastReadLabel("2026-06-15T10:00:00Z", 0)).toBeNull();
  });

  it("今天阅读过的书显示今天", () => {
    const label = formatLastReadLabel(new Date().toISOString(), 0.2);
    expect(label).toMatch(/^今天 /);
  });
});
