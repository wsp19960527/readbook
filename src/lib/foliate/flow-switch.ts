import type { FoliateRelocateDetail } from "./types";
import { scrolledSectionFraction } from "./scrolled-progress";

export type FlowSwitchTarget = string | { fraction: number };

/** CFI with a text offset (not just section root). */
export function isPreciseCfi(cfi: string): boolean {
  const tail = cfi.split("!")[1];
  return tail != null && tail.includes(",");
}

export function captureScrolledSectionAnchor(
  scrollTop: number,
  scrollHeight: number,
  clientHeight: number,
): number {
  return scrolledSectionFraction(scrollTop, scrollHeight, clientHeight);
}

export function capturePaginatedSectionAnchor(page: number, pages: number): number {
  const textPages = pages - 2;
  if (textPages <= 0) return 0;
  return (page - 1) / textPages;
}

/** Restore reading position when toggling paginated ↔ scrolled (React fallback). */
export function resolveFlowSwitchTarget(
  lastLocation: FoliateRelocateDetail | null | undefined,
): FlowSwitchTarget | null {
  if (lastLocation?.cfi && isPreciseCfi(lastLocation.cfi)) return lastLocation.cfi;
  if (lastLocation?.fraction != null && lastLocation.fraction > 0) {
    return { fraction: lastLocation.fraction };
  }
  if (lastLocation?.cfi) return lastLocation.cfi;
  return null;
}
