import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import type { Book, Tag } from "../../types";
import {
  addBookTag,
  deleteBook,
  formatAuthor,
  formatIndexStatus,
  getBooks,
  getTags,
  pickAndImportBooks,
  pickAndImportFolder,
  removeBookTag,
} from "../../lib/tauri";
import { formatImportFolderSummary, importFailureMessages } from "../../lib/folder-import";
import { formatLastReadLabel, filterBooksByQuery } from "../../lib/bookshelf";
import type { BookImportResult } from "../../types";

export interface BookshelfHeaderMeta {
  bookCount: number;
  loading: boolean;
  importing: boolean;
  import: () => void;
  importFolder: () => void;
}

interface Props {
  onOpenBook: (bookId: string) => void;
  onHeaderMeta?: (meta: BookshelfHeaderMeta) => void;
}

export function Bookshelf({ onOpenBook, onHeaderMeta }: Props) {
  const [books, setBooks] = useState<Book[]>([]);
  const [allTags, setAllTags] = useState<Tag[]>([]);
  const [activeTagId, setActiveTagId] = useState<string | null>(null);
  const [loading, setLoading] = useState(true);
  const [importing, setImporting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [tagDrafts, setTagDrafts] = useState<Record<string, string>>({});
  const [tagEditingBookId, setTagEditingBookId] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [importMessage, setImportMessage] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [list, tags] = await Promise.all([
        getBooks(activeTagId ? { tag_id: activeTagId } : {}),
        getTags(),
      ]);
      setBooks(list);
      setAllTags(tags);
    } catch (e) {
      setError(String(e));
    } finally {
      setLoading(false);
    }
  }, [activeTagId]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const handleImport = useCallback(async () => {
    setImporting(true);
    setError(null);
    try {
      const results = await pickAndImportBooks();
      const failed = results.filter((r: BookImportResult) => !r.success);
      if (failed.length > 0) {
        setError(failed.map((f: BookImportResult) => `${f.path}: ${f.error}`).join("\n"));
      }
      await refresh();
    } catch (e) {
      setError(String(e));
    } finally {
      setImporting(false);
    }
  }, [refresh]);

  const handleImportFolder = useCallback(async () => {
    setImporting(true);
    setError(null);
    setImportMessage(null);
    try {
      const result = await pickAndImportFolder();
      if (!result) return;
      setImportMessage(formatImportFolderSummary(result));
      const failures = importFailureMessages(result);
      if (failures) setError(failures);
      await refresh();
    } catch (e) {
      setError(String(e));
    } finally {
      setImporting(false);
    }
  }, [refresh]);

  useEffect(() => {
    let mounted = true;
    let unlisten: (() => void) | undefined;
    void listen("books-imported", () => {
      if (mounted) {
        setImportMessage("监控文件夹检测到新书，已自动导入");
        void refresh();
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      mounted = false;
      unlisten?.();
    };
  }, [refresh]);

  useEffect(() => {
    onHeaderMeta?.({
      bookCount: books.length,
      loading,
      importing,
      import: () => {
        void handleImport();
      },
      importFolder: () => {
        void handleImportFolder();
      },
    });
  }, [books.length, loading, importing, handleImport, handleImportFolder, onHeaderMeta]);

  const handleDelete = async (book: Book, event: { stopPropagation: () => void }) => {
    event.stopPropagation();
    if (!window.confirm(`确定从书架移除「${book.title}」？此操作不可撤销。`)) return;
    try {
      await deleteBook(book.id);
      await refresh();
    } catch (e) {
      setError(String(e));
    }
  };

  const handleAddTag = async (book: Book, event: { stopPropagation: () => void }) => {
    event.stopPropagation();
    const name = (tagDrafts[book.id] ?? "").trim();
    if (!name) return;
    try {
      await addBookTag(book.id, name);
      setTagDrafts((prev) => ({ ...prev, [book.id]: "" }));
      setTagEditingBookId(null);
      await refresh();
    } catch (e) {
      setError(String(e));
    }
  };

  const handleRemoveTag = async (
    book: Book,
    tag: Tag,
    event: { stopPropagation: () => void },
  ) => {
    event.stopPropagation();
    try {
      await removeBookTag(book.id, tag.id);
      await refresh();
    } catch (e) {
      setError(String(e));
    }
  };

  const visibleBooks = filterBooksByQuery(books, searchQuery);
  const searching = searchQuery.trim().length > 0;

  return (
    <div className="page bookshelf-page">
      <div className="bookshelf-search">
        <input
          type="search"
          className="bookshelf-search-input"
          placeholder="搜索书名、作者或标签"
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          aria-label="搜索书架"
        />
        {searching && (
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

      {allTags.length > 0 && (
        <div className="bookshelf-tag-filter">
          <button
            type="button"
            className={activeTagId ? "tag-chip" : "tag-chip active"}
            onClick={() => setActiveTagId(null)}
          >
            全部
          </button>
          {allTags.map((tag) => (
            <button
              key={tag.id}
              type="button"
              className={activeTagId === tag.id ? "tag-chip active" : "tag-chip"}
              style={{ borderColor: tag.color, color: activeTagId === tag.id ? "#fff" : tag.color, background: activeTagId === tag.id ? tag.color : "transparent" }}
              onClick={() => setActiveTagId(tag.id)}
            >
              {tag.name}
            </button>
          ))}
        </div>
      )}

      {importMessage && <div className="banner success">{importMessage}</div>}
      {error && <div className="banner error">{error}</div>}

      {loading ? (
        <div className="empty">加载中…</div>
      ) : books.length === 0 ? (
        <div className="empty">
          <p>{activeTagId ? "该标签下暂无书籍" : "书架还是空的"}</p>
          {!activeTagId && (
            <div className="bookshelf-empty-actions">
              <button type="button" className="btn primary" onClick={() => void handleImport()}>
                导入书籍
              </button>
              <button type="button" className="btn secondary" onClick={() => void handleImportFolder()}>
                导入文件夹
              </button>
            </div>
          )}
        </div>
      ) : visibleBooks.length === 0 ? (
        <div className="empty">
          <p>未找到「{searchQuery.trim()}」相关书籍</p>
          <button type="button" className="btn secondary" onClick={() => setSearchQuery("")}>
            清除搜索
          </button>
        </div>
      ) : (
        <div className="book-grid">
          {visibleBooks.map((book) => {
            const lastRead = formatLastReadLabel(book.updated_at, book.progress);
            return (
              <article
                key={book.id}
                className="book-card clickable"
                role="button"
                tabIndex={0}
                onClick={() => onOpenBook(book.id)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" || e.key === " ") onOpenBook(book.id);
                }}
              >
                <button
                  type="button"
                  className="book-delete btn link"
                  aria-label="删除书籍"
                  onClick={(e) => void handleDelete(book, e)}
                >
                  ×
                </button>
                <div className="book-cover">
                  <span className="book-cover-format">{book.format.toUpperCase()}</span>
                  <h2 className="book-cover-title" title={book.title}>
                    {book.title}
                  </h2>
                </div>
                <div className="book-meta">
                  <p className="book-author">{formatAuthor(book.author)}</p>
                  {book.progress > 0 && (
                    <div className="book-progress" aria-label={`已读 ${Math.round(book.progress * 100)}%`}>
                      <div className="book-progress-track">
                        <div
                          className="book-progress-fill"
                          style={{ width: `${Math.round(book.progress * 100)}%` }}
                        />
                      </div>
                      <span className="book-progress-label">{Math.round(book.progress * 100)}%</span>
                    </div>
                  )}
                  <div className="book-tags">
                    <span className="tag muted">{formatIndexStatus(book.index_status)}</span>
                    {lastRead && <span className="tag muted">{lastRead}</span>}
                  </div>
                  {(book.tags?.length ?? 0) > 0 && (
                    <div className="book-user-tags">
                      {book.tags?.map((tag) => (
                        <span
                          key={tag.id}
                          className="book-user-tag"
                          style={{ borderColor: tag.color, color: tag.color }}
                        >
                          {tag.name}
                          <button
                            type="button"
                            className="book-user-tag-remove"
                            aria-label={`移除标签 ${tag.name}`}
                            onClick={(e) => void handleRemoveTag(book, tag, e)}
                          >
                            ×
                          </button>
                        </span>
                      ))}
                    </div>
                  )}
                  {tagEditingBookId === book.id ? (
                    <form
                      className="book-tag-form"
                      onSubmit={(e) => {
                        e.preventDefault();
                        void handleAddTag(book, e);
                      }}
                      onClick={(e) => e.stopPropagation()}
                    >
                      <input
                        autoFocus
                        value={tagDrafts[book.id] ?? ""}
                        placeholder="标签名称"
                        onChange={(e) =>
                          setTagDrafts((prev) => ({ ...prev, [book.id]: e.target.value }))
                        }
                        onKeyDown={(e) => {
                          if (e.key === "Escape") {
                            e.stopPropagation();
                            setTagEditingBookId(null);
                            setTagDrafts((prev) => ({ ...prev, [book.id]: "" }));
                          }
                        }}
                      />
                      <button type="submit" className="btn link">
                        添加
                      </button>
                      <button
                        type="button"
                        className="btn link muted"
                        onClick={(e) => {
                          e.stopPropagation();
                          setTagEditingBookId(null);
                          setTagDrafts((prev) => ({ ...prev, [book.id]: "" }));
                        }}
                      >
                        取消
                      </button>
                    </form>
                  ) : (
                    <button
                      type="button"
                      className="book-tag-add btn link"
                      onClick={(e) => {
                        e.stopPropagation();
                        setTagEditingBookId(book.id);
                      }}
                    >
                      添加标签
                    </button>
                  )}
                </div>
              </article>
            );
          })}
        </div>
      )}
    </div>
  );
}
