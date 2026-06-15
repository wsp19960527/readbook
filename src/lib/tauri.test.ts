import { describe, expect, it } from "vitest";
import { formatAuthor, formatIndexStatus } from "./tauri";

describe("formatAuthor", () => {
  it("returns author when present", () => {
    expect(formatAuthor("张三")).toBe("张三");
  });

  it("returns fallback for empty author", () => {
    expect(formatAuthor("")).toBe("未知作者");
    expect(formatAuthor(null)).toBe("未知作者");
  });
});

describe("formatIndexStatus", () => {
  it("maps known statuses", () => {
    expect(formatIndexStatus("pending")).toBe("待索引");
    expect(formatIndexStatus("completed")).toBe("已完成");
  });

  it("returns raw status when unknown", () => {
    expect(formatIndexStatus("custom")).toBe("custom");
  });
});
