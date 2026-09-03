import { useReadingPassages } from "../../hooks/useReadingPassages";
import { passageFromRange } from "../../lib/reader/reading-passages";
import { useCallback, useEffect, useRef, useState } from "react";
import type { Annotation, Citation, Chapter, ReaderFlow, ReaderTheme } from "../../types";
import type { FoliateTocItem, FoliateRelocateDetail, FoliateViewElement } from "../../lib/foliate/types";
import {
  flattenToc,
  navigateToTocHref,
  resolveActiveTocHref,
  resolveBookToc,
  resolvePdfInitialPage,
} from "../../lib/foliate/toc";
import { buildReaderCss } from "../../lib/foliate/styles";
import {
  setupFoliateAnnotationRestore,
  toFoliateAnnotations,
  type FoliateStoredAnnotation,
} from "../../lib/foliate/annotation-restore";
import { loadFoliateOverlayer, loadFoliateView } from "../../lib/foliate/loader";
import {
  PAGINATED_MAX_INLINE_SIZE,
  resolvePaginatedColumnCount,
} from "../../lib/foliate/paginator-layout";
import { formatSearchExcerpt, formatSearchLabel } from "../../lib/foliate/search-result";
import {
  hasActiveTextSelection,
  SELECTION_PROGRESS_SUPPRESS_MS,
} from "../../lib/foliate/active-selection";
import { shouldPersistReadingProgress } from "../../lib/reader/reading-progress-policy";
import {
  getReaderFlow,
  getReaderFontSize,
  getReaderLineHeight,
  getReaderTheme,
  getSearchCaseInsensitive,
  getSearchWholeWord,
  setReaderFlow,
  setReaderFontSize,
  setReaderLineHeight,
  setReaderTheme,
  setSearchCaseInsensitive as persistSearchCaseInsensitive,
  setSearchWholeWord as persistSearchWholeWord,
} from "../../lib/reader-preferences";
import { SearchPanel } from "./SearchPanel";
import { RendererSettingsPanel } from "./RendererSettingsPanel";
import { ReaderToolsBar } from "./ReaderToolsBar";
import { ReaderToolPanel } from "./ReaderToolPanel";
import type { ReaderToolId } from "./reader-tools";
import "../../lib/foliate/polyfills";
import {
  DEFAULT_ANNOTATION_COLOR,
  DEFAULT_ANNOTATION_MARK_TYPE,
  getAnnotationDrawColor,
  readSelectionAnchor,
  resolveOverlayerDraw,
  type AnnotationColorId,
  type AnnotationMarkType,
  type SelectionAnchor,
} from "../../lib/annotations";
import { SelectionToolbar } from "./SelectionToolbar";
import { WordLookupPanel } from "./WordLookupPanel";
import { NotesPanel } from "./NotesPanel";
import { SummaryPanel } from "./SummaryPanel";
import { MindmapPanel } from "./MindmapPanel";
import { AIChatPanel } from "./AIChatPanel";
import { extractLookupWord } from "../../lib/lookup-word";
import {
  createAnnotation,
  deleteAnnotation,
  exportAnnotationsMarkdown,
  formatAuthor,
  getAnnotations,
  getReaderState,
  lookupWord,
  readBookFile,
  saveReadingProgress,
  updateAnnotation,
} from "../../lib/tauri";
import type { DictResult } from "../../types";
import { citationJumpQuote } from "../../lib/ai/citations";

interface Props {
  bookId: string;
  onBack: () => void;
}

function applyPaginatorColumnLayout(
  renderer: HTMLElement | undefined,
  readerWidth: number,
): void {
  if (!renderer || renderer.getAttribute("flow") !== "paginated") return;
  const columns = resolvePaginatedColumnCount(readerWidth);
  const next = String(columns);
  if (renderer.getAttribute("max-column-count") !== next) {
    renderer.setAttribute("max-column-count", next);
  }
}

function formatLabel(label: string | Record<string, string> | undefined): string {
  if (!label) return "";
  if (typeof label === "string") return label;
  const keys = Object.keys(label);
  return keys.length ? label[keys[0]] : "";
}

export function FoliateReader({ bookId, onBack }: Props) {
  const { captureRef, flushPassages, recordingError } = useReadingPassages(bookId);
  const readingLocationRef = useRef<FoliateRelocateDetail | null>(null);
  captureRef.current = () => {
    const detail = readingLocationRef.current;
    const range = detail?.range;
    const root = range?.startContainer.ownerDocument?.body;
    if (!range || !root || !detail?.cfi || !root.contains(range.startContainer)) return [];
    const passage = passageFromRange(root, range);
    if (!passage.text.trim()) return [];
    return [{ ...passage, section: detail.cfi.split("!")[0], anchor: detail.cfi }];
  };

  const hostRef = useRef<HTMLDivElement>(null);
  const viewRef = useRef<FoliateViewElement | null>(null);
  const [bookTitle, setBookTitle] = useState("");
  const [author, setAuthor] = useState("");
  const [format, setFormat] = useState("");
  const bookFormatRef = useRef("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [theme, setThemeState] = useState<ReaderTheme>(() => getReaderTheme());
  const [fontSize, setFontSizeState] = useState(() => getReaderFontSize());
  const [lineHeight, setLineHeightState] = useState(() => getReaderLineHeight());
  const [showToc, setShowToc] = useState(true);
  const [activeTool, setActiveTool] = useState<ReaderToolId | null>(null);
  const [toc, setToc] = useState<FoliateTocItem[]>([]);
  const [currentHref, setCurrentHref] = useState<string | null>(null);
  const [progress, setProgress] = useState(0);
  const [annotations, setAnnotations] = useState<Annotation[]>([]);
  const [searchQuery, setSearchQuery] = useState("");
  const [searchCaseInsensitive, setSearchCaseInsensitiveState] = useState(() =>
    getSearchCaseInsensitive(),
  );
  const [searchWholeWord, setSearchWholeWordState] = useState(() => getSearchWholeWord());
  const [searchHits, setSearchHits] = useState<Array<{ label: string; cfi: string; excerpt: string }>>(
    [],
  );
  const [searching, setSearching] = useState(false);
  const [searchError, setSearchError] = useState<string | null>(null);
  const [selectionAnchor, setSelectionAnchor] = useState<SelectionAnchor | null>(null);
  const [annotationColor, setAnnotationColor] = useState<AnnotationColorId>(DEFAULT_ANNOTATION_COLOR);
  const [annotationMarkType, setAnnotationMarkType] = useState<AnnotationMarkType>(
    DEFAULT_ANNOTATION_MARK_TYPE,
  );
  const [noteDraft, setNoteDraft] = useState("");
  const [flow, setFlowState] = useState<ReaderFlow>(() => getReaderFlow());
  const [editingNoteId, setEditingNoteId] = useState<string | null>(null);
  const [editingNoteText, setEditingNoteText] = useState("");
  const [exportMessage, setExportMessage] = useState<string | null>(null);
  const [lookupResult, setLookupResult] = useState<DictResult | null>(null);
  const [lookupLoading, setLookupLoading] = useState(false);
  const [lookupError, setLookupError] = useState<string | null>(null);
  const [chapters, setChapters] = useState<Chapter[]>([]);
  const suppressProgressRef = useRef(false);
  const suppressProgressTimerRef = useRef<number | null>(null);
  const activeTocRef = useRef<HTMLButtonElement>(null);
  const foliateAnnotationsRef = useRef<FoliateStoredAnnotation[]>([]);
  const teardownAnnotationsRef = useRef<(() => void) | null>(null);

  const resolveSelectionCfi = useCallback((view: FoliateViewElement): string | null => {
    const contents = view.renderer?.getContents() ?? [];
    for (const { doc, index } of contents) {
      const sel = doc.getSelection();
      if (!sel || sel.isCollapsed) continue;
      return view.getCFI(index, sel.getRangeAt(0));
    }
    return null;
  }, []);

  const clearSelection = useCallback(() => {
    setSelectionAnchor(null);
    setNoteDraft("");
    setLookupResult(null);
    setLookupError(null);
    const contents = viewRef.current?.renderer?.getContents() ?? [];
    for (const { doc } of contents) {
      doc.getSelection()?.removeAllRanges();
    }
  }, []);

  const readCurrentSelection = useCallback((): SelectionAnchor | null => {
    const contents = viewRef.current?.renderer?.getContents() ?? [];
    for (const { doc } of contents) {
      const sel = doc.getSelection();
      if (!sel || sel.isCollapsed) continue;
      const anchor = readSelectionAnchor(() => sel.getRangeAt(0), doc);
      if (anchor) return anchor;
    }
    return null;
  }, []);

  const handleLookup = useCallback(async () => {
    const anchor = readCurrentSelection();
    if (!anchor) return;
    const word = extractLookupWord(anchor.text);
    if (!word) return;
    setLookupLoading(true);
    setLookupError(null);
    setLookupResult(null);
    try {
      const result = await lookupWord(word);
      setLookupResult(result);
    } catch (e) {
      setLookupError(String(e));
    } finally {
      setLookupLoading(false);
    }
  }, [readCurrentSelection]);

  const syncSelectionFromDocument = useCallback(() => {
    const anchor = readCurrentSelection();
    if (!anchor) {
      setSelectionAnchor(null);
      setLookupResult(null);
      setLookupError(null);
      return;
    }
    setSelectionAnchor(anchor);
    setLookupResult(null);
    setLookupError(null);
  }, [readCurrentSelection]);

  const shouldSuppressProgress = useCallback((view: FoliateViewElement | null) => {
    return !shouldPersistReadingProgress({
      suppressProgress: suppressProgressRef.current,
      hasActiveTextSelection: hasActiveTextSelection(view),
    });
  }, []);

  const attachSelectionProgressGuards = useCallback(
    (doc: Document, view: FoliateViewElement) => {
      const flagged = doc as Document & { __readbookSelectionGuards?: boolean };
      if (flagged.__readbookSelectionGuards) return;
      flagged.__readbookSelectionGuards = true;

      const refreshSuppressFlag = () => {
        suppressProgressRef.current = hasActiveTextSelection(view);
      };

      doc.addEventListener("pointerdown", () => {
        suppressProgressRef.current = true;
      });
      doc.addEventListener("pointerup", () => {
        if (suppressProgressTimerRef.current != null) {
          window.clearTimeout(suppressProgressTimerRef.current);
        }
        suppressProgressTimerRef.current = window.setTimeout(() => {
          refreshSuppressFlag();
          suppressProgressTimerRef.current = null;
        }, SELECTION_PROGRESS_SUPPRESS_MS);
      });
      doc.addEventListener("selectionchange", refreshSuppressFlag);
    },
    [],
  );

  const applyStyles = useCallback((view: FoliateViewElement) => {
    view.renderer?.setStyles?.(buildReaderCss({ lineHeight, fontSize, theme }));
    const renderer = view.renderer as { render?: () => void } | undefined;
    requestAnimationFrame(() => renderer?.render?.());
  }, [fontSize, lineHeight, theme]);

  const restoreAnnotations = useCallback(async (view: FoliateViewElement, items: Annotation[]) => {
    const { Overlayer } = await loadFoliateOverlayer();
    foliateAnnotationsRef.current = toFoliateAnnotations(items);
    teardownAnnotationsRef.current?.();
    teardownAnnotationsRef.current = setupFoliateAnnotationRestore(
      view,
      () => foliateAnnotationsRef.current,
      (detail) => {
        const markType = detail.annotation.mark_type ?? DEFAULT_ANNOTATION_MARK_TYPE;
        const drawFn = resolveOverlayerDraw(
          Overlayer as Parameters<typeof resolveOverlayerDraw>[0],
          markType,
        );
        detail.draw(drawFn, { color: getAnnotationDrawColor(detail.annotation.color ?? "yellow") });
      },
    );
  }, []);

  useEffect(() => {
    if (!showToc || !currentHref) return;
    requestAnimationFrame(() => {
      activeTocRef.current?.scrollIntoView({ block: "nearest", behavior: "smooth" });
    });
  }, [currentHref, showToc]);

  useEffect(() => {
    let view: FoliateViewElement | null = null;
    let cancelled = false;
    let resizeObserver: ResizeObserver | null = null;

    void (async () => {
      setLoading(true);
      setError(null);
      try {
        await loadFoliateView();
        const [state, bytes, anns] = await Promise.all([
          getReaderState(bookId),
          readBookFile(bookId),
          getAnnotations(bookId),
        ]);
        if (cancelled) return;

        setBookTitle(state.book.title);
        setAuthor(formatAuthor(state.book.author));
        setFormat(state.book.format.toUpperCase());
        bookFormatRef.current = state.book.format.toLowerCase();
        setAnnotations(anns);
        setChapters(state.chapters);

        const file = new File([Uint8Array.from(bytes)], `${state.book.title}.${state.book.format}`, {
          type: "application/octet-stream",
        });

        view = document.createElement("foliate-view");
        view.className = "foliate-view-host";
        view.style.display = "block";
        view.style.width = "100%";
        view.style.height = "100%";
        hostRef.current?.appendChild(view);
        viewRef.current = view;

        await view.open(file);
        if (cancelled) return;

        const resolvedToc = resolveBookToc(view, state.book.format);
        setToc(resolvedToc);
        await restoreAnnotations(view, anns);

        const renderer = view.renderer;
        renderer?.setAttribute?.("flow", flow);
        renderer?.setAttribute?.("max-inline-size", String(PAGINATED_MAX_INLINE_SIZE));
        renderer?.setAttribute?.("margin", "0");
        applyPaginatorColumnLayout(renderer, hostRef.current?.clientWidth ?? 0);

        view.addEventListener("relocate", (event) => {
          if (shouldSuppressProgress(view)) return;

          const detail = (event as CustomEvent<FoliateRelocateDetail>).detail;
          readingLocationRef.current = detail;
          const fmt = bookFormatRef.current;
          const pageCount = view?.book?.sections?.length ?? 0;
          const progressValue =
            detail.fraction && detail.fraction > 0
              ? detail.fraction
              : pageCount > 0 && detail.index != null
                ? (detail.index + 1) / pageCount
                : 0;

          setProgress(progressValue);
          setCurrentHref(resolveActiveTocHref(detail, resolvedToc, fmt));
          void saveReadingProgress({
            book_id: bookId,
            progress: progressValue,
            cfi: detail.cfi ?? null,
            page_index: fmt === "pdf" && detail.index != null ? detail.index : null,
          });
        });

        view.addEventListener("load", (event) => {
          const detail = (event as CustomEvent<{ doc?: Document }>).detail;
          const doc = detail?.doc ?? view?.renderer?.getContents()?.[0]?.doc;
          if (!doc || !view) return;
          attachSelectionProgressGuards(doc, view);
          const finalizeSelection = () => {
            requestAnimationFrame(syncSelectionFromDocument);
          };
          doc.addEventListener("mouseup", finalizeSelection);
          doc.addEventListener("keyup", (e) => {
            if (e.shiftKey || e.key === "Shift") finalizeSelection();
          });
        });

        applyStyles(view);

        const fmt = bookFormatRef.current;
        const pageCount = view.book?.sections?.length ?? 0;
        if (fmt === "pdf") {
          const initialPage = resolvePdfInitialPage(
            state.book.progress,
            pageCount,
            state.book.current_anchor,
          );
          if (initialPage != null) {
            await view.goTo(initialPage);
          } else {
            await view.init({ showTextStart: true });
          }
        } else {
          await view.init({
            lastLocation: state.initial_cfi ?? undefined,
            showTextStart: !state.initial_cfi,
          });
        }

        const relayout = () => {
          const r = view?.renderer as { render?: () => void } | undefined;
          r?.render?.();
        };

        requestAnimationFrame(() => {
          relayout();
          requestAnimationFrame(relayout);
        });

        const host = hostRef.current;
        if (host) {
          resizeObserver = new ResizeObserver((entries) => {
            const width = entries[0]?.contentRect.width ?? host.clientWidth;
            applyPaginatorColumnLayout(view?.renderer, width);
            relayout();
          });
          resizeObserver.observe(host);
        }
      } catch (e) {
        if (!cancelled) setError(String(e));
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();

    return () => {
      cancelled = true;
      readingLocationRef.current = null;
      if (suppressProgressTimerRef.current != null) {
        window.clearTimeout(suppressProgressTimerRef.current);
      }
      resizeObserver?.disconnect();
      teardownAnnotationsRef.current?.();
      teardownAnnotationsRef.current = null;
      view?.close();
      view?.remove();
      viewRef.current = null;
    };
  }, [bookId, restoreAnnotations, syncSelectionFromDocument, attachSelectionProgressGuards, shouldSuppressProgress]);

  useEffect(() => {
    const view = viewRef.current;
    if (view) applyStyles(view);
  }, [applyStyles]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.tagName === "SELECT" ||
          target.isContentEditable)
      ) {
        return;
      }

      const view = viewRef.current;
      if (!view) return;

      if (event.key === "ArrowLeft" || event.key === "h") {
        event.preventDefault();
        void view.goLeft();
      } else if (event.key === "ArrowRight" || event.key === "l") {
        event.preventDefault();
        void view.goRight();
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const applyFlow = useCallback((nextFlow: ReaderFlow) => {
    const view = viewRef.current;
    if (!view?.renderer) return;
    if (view.renderer.getAttribute("flow") === nextFlow) return;
    view.renderer.setAttribute("flow", nextFlow);
    if (nextFlow === "paginated") {
      applyPaginatorColumnLayout(view.renderer, hostRef.current?.clientWidth ?? 0);
    }
  }, []);

  const setFlow = useCallback(
    (nextFlow: ReaderFlow) => {
      setFlowState(nextFlow);
      setReaderFlow(nextFlow);
      applyFlow(nextFlow);
    },
    [applyFlow],
  );

  const setTheme = useCallback((nextTheme: ReaderTheme) => {
    setThemeState(nextTheme);
    setReaderTheme(nextTheme);
  }, []);

  const setFontSize = useCallback((nextSize: number) => {
    setFontSizeState(nextSize);
    setReaderFontSize(nextSize);
  }, []);

  const setLineHeight = useCallback((nextHeight: number) => {
    setLineHeightState(nextHeight);
    setReaderLineHeight(nextHeight);
  }, []);

  const setSearchCaseInsensitive = useCallback((value: boolean) => {
    setSearchCaseInsensitiveState(value);
    persistSearchCaseInsensitive(value);
  }, []);

  const setSearchWholeWord = useCallback((value: boolean) => {
    setSearchWholeWordState(value);
    persistSearchWholeWord(value);
  }, []);

  useEffect(() => {
    applyFlow(flow);
  }, [applyFlow, flow]);

  const handleApplyAnnotation = async () => {
    const view = viewRef.current;
    if (!view || !selectionAnchor) return;

    const cfi = resolveSelectionCfi(view);
    if (!cfi) return;

    const created = await createAnnotation({
      book_id: bookId,
      anchor_type: "cfi",
      anchor_value: cfi,
      color: annotationColor,
      mark_type: annotationMarkType,
      selected_text: selectionAnchor.text,
      note_text: noteDraft.trim() || null,
    });

    await view.addAnnotation({
      value: cfi,
      color: annotationColor,
      mark_type: annotationMarkType,
      note: noteDraft.trim() || undefined,
    });

    const stored: FoliateStoredAnnotation = {
      value: cfi,
      color: annotationColor,
      mark_type: annotationMarkType,
      note: noteDraft.trim() || undefined,
    };
    foliateAnnotationsRef.current = [
      stored,
      ...foliateAnnotationsRef.current.filter((item) => item.value !== cfi),
    ];

    setAnnotations((prev) => [created, ...prev]);
    clearSelection();
  };

  const collectSearchHits = async (view: FoliateViewElement, query: string) => {
    const hits: Array<{ label: string; cfi: string; excerpt: string }> = [];
    for await (const result of view.search({
      query,
      matchCase: !searchCaseInsensitive,
      matchWholeWords: searchWholeWord,
    })) {
      if (result === "done") break;
      const item = result as {
        label?: unknown;
        subitems?: Array<{ cfi: string; excerpt: unknown }>;
      };
      if (item.subitems) {
        const label = formatSearchLabel(item.label);
        for (const sub of item.subitems) {
          hits.push({
            label,
            cfi: sub.cfi,
            excerpt: formatSearchExcerpt(sub.excerpt),
          });
        }
      }
    }
    return hits;
  };

  const handleSearch = async () => {
    const view = viewRef.current;
    if (!view || !searchQuery.trim()) return;
    setSearching(true);
    setSearchError(null);
    setSearchHits([]);
    view.clearSearch();
    try {
      setSearchHits(await collectSearchHits(view, searchQuery.trim()));
    } catch (e) {
      setSearchError(String(e));
    } finally {
      setSearching(false);
    }
  };

  const jumpToQuote = async (quote: string) => {
    const view = viewRef.current;
    const needle = quote.trim().slice(0, 120);
    if (!view || !needle) return;
    setSearching(true);
    setSearchError(null);
    view.clearSearch();
    try {
      const hits = await collectSearchHits(view, needle);
      if (hits[0]) {
        await view.select(hits[0].cfi);
      }
    } catch (e) {
      setSearchError(String(e));
    } finally {
      setSearching(false);
    }
  };

  const jumpToCitation = async (citation: Citation) => {
    await jumpToQuote(citationJumpQuote(citation));
  };

  const jumpToAnnotation = async (ann: Annotation) => {
    const view = viewRef.current;
    if (!view || ann.anchor_type !== "cfi") return;
    await view.select(ann.anchor_value);
  };

  const handleSaveNote = async (ann: Annotation) => {
    const updated = await updateAnnotation({
      id: ann.id,
      note_text: editingNoteText.trim() || null,
    });
    setAnnotations((prev) => prev.map((a) => (a.id === ann.id ? updated : a)));
    setEditingNoteId(null);
    setEditingNoteText("");
  };

  const handleDeleteAnnotation = async (ann: Annotation, event?: { stopPropagation: () => void }) => {
    event?.stopPropagation();
    const view = viewRef.current;
    await deleteAnnotation(ann.id);
    if (view && ann.anchor_type === "cfi") {
      await view.deleteAnnotation({ value: ann.anchor_value });
      foliateAnnotationsRef.current = foliateAnnotationsRef.current.filter(
        (item) => item.value !== ann.anchor_value,
      );
    }
    setAnnotations((prev) => prev.filter((a) => a.id !== ann.id));
  };

  const handleExportAnnotations = async () => {
    setExportMessage(null);
    try {
      const path = await exportAnnotationsMarkdown(bookId);
      if (path) setExportMessage(`已导出至 ${path}`);
    } catch (e) {
      setExportMessage(String(e));
    }
  };

  const flatToc = flattenToc(toc);

  if (error) {
    return (
      <div className="reader-shell">
        <header className="reader-toolbar">
          <button type="button" className="reader-back-btn" onClick={onBack}>
            ← 书架
          </button>
        </header>
        <div className="banner error">{error}</div>
      </div>
    );
  }

  return (
    <div className={`reader-shell theme-${theme} foliate-reader`}>
      <header className="reader-toolbar">
        <button type="button" className="reader-back-btn" onClick={onBack}>
          ← 书架
        </button>
        <div className="reader-title">
          <strong>{bookTitle || formatLabel(viewRef.current?.book?.metadata?.title)}</strong>
          <span className="reader-title-meta">
            {author} · {format}
          </span>
        </div>
        <div className="reader-controls">
          <div className="reader-toolbar-group">
            <button
              type="button"
              className={`reader-chrome-btn${showToc ? " active" : ""}`}
              onClick={() => setShowToc((v) => !v)}
            >
              目录
            </button>
          </div>
          <span className="reader-toolbar-divider" aria-hidden="true" />
          <ReaderToolsBar
            active={activeTool}
            onChange={setActiveTool}
            counts={{ annotations: annotations.length }}
          />
          <span className="reader-toolbar-divider" aria-hidden="true" />
          <RendererSettingsPanel
            theme={theme}
            fontSize={fontSize}
            lineHeight={lineHeight}
            flow={flow}
            onThemeChange={setTheme}
            onFontSizeChange={setFontSize}
            onLineHeightChange={setLineHeight}
            onFlowChange={setFlow}
            typographyDisabled={format === "PDF"}
            typographyDisabledReason="扫描版 PDF 不支持调整字号与行距"
          />
        </div>
      </header>

      <div className="reader-body">
        {showToc && (
          <aside className="reader-sidebar reader-sidebar-left">
            <h3>目录{flatToc.length === 0 ? "" : ` (${flatToc.length})`}</h3>
            {flatToc.length === 0 ? (
              <p className="muted">本书没有可用目录</p>
            ) : (
            <ul className="toc-list">
              {flatToc.map((item) => (
                <li key={item.href}>
                  <button
                    type="button"
                    ref={currentHref === item.href ? activeTocRef : undefined}
                    className={currentHref === item.href ? "toc-item active" : "toc-item"}
                    style={{ paddingLeft: `${12 + item.depth * 14}px` }}
                    onClick={() => {
                      const view = viewRef.current;
                      if (view) void navigateToTocHref(view, item.href);
                    }}
                  >
                    {item.label}
                  </button>
                </li>
              ))}
            </ul>
            )}
          </aside>
        )}

        <section className="reader-main foliate-main">
          {selectionAnchor && (
            <SelectionToolbar
              anchor={selectionAnchor}
              color={annotationColor}
              markType={annotationMarkType}
              noteDraft={noteDraft}
              onColorChange={setAnnotationColor}
              onMarkTypeChange={setAnnotationMarkType}
              onNoteChange={setNoteDraft}
              onApply={() => void handleApplyAnnotation()}
              onLookup={() => void handleLookup()}
              onDismiss={clearSelection}
            />
          )}

          {selectionAnchor && (lookupLoading || lookupResult || lookupError) && (
            <WordLookupPanel
              anchorRect={selectionAnchor.rect}
              result={lookupResult}
              loading={lookupLoading}
              error={lookupError}
              onClose={() => {
                setLookupResult(null);
                setLookupError(null);
              }}
            />
          )}

          {loading && <div className="empty foliate-loading">正在打开书籍…</div>}
          <div ref={hostRef} className="foliate-host" />

          <footer className="reader-footer">
            <button type="button" className="btn secondary" onClick={() => void viewRef.current?.goLeft()}>
              上一页
            </button>
            <span>{Math.round(progress * 100)}%</span>
            <button type="button" className="btn secondary" onClick={() => void viewRef.current?.goRight()}>
              下一页
            </button>
          </footer>
        </section>

        {activeTool === "search" && (
          <ReaderToolPanel active="search" onClose={() => setActiveTool(null)}>
            <SearchPanel
              query={searchQuery}
              searching={searching}
              error={searchError}
              caseInsensitive={searchCaseInsensitive}
              wholeWord={searchWholeWord}
              onQueryChange={setSearchQuery}
              onCaseInsensitiveChange={setSearchCaseInsensitive}
              onWholeWordChange={setSearchWholeWord}
              onSearch={() => void handleSearch()}
            >
              <ul className="hit-list">
                {searchHits.map((hit, index) => (
                  <li key={`${hit.cfi}-${index}`}>
                    <button
                      type="button"
                      className="hit-item"
                      onClick={() => void viewRef.current?.select(hit.cfi)}
                    >
                      <strong>{hit.label}</strong>
                      <span>{hit.excerpt}</span>
                    </button>
                  </li>
                ))}
              </ul>
            </SearchPanel>
          </ReaderToolPanel>
        )}

        {activeTool === "ai" && (
          <ReaderToolPanel active="ai" onClose={() => setActiveTool(null)}>
            <AIChatPanel
              bookId={bookId}
              onJumpToCitation={(citation) => void jumpToCitation(citation)}
            />
          </ReaderToolPanel>
        )}

        {activeTool === "summary" && (
          <ReaderToolPanel active="summary" onClose={() => setActiveTool(null)}>
            {recordingError && <p className="banner error">{recordingError}</p>}
            <SummaryPanel bookId={bookId} chapters={chapters} onBeforeGenerate={flushPassages} onOpenSource={(anchor) => { void viewRef.current?.goTo(anchor); }} />
          </ReaderToolPanel>
        )}

        {activeTool === "mindmap" && (
          <ReaderToolPanel active="mindmap" onClose={() => setActiveTool(null)}>
            <MindmapPanel bookId={bookId} />
          </ReaderToolPanel>
        )}

        {activeTool === "notes" && (
          <ReaderToolPanel active="notes" onClose={() => setActiveTool(null)}>
            <NotesPanel
              bookId={bookId}
              selectionAnchor={selectionAnchor}
              onJumpToQuote={(quote) => void jumpToQuote(quote)}
            />
          </ReaderToolPanel>
        )}

        {activeTool === "annotations" && (
          <ReaderToolPanel active="annotations" onClose={() => setActiveTool(null)}>
            <div className="sidebar-block">
              <div className="sidebar-block-header">
                <h3>标注 ({annotations.length})</h3>
                <button type="button" className="btn link" onClick={() => void handleExportAnnotations()}>
                  导出
                </button>
              </div>
              {exportMessage && <p className="muted export-message">{exportMessage}</p>}
              <ul className="annotation-list">
                {annotations.map((ann) => (
                  <li
                    key={ann.id}
                    className={`annotation-item${ann.anchor_type === "cfi" ? " clickable" : ""} color-${ann.color}`}
                    onClick={() => {
                      if (ann.anchor_type === "cfi") void jumpToAnnotation(ann);
                    }}
                    onKeyDown={(e) => {
                      if (ann.anchor_type === "cfi" && (e.key === "Enter" || e.key === " ")) {
                        void jumpToAnnotation(ann);
                      }
                    }}
                    role={ann.anchor_type === "cfi" ? "button" : undefined}
                    tabIndex={ann.anchor_type === "cfi" ? 0 : undefined}
                  >
                    <p>{ann.selected_text}</p>
                    {ann.note_text && editingNoteId !== ann.id && (
                      <p className="annotation-note">{ann.note_text}</p>
                    )}
                    {editingNoteId === ann.id && (
                      <textarea
                        className="note-editor"
                        value={editingNoteText}
                        rows={3}
                        onClick={(e) => e.stopPropagation()}
                        onChange={(e) => setEditingNoteText(e.target.value)}
                      />
                    )}
                    <div className="annotation-actions" onClick={(e) => e.stopPropagation()}>
                      {editingNoteId === ann.id ? (
                        <button
                          type="button"
                          className="btn link"
                          onClick={() => void handleSaveNote(ann)}
                        >
                          保存
                        </button>
                      ) : (
                        <button
                          type="button"
                          className="btn link"
                          onClick={() => {
                            setEditingNoteId(ann.id);
                            setEditingNoteText(ann.note_text ?? "");
                          }}
                        >
                          笔记
                        </button>
                      )}
                      <button
                        type="button"
                        className="btn link"
                        onClick={(e) => void handleDeleteAnnotation(ann, e)}
                      >
                        删除
                      </button>
                    </div>
                  </li>
                ))}
              </ul>
            </div>
          </ReaderToolPanel>
        )}
      </div>
    </div>
  );
}
