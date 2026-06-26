import { describe, expect, it } from "vitest";
import { formatImportFolderSummary } from "./folder-import";

describe("folder-import", () => {
  it("summarizes import folder result", () => {
    expect(
      formatImportFolderSummary({
        scanned: 5,
        imported: 3,
        skipped: 2,
        results: [],
      }),
    ).toBe("扫描 5 个文件 · 新导入 3 本 · 跳过 2 本（已存在）");
  });
});
