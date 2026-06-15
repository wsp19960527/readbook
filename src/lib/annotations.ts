export type AnnotationColorId = "yellow" | "green" | "blue" | "red" | "purple";
export type AnnotationMarkType = "highlight" | "underline" | "strikethrough" | "squiggly";

export interface SelectionAnchor {
  text: string;
  rect: {
    top: number;
    left: number;
    width: number;
    height: number;
    bottom: number;
    right: number;
  };
}

export const ANNOTATION_COLORS: Array<{
  id: AnnotationColorId;
  swatch: string;
  draw: string;
}> = [
  { id: "yellow", swatch: "#f4d03f", draw: "#f4d03f" },
  { id: "green", swatch: "#58d68d", draw: "#2ecc71" },
  { id: "blue", swatch: "#5dade2", draw: "#3498db" },
  { id: "red", swatch: "#ec7063", draw: "#e74c3c" },
  { id: "purple", swatch: "#bb8fce", draw: "#9b59b6" },
];

export const ANNOTATION_MARK_TYPES: Array<{
  id: AnnotationMarkType;
  label: string;
}> = [
  { id: "highlight", label: "高亮" },
  { id: "underline", label: "下划线" },
  { id: "strikethrough", label: "删除线" },
  { id: "squiggly", label: "波浪线" },
];

export const DEFAULT_ANNOTATION_COLOR: AnnotationColorId = "yellow";
export const DEFAULT_ANNOTATION_MARK_TYPE: AnnotationMarkType = "highlight";

export function getAnnotationDrawColor(colorId: string): string {
  return ANNOTATION_COLORS.find((c) => c.id === colorId)?.draw ?? ANNOTATION_COLORS[0].draw;
}

export function getMarkTypeLabel(markType: string): string {
  return ANNOTATION_MARK_TYPES.find((m) => m.id === markType)?.label ?? "高亮";
}

type OverlayerDraw = (rects: DOMRectList, options?: { color?: string }) => SVGElement;

interface OverlayerStatic {
  highlight: OverlayerDraw;
  underline: OverlayerDraw;
  strikethrough: OverlayerDraw;
  squiggly: OverlayerDraw;
}

export function resolveOverlayerDraw(
  Overlayer: OverlayerStatic,
  markType: string,
): OverlayerDraw {
  switch (markType) {
    case "underline":
      return Overlayer.underline;
    case "strikethrough":
      return Overlayer.strikethrough;
    case "squiggly":
      return Overlayer.squiggly;
    default:
      return Overlayer.highlight;
  }
}

export function translateRectToViewport(
  rect: SelectionAnchor["rect"],
  doc?: Document | null,
): SelectionAnchor["rect"] {
  const frame = doc?.defaultView?.frameElement as HTMLElement | null;
  if (!frame) return rect;

  const frameRect = frame.getBoundingClientRect();
  return {
    top: rect.top + frameRect.top,
    left: rect.left + frameRect.left,
    bottom: rect.bottom + frameRect.top,
    right: rect.right + frameRect.left,
    width: rect.width,
    height: rect.height,
  };
}

export function computeToolbarPosition(
  rect: SelectionAnchor["rect"],
  toolbarWidth: number,
  toolbarHeight: number,
  viewport = { width: window.innerWidth, height: window.innerHeight },
): { top: number; left: number } {
  const padding = 8;
  const margin = 12;

  const spaceAbove = rect.top - margin;
  const spaceBelow = viewport.height - rect.bottom - margin;
  const fitsAbove = spaceAbove >= toolbarHeight + padding;
  const fitsBelow = spaceBelow >= toolbarHeight + padding;

  let top: number;
  if (fitsAbove && fitsBelow) {
    top = rect.top - toolbarHeight - padding;
  } else if (fitsAbove) {
    top = rect.top - toolbarHeight - padding;
  } else if (fitsBelow) {
    top = rect.bottom + padding;
  } else if (spaceAbove >= spaceBelow) {
    top = Math.max(margin, rect.top - toolbarHeight - padding);
  } else {
    top = Math.min(viewport.height - toolbarHeight - margin, rect.bottom + padding);
  }

  const centerX = rect.left + rect.width / 2;
  let left = centerX - toolbarWidth / 2;
  left = Math.max(margin, Math.min(left, viewport.width - toolbarWidth - margin));

  return { top, left };
}

export function readSelectionAnchor(
  getRange: () => Range | null,
  doc?: Document | null,
): SelectionAnchor | null {
  const range = getRange();
  if (!range) return null;

  const text = range.toString().trim();
  if (!text) return null;

  const domRect = range.getBoundingClientRect();
  if (domRect.width === 0 && domRect.height === 0) return null;

  const rect = translateRectToViewport(
    {
      top: domRect.top,
      left: domRect.left,
      width: domRect.width,
      height: domRect.height,
      bottom: domRect.bottom,
      right: domRect.right,
    },
    doc ?? range.startContainer.ownerDocument,
  );

  return { text, rect };
}
