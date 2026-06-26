import { describe, expect, it } from "vitest";
import {
  exportFormatLabel,
  formatExportResultMessage,
  KNOWLEDGE_EXPORT_FORMATS,
} from "./knowledge-export";

describe("knowledge-export", () => {
  it("lists three export formats", () => {
    expect(KNOWLEDGE_EXPORT_FORMATS.map((item) => item.id)).toEqual([
      "markdown",
      "obsidian",
      "csv",
    ]);
  });

  it("labels export formats", () => {
    expect(exportFormatLabel("obsidian")).toBe("Obsidian");
  });

  it("formats export result message", () => {
    expect(
      formatExportResultMessage({
        path: "/tmp/readbook-knowledge.md",
        file_count: 1,
        item_count: 5,
      }),
    ).toBe("已导出 5 条（1 个文件）→ /tmp/readbook-knowledge.md");
  });
});
