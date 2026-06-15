/** Section scroll fraction (0–1) from container metrics. Used by foliate scrolled-mode patch. */
export function scrolledSectionFraction(
  scrollTop: number,
  scrollHeight: number,
  clientHeight: number,
): number {
  const maxScroll = Math.max(0, scrollHeight - clientHeight);
  if (maxScroll <= 0) return 0;
  return Math.min(1, Math.max(0, scrollTop / maxScroll));
}

export function scrolledMaxScrollTop(scrollHeight: number, clientHeight: number): number {
  return Math.max(0, scrollHeight - clientHeight);
}

export function scrolledAtBottom(
  scrollTop: number,
  scrollHeight: number,
  clientHeight: number,
  threshold = 2,
): boolean {
  const maxScroll = scrolledMaxScrollTop(scrollHeight, clientHeight);
  return maxScroll <= 0 || scrollTop >= maxScroll - threshold;
}

export function scrolledAtTop(scrollTop: number, threshold = 2): boolean {
  return scrollTop <= threshold;
}

export function scrollTopFromSectionFraction(
  fraction: number,
  scrollHeight: number,
  clientHeight: number,
): number {
  const maxScroll = scrolledMaxScrollTop(scrollHeight, clientHeight);
  return Math.min(maxScroll, Math.max(0, fraction * maxScroll));
}
