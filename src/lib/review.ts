export const REVIEW_QUALITY_OPTIONS = [
  { quality: 1, label: "忘了", hint: "几乎想不起来" },
  { quality: 3, label: "模糊", hint: "想起来了但很吃力" },
  { quality: 5, label: "记得", hint: "轻松回忆" },
] as const;

export function formatNextReview(date: string): string {
  const today = localDateString();
  if (date <= today) return "今天";
  const target = new Date(`${date}T00:00:00`);
  const now = new Date();
  now.setHours(0, 0, 0, 0);
  const diffDays = Math.round((target.getTime() - now.getTime()) / 86_400_000);
  if (diffDays === 1) return "明天";
  return `${diffDays} 天后`;
}

function localDateString(): string {
  const date = new Date();
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, "0");
  const day = String(date.getDate()).padStart(2, "0");
  return `${year}-${month}-${day}`;
}

export function sourceTypeLabel(sourceType: string): string {
  if (sourceType === "annotation") return "标注";
  if (sourceType === "reading_summary") return "阅读总结";
  if (sourceType === "summary") return "摘要";
  return sourceType;
}
