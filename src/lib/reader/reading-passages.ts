export interface PassageText {
  start_offset: number;
  text: string;
}

export function passageFromRange(root: Node, range: Range): PassageText {
  const before = range.cloneRange();
  before.selectNodeContents(root);
  before.setEnd(range.startContainer, range.startOffset);
  return { start_offset: Array.from(before.toString()).length, text: range.toString() };
}

export function visiblePassages(root: HTMLElement): PassageText[] {
  const viewport = root.getBoundingClientRect();
  const top = Math.max(0, viewport.top, root.parentElement?.getBoundingClientRect().top ?? 0);
  const bottom = Math.min(window.innerHeight, viewport.bottom);
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  const passages: PassageText[] = [];
  let offset = 0;
  let lastEnd = -1;
  let node: Node | null;
  while ((node = walker.nextNode())) {
    const text = node.textContent ?? "";
    const chars = Array.from(text);
    const range = document.createRange();
    range.selectNodeContents(node);
    const bounds = range.getBoundingClientRect();
    if (bounds.bottom <= top || bounds.top >= bottom || bounds.width === 0) {
      offset += chars.length;
      continue;
    }
    if (bounds.top >= top && bounds.bottom <= bottom && bounds.left >= 0 && bounds.right <= window.innerWidth) {
      const last = passages[passages.length - 1];
      if (last && lastEnd === offset) last.text += text;
      else passages.push({ start_offset: offset, text });
      offset += chars.length;
      lastEnd = offset;
      continue;
    }
    let utf16 = 0;
    for (let i = 0; i < chars.length; i++) {
      range.setStart(node, utf16);
      utf16 += chars[i].length;
      range.setEnd(node, utf16);
      const rect = range.getBoundingClientRect();
      if (rect.top >= top && rect.bottom <= bottom && rect.right > 0 && rect.left < window.innerWidth) {
        const last = passages[passages.length - 1];
        if (last && lastEnd === offset + i) last.text += chars[i];
        else passages.push({ start_offset: offset + i, text: chars[i] });
        lastEnd = offset + i + 1;
      }
    }
    offset += chars.length;
  }
  return passages.filter((p) => p.text.trim());
}
