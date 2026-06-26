import type { KnowledgeExportFormat } from "../types";

export const KNOWLEDGE_EXPORT_FORMATS: Array<{
  id: KnowledgeExportFormat;
  label: string;
  hint: string;
}> = [
  {
    id: "markdown",
    label: "Markdown",
    hint: "合并为单个 .md 文件，含 YAML frontmatter",
  },
  {
    id: "obsidian",
    label: "Obsidian",
    hint: "按书籍分文件夹导出，支持 [[双链]]",
  },
  {
    id: "csv",
    label: "CSV",
    hint: "表格化导出，便于 Excel / Numbers 分析",
  },
];

export function exportFormatLabel(format: KnowledgeExportFormat): string {
  return KNOWLEDGE_EXPORT_FORMATS.find((item) => item.id === format)?.label ?? format;
}

export function formatExportResultMessage(result: {
  path: string;
  file_count: number;
  item_count: number;
}): string {
  const base = result.item_count === 0 ? "已导出空结果" : `已导出 ${result.item_count} 条`;
  const files =
    result.file_count === 1 ? "1 个文件" : `${result.file_count} 个文件`;
  return `${base}（${files}）→ ${result.path}`;
}
