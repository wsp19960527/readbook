import type { PlanCadence } from "../types";

export const PLAN_CADENCE_OPTIONS: Array<{ id: PlanCadence; label: string }> = [
  { id: "daily", label: "每日" },
  { id: "weekly", label: "每周" },
  { id: "monthly", label: "每月" },
  { id: "yearly", label: "每年" },
];

export const PUBLIC_BOOK_SOURCES = [
  {
    name: "Project Gutenberg",
    url: "https://www.gutenberg.org/",
    hint: "公版英文电子书，下载 EPUB 后在本应用导入",
  },
  {
    name: "Internet Archive",
    url: "https://archive.org/details/texts",
    hint: "公版与开放许可文本",
  },
  {
    name: "国家哲学社会科学文献中心",
    url: "https://www.ncpssd.org/",
    hint: "中文学术/open access 资源（需注册）",
  },
] as const;

export function cadenceLabel(cadence: PlanCadence): string {
  return PLAN_CADENCE_OPTIONS.find((item) => item.id === cadence)?.label ?? cadence;
}

export function planProgressPercent(actual: number, target: number): number {
  if (target <= 0) return 0;
  return Math.min(100, Math.round((actual / target) * 100));
}

export function formatPlanDuration(seconds: number): string {
  const minutes = Math.round(seconds / 60);
  if (minutes < 60) return `${minutes} 分钟`;
  const hours = Math.floor(minutes / 60);
  const rest = minutes % 60;
  return rest > 0 ? `${hours} 小时 ${rest} 分` : `${hours} 小时`;
}

export function planItemStatusLabel(status: string): string {
  switch (status) {
    case "done":
      return "已完成";
    case "in_progress":
      return "进行中";
    case "skipped":
      return "已跳过";
    default:
      return "待开始";
  }
}
