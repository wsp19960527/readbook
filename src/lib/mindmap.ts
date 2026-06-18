import type { MindmapTreeNode } from "../types";

export interface MarkmapPureNode {
  content: string;
  children: MarkmapPureNode[];
}

export function parseMindmapTree(json: string): MindmapTreeNode | null {
  try {
    const parsed = JSON.parse(json) as MindmapTreeNode;
    if (!parsed?.title?.trim()) return null;
    return parsed;
  } catch {
    return null;
  }
}

export function mindmapTreeToPureNode(node: MindmapTreeNode): MarkmapPureNode {
  return {
    content: node.title.trim(),
    children: (node.children ?? []).map(mindmapTreeToPureNode),
  };
}

export function countMindmapNodes(node: MindmapTreeNode): number {
  const children = node.children ?? [];
  return 1 + children.reduce((sum, child) => sum + countMindmapNodes(child), 0);
}

export function formatMindmapGeneratedAt(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso.slice(0, 10);
  return date.toLocaleString("zh-CN", {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
}
