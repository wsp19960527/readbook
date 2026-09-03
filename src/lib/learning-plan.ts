import type { PlanCadence, PlanItemWithBook } from "../types";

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

/** 路线图完成度：已完成步骤 / 总步骤 */
export function roadmapProgressPercent(done: number, total: number): number {
  if (total <= 0) return 0;
  return Math.min(100, Math.round((done / total) * 100));
}

export interface PlanPhaseGroup {
  phase: string;
  items: PlanItemWithBook[];
}

/** 按计划阶段分组，保持 sort_order 顺序 */
export function groupPlanItemsByPhase(items: PlanItemWithBook[]): PlanPhaseGroup[] {
  const groups: PlanPhaseGroup[] = [];
  const indexByPhase = new Map<string, number>();

  for (const item of items) {
    const phase = item.phase?.trim() || "学习路线";
    const existing = indexByPhase.get(phase);
    if (existing === undefined) {
      indexByPhase.set(phase, groups.length);
      groups.push({ phase, items: [item] });
    } else {
      groups[existing].items.push(item);
    }
  }

  return groups;
}

export function formatStudyEstimate(minutes: number): string {
  if (minutes <= 0) return "";
  return `预计 ${formatPlanDuration(minutes * 60)}`;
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
