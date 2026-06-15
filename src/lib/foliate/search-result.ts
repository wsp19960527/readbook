export interface FoliateSearchExcerpt {
  pre?: string;
  match?: string;
  post?: string;
}

export function formatSearchExcerpt(excerpt: unknown): string {
  if (typeof excerpt === "string") return excerpt;
  if (excerpt && typeof excerpt === "object" && "match" in excerpt) {
    const part = excerpt as FoliateSearchExcerpt;
    return `${part.pre ?? ""}${part.match ?? ""}${part.post ?? ""}`;
  }
  return excerpt == null ? "" : String(excerpt);
}

export function formatSearchLabel(label: unknown): string {
  if (typeof label === "string") return label;
  if (label && typeof label === "object") {
    const record = label as Record<string, string>;
    const keys = Object.keys(record);
    return keys.length ? record[keys[0]] : "";
  }
  return label == null ? "" : String(label);
}
