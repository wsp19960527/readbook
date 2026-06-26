import type { ImportFolderResult } from "../types";

export function formatImportFolderSummary(result: ImportFolderResult): string {
  const failed = result.results.filter((item) => !item.success).length;
  const parts = [
    `扫描 ${result.scanned} 个文件`,
    `新导入 ${result.imported} 本`,
  ];
  if (result.skipped > 0) {
    parts.push(`跳过 ${result.skipped} 本（已存在）`);
  }
  if (failed > 0) {
    parts.push(`失败 ${failed} 个`);
  }
  return parts.join(" · ");
}

export function importFailureMessages(result: ImportFolderResult): string {
  return result.results
    .filter((item) => !item.success)
    .map((item) => `${item.path}: ${item.error ?? "未知错误"}`)
    .join("\n");
}
