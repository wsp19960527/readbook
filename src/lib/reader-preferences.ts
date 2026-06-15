import type { ReaderFlow, ReaderTheme } from "../types";

const STORAGE_KEY = "readbook.reader.preferences";
const LEGACY_FLOW_KEY = "readbook.reader.flow";

export interface ReaderPreferences {
  flow: ReaderFlow;
  theme: ReaderTheme;
  fontSize: number;
  lineHeight: number;
  searchCaseInsensitive: boolean;
  searchWholeWord: boolean;
}

export const DEFAULT_READER_PREFERENCES: ReaderPreferences = {
  flow: "paginated",
  theme: "light",
  fontSize: 18,
  lineHeight: 1.8,
  searchCaseInsensitive: true,
  searchWholeWord: false,
};

const THEMES: ReaderTheme[] = ["light", "sepia", "dark"];
const MIN_FONT_SIZE = 14;
const MAX_FONT_SIZE = 28;
const MIN_LINE_HEIGHT = 1.4;
const MAX_LINE_HEIGHT = 2.4;

function clampFontSize(value: number): number {
  if (!Number.isFinite(value)) return DEFAULT_READER_PREFERENCES.fontSize;
  return Math.min(MAX_FONT_SIZE, Math.max(MIN_FONT_SIZE, Math.round(value)));
}

function clampLineHeight(value: number): number {
  if (!Number.isFinite(value)) return DEFAULT_READER_PREFERENCES.lineHeight;
  return Math.min(MAX_LINE_HEIGHT, Math.max(MIN_LINE_HEIGHT, Math.round(value * 10) / 10));
}

function normalizePreferences(raw: Partial<ReaderPreferences>): ReaderPreferences {
  return {
    flow: raw.flow === "scrolled" ? "scrolled" : "paginated",
    theme: THEMES.includes(raw.theme as ReaderTheme)
      ? (raw.theme as ReaderTheme)
      : DEFAULT_READER_PREFERENCES.theme,
    fontSize: clampFontSize(raw.fontSize ?? DEFAULT_READER_PREFERENCES.fontSize),
    lineHeight: clampLineHeight(raw.lineHeight ?? DEFAULT_READER_PREFERENCES.lineHeight),
    searchCaseInsensitive: raw.searchCaseInsensitive !== false,
    searchWholeWord: raw.searchWholeWord === true,
  };
}

function readStoredPreferences(): ReaderPreferences {
  try {
    const json = localStorage.getItem(STORAGE_KEY);
    if (json) {
      return normalizePreferences(JSON.parse(json) as Partial<ReaderPreferences>);
    }
    const legacyFlow = localStorage.getItem(LEGACY_FLOW_KEY);
    if (legacyFlow === "paginated" || legacyFlow === "scrolled") {
      return normalizePreferences({ ...DEFAULT_READER_PREFERENCES, flow: legacyFlow });
    }
  } catch {
    /* ignore */
  }
  return { ...DEFAULT_READER_PREFERENCES };
}

function writePreferences(prefs: ReaderPreferences): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(prefs));
  } catch {
    /* ignore */
  }
}

export function getReaderPreferences(): ReaderPreferences {
  return readStoredPreferences();
}

export function patchReaderPreferences(patch: Partial<ReaderPreferences>): ReaderPreferences {
  const next = normalizePreferences({ ...readStoredPreferences(), ...patch });
  writePreferences(next);
  return next;
}

export function getReaderFlow(): ReaderFlow {
  return readStoredPreferences().flow;
}

export function setReaderFlow(flow: ReaderFlow): void {
  patchReaderPreferences({ flow });
}

export function getReaderTheme(): ReaderTheme {
  return readStoredPreferences().theme;
}

export function setReaderTheme(theme: ReaderTheme): void {
  patchReaderPreferences({ theme });
}

export function getReaderFontSize(): number {
  return readStoredPreferences().fontSize;
}

export function setReaderFontSize(fontSize: number): void {
  patchReaderPreferences({ fontSize });
}

export function getReaderLineHeight(): number {
  return readStoredPreferences().lineHeight;
}

export function setReaderLineHeight(lineHeight: number): void {
  patchReaderPreferences({ lineHeight });
}

export function getSearchCaseInsensitive(): boolean {
  return readStoredPreferences().searchCaseInsensitive;
}

export function setSearchCaseInsensitive(value: boolean): void {
  patchReaderPreferences({ searchCaseInsensitive: value });
}

export function getSearchWholeWord(): boolean {
  return readStoredPreferences().searchWholeWord;
}

export function setSearchWholeWord(value: boolean): void {
  patchReaderPreferences({ searchWholeWord: value });
}

export function isReaderFlow(value: string): value is ReaderFlow {
  return value === "paginated" || value === "scrolled";
}

export function isReaderTheme(value: string): value is ReaderTheme {
  return THEMES.includes(value as ReaderTheme);
}
