import type { FoliateViewElement } from "./types";

export function hasActiveTextSelection(view: FoliateViewElement | null | undefined): boolean {
  if (!view?.renderer?.getContents) return false;
  for (const { doc } of view.renderer.getContents()) {
    const sel = doc.getSelection();
    if (sel && sel.rangeCount > 0 && !sel.isCollapsed) {
      return true;
    }
  }
  return false;
}

/** Milliseconds to keep progress saves suppressed after pointer-up (covers debounced paginator turns). */
export const SELECTION_PROGRESS_SUPPRESS_MS = 850;
