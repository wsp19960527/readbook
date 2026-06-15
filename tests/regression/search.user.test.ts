import { describe, expect, it } from "vitest";
import { formatSearchExcerpt, formatSearchLabel } from "../../src/lib/foliate/search-result";

describe("用户故事：全书搜索应显示可读摘要且页面不崩溃", () => {
  it("搜索结果的摘要应显示为普通文字，而不是对象", () => {
    const excerpt = formatSearchExcerpt({
      pre: "…前文 ",
      match: "ThreadJiggle",
      post: " 后文…",
    });
    expect(excerpt).toContain("ThreadJiggle");
    expect(() => JSON.stringify(excerpt)).not.toThrow();
  });

  it("章节标题可能是多语言对象，应显示为字符串", () => {
    const label = formatSearchLabel({ en: "Chapter 1", zh: "第一章" });
    expect(typeof label).toBe("string");
    expect(label.length).toBeGreaterThan(0);
  });
});
