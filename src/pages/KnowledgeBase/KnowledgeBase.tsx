import { useCallback, useEffect, useMemo, useState } from "react";
import type {
  Book,
  KnowledgeExportFormat,
  KnowledgeItem,
  KnowledgeKind,
  KnowledgeViewMode,
  Tag,
} from "../../types";
import {
  buildKnowledgeFilterInput,
  bookOptionsFromItems,
  countByKind,
  filterKnowledgeByQuery,
  formatKnowledgeDate,
  groupKnowledgeByBook,
  knowledgeKindLabel,
  viewModeLabel,
} from "../../lib/knowledge";
import {
  exportFormatLabel,
  formatExportResultMessage,
  KNOWLEDGE_EXPORT_FORMATS,
} from "../../lib/knowledge-export";
import { exportKnowledge, getBooks, getKnowledgeItems, getTags } from "../../lib/tauri";
import { KnowledgeGraphPanel } from "./KnowledgeGraphPanel";

interface Props {
  onOpenBook: (bookId: string) => void;
}

type KindFilter = KnowledgeKind | "all";

export function KnowledgeBase({ onOpenBook }: Props) {
  const [items, setItems] = useState<KnowledgeItem[]>([]);
  const [books, setBooks] = useState<Book[]>([]);
  const [tags, setTags] = useState<Tag[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [viewMode, setViewMode] = useState<KnowledgeViewMode>("timeline");
  const [activeTagId, setActiveTagId] = useState<string | null>(null);
  const [activeBookId, setActiveBookId] = useState<string | null>(null);
  const [kindFilter, setKindFilter] = useState<KindFilter>("all");
  const [exportFormat, setExportFormat] = useState<KnowledgeExportFormat>("markdown");
  const [exporting, setExporting] = useState(false);
  const [exportMessage, setExportMessage] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const kind = kindFilter === "all" ? null : kindFilter;
      const filter = buildKnowledgeFilterInput({
        bookId: activeBookId,
        tagId: activeTagId,
        kind,
      });
      const [list, bookList, tagList] = await Promise.all([
        getKnowledgeItems(filter),
        getBooks(),
        getTags(),
      ]);
      setItems(list);
      setBooks(bookList);
      setTags(tagList);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [activeBookId, activeTagId, kindFilter]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const filteredItems = useMemo(
    () => filterKnowledgeByQuery(items, searchQuery),
    [items, searchQuery],
  );

  const groupedItems = useMemo(
    () => groupKnowledgeByBook(filteredItems),
    [filteredItems],
  );

  const bookOptions = useMemo(
    () => bookOptionsFromItems(items, books),
    [items, books],
  );

  const stats = useMemo(() => countByKind(filteredItems), [filteredItems]);

  const handleOpenItem = (item: KnowledgeItem) => {
    if (item.book_id) {
      onOpenBook(item.book_id);
    }
  };

  const handleExport = async () => {
    setExporting(true);
    setExportMessage(null);
    try {
      const kind = kindFilter === "all" ? null : kindFilter;
      const filter = buildKnowledgeFilterInput({
        bookId: activeBookId,
        tagId: activeTagId,
        kind,
      });
      const result = await exportKnowledge({ filter, format: exportFormat });
      if (result) {
        setExportMessage(formatExportResultMessage(result));
      }
    } catch (e) {
      setExportMessage(String(e));
    } finally {
      setExporting(false);
    }
  };

  const activeExportHint = KNOWLEDGE_EXPORT_FORMATS.find((item) => item.id === exportFormat)?.hint;

  const renderItem = (item: KnowledgeItem) => {
    const kindClass = item.kind === "note" ? "note" : "annotation";
    return (
      <article
        key={`${item.kind}-${item.id}`}
        className={`kb-item kb-item-${kindClass}${item.book_id ? " clickable" : ""}`}
        role={item.book_id ? "button" : undefined}
        tabIndex={item.book_id ? 0 : undefined}
        onClick={() => handleOpenItem(item)}
        onKeyDown={(event) => {
          if (item.book_id && (event.key === "Enter" || event.key === " ")) {
            event.preventDefault();
            handleOpenItem(item);
          }
        }}
      >
        <div className="kb-item-head">
          <span className={`kb-kind kb-kind-${kindClass}`}>{knowledgeKindLabel(item.kind)}</span>
          {item.mark_type && (
            <span className="kb-mark-type">{item.mark_type === "highlight" ? "高亮" : item.mark_type}</span>
          )}
          <time className="kb-item-date" dateTime={item.updated_at}>
            {formatKnowledgeDate(item.updated_at)}
          </time>
        </div>
        <h3 className="kb-item-title">{item.title}</h3>
        {item.preview && <p className="kb-item-preview">{item.preview}</p>}
        {item.kind === "note" && item.preview && (
          <details onClick={(event) => event.stopPropagation()} onKeyDown={(event) => event.stopPropagation()}>
            <summary>查看完整笔记</summary>
            <div className="summary-content">{item.preview}</div>
          </details>
        )}
        <div className="kb-item-meta">
          <span className="kb-book-label">
            {item.book_title?.trim() || (item.book_id ? "未知书籍" : "独立笔记")}
          </span>
          {item.color && (
            <span
              className="kb-color-dot"
              style={{ backgroundColor: item.color }}
              aria-hidden="true"
            />
          )}
        </div>
      </article>
    );
  };

  return (
    <div className="page kb-page">
      <header className="kb-header">
        <div>
          <h1 className="kb-title">知识库</h1>
          <p className="kb-subtitle">
            {loading
              ? "加载中…"
              : `${filteredItems.length} 条 · ${stats.notes} 笔记 · ${stats.annotations} 标注`}
          </p>
        </div>
        <div className="kb-header-actions">
          <div className="kb-view-tabs" role="tablist" aria-label="视图模式">
            {(["timeline", "by-book", "graph"] as const).map((mode) => (
              <button
                key={mode}
                type="button"
                role="tab"
                aria-selected={viewMode === mode}
                className={`kb-view-tab${viewMode === mode ? " active" : ""}`}
                onClick={() => setViewMode(mode)}
              >
                {viewModeLabel(mode)}
              </button>
            ))}
          </div>
          {viewMode !== "graph" && (
          <div className="kb-export-bar">
            <label className="kb-export-label" htmlFor="kb-export-format">
              导出
            </label>
            <select
              id="kb-export-format"
              className="kb-export-select"
              value={exportFormat}
              onChange={(event) => setExportFormat(event.target.value as KnowledgeExportFormat)}
              aria-label="导出格式"
            >
              {KNOWLEDGE_EXPORT_FORMATS.map((option) => (
                <option key={option.id} value={option.id}>
                  {option.label}
                </option>
              ))}
            </select>
            <button
              type="button"
              className="btn-secondary kb-export-btn"
              onClick={() => void handleExport()}
              disabled={exporting || loading}
            >
              {exporting ? "导出中…" : `导出${exportFormatLabel(exportFormat)}`}
            </button>
          </div>
          )}
        </div>
      </header>

      {activeExportHint && (
        <p className="kb-export-hint muted">{activeExportHint} · 将应用当前筛选条件</p>
      )}
      {exportMessage && <p className="kb-export-message">{exportMessage}</p>}

      <div className="bookshelf-search kb-search">
        <input
          type="search"
          className="bookshelf-search-input"
          placeholder="搜索标题、内容或书名…"
          value={searchQuery}
          onChange={(event) => setSearchQuery(event.target.value)}
          aria-label="搜索知识库"
        />
        {searchQuery && (
          <button
            type="button"
            className="bookshelf-search-clear"
            aria-label="清除搜索"
            onClick={() => setSearchQuery("")}
          >
            ×
          </button>
        )}
      </div>

      <div className="kb-filters">
        <div className="kb-filter-row" role="group" aria-label="类型筛选">
          {(
            [
              { id: "all", label: "全部" },
              { id: "note", label: "笔记" },
              { id: "annotation", label: "标注" },
            ] as const
          ).map((option) => (
            <button
              key={option.id}
              type="button"
              className={`tag-chip${kindFilter === option.id ? " active" : ""}`}
              onClick={() => setKindFilter(option.id)}
            >
              {option.label}
            </button>
          ))}
        </div>

        {tags.length > 0 && (
          <div className="bookshelf-tag-filter kb-tag-filter">
            <button
              type="button"
              className={`tag-chip${activeTagId === null ? " active" : ""}`}
              onClick={() => setActiveTagId(null)}
            >
              全部标签
            </button>
            {tags.map((tag) => (
              <button
                key={tag.id}
                type="button"
                className={`tag-chip${activeTagId === tag.id ? " active" : ""}`}
                onClick={() => setActiveTagId(activeTagId === tag.id ? null : tag.id)}
              >
                {tag.name}
              </button>
            ))}
          </div>
        )}

        {bookOptions.length > 1 && (
          <div className="kb-book-filter">
            <label className="kb-book-filter-label" htmlFor="kb-book-select">
              按书筛选
            </label>
            <select
              id="kb-book-select"
              className="kb-book-select"
              value={activeBookId ?? ""}
              onChange={(event) => setActiveBookId(event.target.value || null)}
            >
              <option value="">全部书籍</option>
              {bookOptions.map((book) => (
                <option key={book.id} value={book.id}>
                  {book.title}
                </option>
              ))}
            </select>
          </div>
        )}
      </div>

      {error && <p className="error-banner">{error}</p>}

      {!loading && filteredItems.length === 0 && !error && viewMode !== "graph" && (
        <div className="kb-empty">
          <p className="kb-empty-title">暂无内容</p>
          <p className="kb-empty-hint">在阅读器中添加笔记或标注后，会出现在这里。</p>
        </div>
      )}

      {viewMode === "graph" && (
        <KnowledgeGraphPanel books={books} activeBookId={activeBookId} />
      )}

      {viewMode === "timeline" && filteredItems.length > 0 && (
        <div className="kb-list">{filteredItems.map(renderItem)}</div>
      )}

      {viewMode === "by-book" && groupedItems.length > 0 && (
        <div className="kb-groups">
          {groupedItems.map((group) => (
            <section key={group.bookId ?? "__standalone__"} className="kb-group">
              <header className="kb-group-header">
                <h2 className="kb-group-title">{group.bookTitle}</h2>
                <span className="kb-group-count">{group.items.length} 条</span>
                {group.bookId && (
                  <button
                    type="button"
                    className="btn ghost kb-group-open"
                    onClick={() => onOpenBook(group.bookId!)}
                  >
                    打开书籍
                  </button>
                )}
              </header>
              <div className="kb-list">{group.items.map(renderItem)}</div>
            </section>
          ))}
        </div>
      )}
    </div>
  );
}
