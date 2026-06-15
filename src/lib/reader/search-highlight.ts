export function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

export function buildTextHighlightHtml(
  text: string,
  offset: number,
  length: number,
): string {
  const safeOffset = Math.max(0, Math.min(offset, text.length));
  const safeLen = Math.max(0, Math.min(length, text.length - safeOffset));
  const before = escapeHtml(text.slice(0, safeOffset));
  const match = escapeHtml(text.slice(safeOffset, safeOffset + safeLen));
  const after = escapeHtml(text.slice(safeOffset + safeLen));
  return `<pre>${before}<mark class="search-hit">${match}</mark>${after}</pre>`;
}

export function scrollToSearchHit(container: HTMLElement | null): void {
  container?.querySelector(".search-hit")?.scrollIntoView({ block: "center", behavior: "smooth" });
}
