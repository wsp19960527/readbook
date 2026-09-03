import { useReadingPassages } from "../../hooks/useReadingPassages";
import { visiblePassages } from "../../lib/reader/reading-passages";
import { useCallback, useEffect, useRef, useState } from "react";
import type { Annotation, Chapter, Citation, DictResult, ReaderTheme, SearchHit } from "../../types";
import {
  DEFAULT_ANNOTATION_COLOR,
  DEFAULT_ANNOTATION_MARK_TYPE,
  readSelectionAnchor,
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
import { citationJumpQuote } from "../../lib/ai/citations";
import { extractLookupWord } from "../../lib/lookup-word";
import {
  getReaderFontSize,
  getReaderLineHeight,
  getReaderTheme,
  getSearchCaseInsensitive,
  getSearchWholeWord,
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
import {
  calcChapterProgress,
  createAnnotation,
  deleteAnnotation,
  exportAnnotationsMarkdown,
  formatAuthor,
  getAnnotations,
  getChapterContent,
  getReaderState,
  lookupWord,
  rebuildBookContent,
  saveReadingProgress,
  searchInBook,
} from "../../lib/tauri";
import {
  buildTextHighlightHtml,
  escapeHtml,
  scrollToSearchHit,
} from "../../lib/reader/search-highlight";
import {
  resolveAnnotationChapterId,
  resolveAnnotationHighlight,
  findQuoteOffset,
} from "../../lib/reader/annotation-nav";

interface Props {
  bookId: string;
  onBack: () => void;
}

export function TxtReader({ bookId, onBack }: Props) {
  const contentRef = useRef<HTMLDivElement>(null);
  const [bookTitle, setBookTitle] = useState("");
  const [author, setAuthor] = useState("");
  const [format, setFormat] = useState("");
  const [chapters, setChapters] = useState<Chapter[]>([]);
  const [chapterIndex, setChapterIndex] = useState(0);
  const [html, setHtml] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [theme, setThemeState] = useState<ReaderTheme>(() => getReaderTheme());
  const [fontSize, setFontSizeState] = useState(() => getReaderFontSize());
  const [lineHeight, setLineHeightState] = useState(() => getReaderLineHeight());
  const [showToc, setShowToc] = useState(true);
  const [activeTool, setActiveTool] = useState<ReaderToolId | null>(null);
  const [annotations, setAnnotations] = useState<Annotation[]>([]);
  const [searchQuery, setSearchQuery] = useState("");
  const [searchCaseInsensitive, setSearchCaseInsensitiveState] = useState(() =>
    getSearchCaseInsensitive(),
  );
  const [searchWholeWord, setSearchWholeWordState] = useState(() => getSearchWholeWord());
  const [searchHits, setSearchHits] = useState<SearchHit[]>([]);
  const [searching, setSearching] = useState(false);
  const [searchError, setSearchError] = useState<string | null>(null);
  const [selectionAnchor, setSelectionAnchor] = useState<SelectionAnchor | null>(null);
  const [annotationColor, setAnnotationColor] = useState<AnnotationColorId>(DEFAULT_ANNOTATION_COLOR);
  const [annotationMarkType, setAnnotationMarkType] = useState<AnnotationMarkType>(
    DEFAULT_ANNOTATION_MARK_TYPE,
  );
  const [noteDraft, setNoteDraft] = useState("");
  const [rebuilding, setRebuilding] = useState(false);
  const [exportMessage, setExportMessage] = useState<string | null>(null);
  const [lookupResult, setLookupResult] = useState<DictResult | null>(null);
  const [lookupLoading, setLookupLoading] = useState(false);
  const [lookupError, setLookupError] = useState<string | null>(null);

  const currentChapter = chapters[chapterIndex];
  const { captureRef, flushPassages, recordingError } = useReadingPassages(bookId);
  captureRef.current = () => {
    if (loading || !currentChapter || !contentRef.current) return [];
    return visiblePassages(contentRef.current).map((passage) => ({
      ...passage, section: currentChapter.id, anchor: currentChapter.id,
    }));
  };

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

  const loadChapter = useCallback(
    async (
      index: number,
      chapterList: Chapter[],
      highlight?: { offset: number; length: number },
    ) => {
      const chapter = chapterList[index];
      if (!chapter) return;
      setLoading(true);
      setError(null);
      try {
        const content = await getChapterContent(chapter.id);
        if (highlight) {
          setHtml(buildTextHighlightHtml(content.text, highlight.offset, highlight.length));
        } else {
          setHtml(content.html ?? `<pre>${escapeHtml(content.text)}</pre>`);
        }
        await saveReadingProgress({
          book_id: bookId,
          chapter_id: chapter.id,
          progress: calcChapterProgress(index, chapterList.length),
        });
      } catch (e) {
        setError(String(e));
      } finally {
        setLoading(false);
      }
    },
    [bookId],
  );

  useEffect(() => {
    void (async () => {
      setLoading(true);
      setError(null);
      try {
        const state = await getReaderState(bookId);
        if (state.chapters.length === 0) {
          setError("该书尚未解析章节，请点击下方按钮重新解析。");
          return;
        }
        setBookTitle(state.book.title);
        setAuthor(formatAuthor(state.book.author));
        setFormat(state.book.format.toUpperCase());
        setChapters(state.chapters);
        const initialIndex = state.initial_chapter_id
          ? Math.max(
              0,
              state.chapters.findIndex((c) => c.id === state.initial_chapter_id),
            )
          : 0;
        setChapterIndex(initialIndex);
        const anns = await getAnnotations(bookId);
        setAnnotations(anns);
        await loadChapter(initialIndex, state.chapters);
      } catch (e) {
        setError(String(e));
        setLoading(false);
      }
    })();
  }, [bookId, loadChapter]);

  useEffect(() => {
    if (!loading && html?.includes("search-hit")) {
      scrollToSearchHit(contentRef.current);
    }
  }, [loading, html]);

  const goChapter = async (index: number) => {
    if (index < 0 || index >= chapters.length) return;
    setChapterIndex(index);
    await loadChapter(index, chapters);
  };

  const handleMouseUp = () => {
    const sel = window.getSelection();
    if (!sel || sel.isCollapsed) {
      setSelectionAnchor(null);
      setLookupResult(null);
      setLookupError(null);
      return;
    }
    const anchor = readSelectionAnchor(() => sel.getRangeAt(0));
    setSelectionAnchor(anchor);
    setLookupResult(null);
    setLookupError(null);
  };

  const clearSelection = () => {
    setSelectionAnchor(null);
    setNoteDraft("");
    setLookupResult(null);
    setLookupError(null);
    window.getSelection()?.removeAllRanges();
  };

  const handleLookup = async () => {
    const sel = window.getSelection();
    if (!sel || sel.isCollapsed) return;
    const anchor = readSelectionAnchor(() => sel.getRangeAt(0));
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
  };

  const handleApplyAnnotation = async () => {
    if (!selectionAnchor || !currentChapter) return;
    const anchor = JSON.stringify({
      chapter_id: currentChapter.id,
      quote: selectionAnchor.text,
    });
    const created = await createAnnotation({
      book_id: bookId,
      chapter_id: currentChapter.id,
      anchor_type: "text_quote",
      anchor_value: anchor,
      color: annotationColor,
      mark_type: annotationMarkType,
      selected_text: selectionAnchor.text,
      note_text: noteDraft.trim() || null,
    });
    setAnnotations((prev) => [created, ...prev]);
    clearSelection();
  };

  const handleSearch = async () => {
    if (!searchQuery.trim()) return;
    setSearching(true);
    setSearchError(null);
    setSearchHits([]);
    try {
      const hits = await searchInBook(bookId, searchQuery, {
        case_insensitive: searchCaseInsensitive,
        whole_word: searchWholeWord,
      });
      setSearchHits(hits);
    } catch (e) {
      setSearchError(String(e));
    } finally {
      setSearching(false);
    }
  };

  const jumpToHit = async (hit: SearchHit, query = searchQuery) => {
    const index = chapters.findIndex((c) => c.id === hit.chapter_id);
    if (index < 0) return;
    const matchLen = query.trim().length;
    if (index === chapterIndex) {
      const content = await getChapterContent(hit.chapter_id);
      setHtml(buildTextHighlightHtml(content.text, hit.match_offset, matchLen));
      requestAnimationFrame(() => scrollToSearchHit(contentRef.current));
      return;
    }
    setChapterIndex(index);
    await loadChapter(index, chapters, { offset: hit.match_offset, length: matchLen });
  };

  const jumpToAnnotation = async (ann: Annotation) => {
    const chapterId = resolveAnnotationChapterId(ann) ?? ann.chapter_id;
    if (!chapterId) return;
    const index = chapters.findIndex((c) => c.id === chapterId);
    if (index < 0) return;

    const content = await getChapterContent(chapterId);
    const highlight = resolveAnnotationHighlight(content.text, ann);

    if (highlight) {
      if (index === chapterIndex) {
        setHtml(buildTextHighlightHtml(content.text, highlight.offset, highlight.length));
        requestAnimationFrame(() => scrollToSearchHit(contentRef.current));
        return;
      }
      setChapterIndex(index);
      await loadChapter(index, chapters, highlight);
      return;
    }

    if (index !== chapterIndex) {
      setChapterIndex(index);
      await loadChapter(index, chapters);
    }
  };

  const jumpToQuote = async (quote: string) => {
    const needle = quote.trim().slice(0, 120);
    if (!needle) return;
    setSearching(true);
    setSearchError(null);
    try {
      const hits = await searchInBook(bookId, needle, {
        case_insensitive: searchCaseInsensitive,
        whole_word: false,
      });
      if (hits[0]) {
        await jumpToHit(hits[0], needle);
      }
    } catch (e) {
      setSearchError(String(e));
    } finally {
      setSearching(false);
    }
  };

  const jumpToCitation = async (citation: Citation) => {
    const quote = citationJumpQuote(citation);
    const index = chapters.findIndex((c) => c.id === citation.chapter_id);
    if (index < 0) {
      await jumpToQuote(quote);
      return;
    }
    const content = await getChapterContent(citation.chapter_id);
    const offset = findQuoteOffset(content.text, quote);
    if (offset >= 0) {
      if (index === chapterIndex) {
        setHtml(buildTextHighlightHtml(content.text, offset, quote.length));
        requestAnimationFrame(() => scrollToSearchHit(contentRef.current));
        return;
      }
      setChapterIndex(index);
      await loadChapter(index, chapters, { offset, length: quote.length });
      return;
    }
    await jumpToQuote(quote);
  };

  const handleDeleteAnnotation = async (id: string, event?: { stopPropagation: () => void }) => {
    event?.stopPropagation();
    await deleteAnnotation(id);
    setAnnotations((prev) => prev.filter((a) => a.id !== id));
  };

  const handleRebuild = async () => {
    if (
      !window.confirm(
        "重新解析将清除现有章节与标注，并从头生成目录。是否继续？",
      )
    ) {
      return;
    }
    setRebuilding(true);
    setError(null);
    try {
      await rebuildBookContent(bookId);
      window.location.reload();
    } catch (e) {
      setError(String(e));
      setRebuilding(false);
    }
  };

  const handleExportAnnotations = async () => {
    setExportMessage(null);
    try {
      const path = await exportAnnotationsMarkdown(bookId);
      if (path) {
        setExportMessage(`已导出至 ${path}`);
      }
    } catch (e) {
      setExportMessage(String(e));
    }
  };

  if (error && chapters.length === 0) {
    return (
      <div className="reader-shell">
        <header className="reader-toolbar">
          <button type="button" className="reader-back-btn" onClick={onBack}>
            ← 书架
          </button>
        </header>
        <div className="empty reader-rebuild-prompt">
          <div className="banner error">{error}</div>
          <button
            type="button"
            className="btn primary"
            disabled={rebuilding}
            onClick={() => void handleRebuild()}
          >
            {rebuilding ? "解析中…" : "重新解析章节"}
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className={`reader-shell theme-${theme}`}>
      <header className="reader-toolbar">
        <button type="button" className="reader-back-btn" onClick={onBack}>
          ← 书架
        </button>
        <div className="reader-title">
          <strong>{bookTitle}</strong>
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
            onThemeChange={setTheme}
            onFontSizeChange={setFontSize}
            onLineHeightChange={setLineHeight}
          />
        </div>
      </header>

      <div className="reader-body">
        {showToc && (
          <aside className="reader-sidebar reader-sidebar-left">
            <h3>目录</h3>
            <ul className="toc-list">
              {chapters.map((ch, idx) => (
                <li key={ch.id}>
                  <button
                    type="button"
                    className={idx === chapterIndex ? "toc-item active" : "toc-item"}
                    onClick={() => void goChapter(idx)}
                  >
                    {ch.title}
                  </button>
                </li>
              ))}
            </ul>
          </aside>
        )}

        <section className="reader-main">
          {recordingError && <p className="banner error">{recordingError}</p>}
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

          {loading ? (
            <div className="empty">加载章节…</div>
          ) : (
            <div
              ref={contentRef}
              className="reader-content"
              style={{ fontSize: `${fontSize}px`, lineHeight }}
              onMouseUp={handleMouseUp}
              dangerouslySetInnerHTML={{ __html: html ?? "" }}
            />
          )}

          <footer className="reader-footer">
            <button
              type="button"
              className="btn secondary"
              disabled={chapterIndex <= 0}
              onClick={() => void goChapter(chapterIndex - 1)}
            >
              上一章
            </button>
            <span>
              {chapterIndex + 1} / {chapters.length}
              {currentChapter ? ` · ${currentChapter.title}` : ""}
            </span>
            <button
              type="button"
              className="btn secondary"
              disabled={chapterIndex >= chapters.length - 1}
              onClick={() => void goChapter(chapterIndex + 1)}
            >
              下一章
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
                {searchHits.map((hit) => (
                  <li key={`${hit.chapter_id}-${hit.match_offset}`}>
                    <button type="button" className="hit-item" onClick={() => void jumpToHit(hit)}>
                      <strong>{hit.chapter_title}</strong>
                      <span>{hit.snippet}</span>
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
            <SummaryPanel
              onBeforeGenerate={flushPassages}
              onOpenSource={(anchor, quote) => {
                void (async () => {
                  const index = chapters.findIndex((c) => c.id === anchor);
                  if (index < 0) return;
                  const content = await getChapterContent(anchor);
                  const offset = findQuoteOffset(content.text, quote);
                  setChapterIndex(index);
                  await loadChapter(index, chapters, offset >= 0 ? { offset, length: quote.length } : undefined);
                })().catch((error) => setError(String(error)));
              }}
              bookId={bookId}
              chapters={chapters}
              currentChapterId={currentChapter?.id}
              currentChapterTitle={currentChapter?.title}
            />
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
                <button
                  type="button"
                  className="btn link"
                  onClick={() => void handleExportAnnotations()}
                >
                  导出
                </button>
              </div>
              {exportMessage && <p className="muted export-message">{exportMessage}</p>}
              <ul className="annotation-list">
                {annotations.map((ann) => (
                  <li
                    key={ann.id}
                    className={`annotation-item clickable color-${ann.color}`}
                    onClick={() => void jumpToAnnotation(ann)}
                    onKeyDown={(e) => {
                      if (e.key === "Enter" || e.key === " ") void jumpToAnnotation(ann);
                    }}
                    role="button"
                    tabIndex={0}
                  >
                    <p>{ann.selected_text}</p>
                    {ann.note_text && <p className="annotation-note">{ann.note_text}</p>}
                    <button
                      type="button"
                      className="btn link"
                      onClick={(e) => void handleDeleteAnnotation(ann.id, e)}
                    >
                      删除
                    </button>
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
