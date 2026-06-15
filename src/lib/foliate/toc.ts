import type { FoliateRelocateDetail, FoliateTocItem, FoliateViewElement } from "./types";

export const PDF_PAGE_HREF_PREFIX = "pdf-page:";

export function flattenToc(
  items: FoliateTocItem[],
  depth = 0,
): Array<FoliateTocItem & { depth: number }> {
  const result: Array<FoliateTocItem & { depth: number }> = [];
  for (const item of items) {
    result.push({ ...item, depth });
    if (item.subitems?.length) {
      result.push(...flattenToc(item.subitems, depth + 1));
    }
  }
  return result;
}

export function buildPdfPageToc(pageCount: number): FoliateTocItem[] {
  return Array.from({ length: pageCount }, (_, index) => ({
    label: `第 ${index + 1} 页`,
    href: `${PDF_PAGE_HREF_PREFIX}${index}`,
  }));
}

export function sanitizePdfOutline(items: FoliateTocItem[]): FoliateTocItem[] {
  const result: FoliateTocItem[] = [];
  for (const item of items) {
    const label = String(item.label ?? "").trim();
    const subitems = item.subitems?.length ? sanitizePdfOutline(item.subitems) : undefined;
    const href = item.href?.trim() ?? "";

    if (!label && !subitems?.length) continue;
    if (!href && !subitems?.length) continue;

    result.push({
      label: label || "未命名",
      href,
      subitems,
    });
  }
  return result;
}

export function resolveBookToc(view: FoliateViewElement, format: string): FoliateTocItem[] {
  const normalized = format.toLowerCase();
  const raw = view.book?.toc ?? [];

  if (normalized !== "pdf") {
    return raw;
  }

  const outline = sanitizePdfOutline(raw);
  if (outline.length > 0) {
    return outline;
  }

  const pageCount = view.book?.sections?.length ?? 0;
  return pageCount > 0 ? buildPdfPageToc(pageCount) : [];
}

export function isPdfPageHref(href: string): boolean {
  return href.startsWith(PDF_PAGE_HREF_PREFIX);
}

export function parsePdfPageHref(href: string): number | null {
  if (!isPdfPageHref(href)) return null;
  const index = Number.parseInt(href.slice(PDF_PAGE_HREF_PREFIX.length), 10);
  return Number.isNaN(index) ? null : index;
}

export async function navigateToTocHref(
  view: FoliateViewElement,
  href: string,
): Promise<void> {
  const pageIndex = parsePdfPageHref(href);
  if (pageIndex != null) {
    await view.goTo(pageIndex);
    return;
  }
  if (!href) return;
  await view.goTo(href);
}

export function resolveActiveTocHref(
  detail: FoliateRelocateDetail,
  toc: FoliateTocItem[],
  format: string,
): string | null {
  if (detail.tocItem?.href) {
    return detail.tocItem.href;
  }

  if (format.toLowerCase() !== "pdf") {
    return null;
  }

  const pageIndex = detail.index;
  if (pageIndex == null) {
    return null;
  }

  const flat = flattenToc(toc);
  if (flat.some((item) => isPdfPageHref(item.href))) {
    return `${PDF_PAGE_HREF_PREFIX}${pageIndex}`;
  }

  return null;
}

export function resolvePdfInitialPage(
  progress: number,
  pageCount: number,
  currentAnchor?: string | null,
): number | undefined {
  if (pageCount <= 0) return undefined;

  if (currentAnchor) {
    try {
      const anchor = JSON.parse(currentAnchor) as { page_index?: number };
      if (
        typeof anchor.page_index === "number" &&
        anchor.page_index >= 0 &&
        anchor.page_index < pageCount
      ) {
        return anchor.page_index;
      }
    } catch {
      // ignore invalid anchor
    }
  }

  if (progress > 0) {
    return Math.min(pageCount - 1, Math.max(0, Math.floor(progress * pageCount)));
  }

  return undefined;
}
