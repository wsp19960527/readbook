/** Extract a single lookup token from selected text. */
export function extractLookupWord(text: string): string {
  const trimmed = text.trim();
  if (!trimmed) return "";

  const firstToken = trimmed.split(/\s+/)[0] ?? trimmed;
  const candidate = firstToken.length <= 32 ? firstToken : trimmed.slice(0, 32);

  return candidate.replace(/^[^\w\u4e00-\u9fff'-]+|[^\w\u4e00-\u9fff'-]+$/gu, "");
}
