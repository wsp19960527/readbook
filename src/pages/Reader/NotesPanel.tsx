import { useCallback, useEffect, useState } from "react";
import type { Note } from "../../types";
import { deriveNoteTitle, tiptapDocToPlainText, parseTiptapDoc } from "../../lib/notes/tiptap-doc";
import { parseNoteQuoteAnchor } from "../../lib/reader/annotation-nav";
import type { SelectionAnchor } from "../../lib/annotations";
import {
  createNote,
  deleteNote,
  exportNotesMarkdown,
  getNotes,
  updateNote,
} from "../../lib/tauri";
import { newNoteContentJson, NoteEditor } from "./NoteEditor";

interface Props {
  bookId: string;
  selectionAnchor?: SelectionAnchor | null;
  onJumpToQuote?: (quote: string) => void;
}

export function NotesPanel({ bookId, selectionAnchor, onJumpToQuote }: Props) {
  const [notes, setNotes] = useState<Note[]>([]);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [draftJson, setDraftJson] = useState(newNoteContentJson());
  const [saving, setSaving] = useState(false);
  const [exportMessage, setExportMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const activeNote = notes.find((n) => n.id === activeId) ?? null;

  const loadNotes = useCallback(async () => {
    setError(null);
    try {
      const list = await getNotes({ book_id: bookId });
      setNotes(list);
    } catch (e) {
      setError(String(e));
    }
  }, [bookId]);

  useEffect(() => {
    void loadNotes();
  }, [loadNotes]);

  const handleCreate = async () => {
    setSaving(true);
    setError(null);
    try {
      const anchor = selectionAnchor
        ? JSON.stringify({ quote: selectionAnchor.text })
        : null;
      const doc = parseTiptapDoc(newNoteContentJson());
      if (selectionAnchor?.text) {
        doc.content = [
          {
            type: "paragraph",
            content: [{ type: "text", text: selectionAnchor.text }],
          },
          ...(doc.content ?? []),
        ];
      }
      const contentJson = JSON.stringify(doc);
      const created = await createNote({
        book_id: bookId,
        anchor,
        title: selectionAnchor?.text
          ? deriveNoteTitle(doc, selectionAnchor.text.slice(0, 40))
          : undefined,
        content_json: contentJson,
      });
      setNotes((prev) => [created, ...prev]);
      setActiveId(created.id);
      setDraftJson(created.content_json);
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleSelect = (note: Note) => {
    setActiveId(note.id);
    setDraftJson(note.content_json);
  };

  const handleSave = async () => {
    if (!activeId) return;
    setSaving(true);
    setError(null);
    try {
      const doc = parseTiptapDoc(draftJson);
      const updated = await updateNote({
        id: activeId,
        content_json: draftJson,
        title: deriveNoteTitle(doc),
      });
      setNotes((prev) => prev.map((n) => (n.id === updated.id ? updated : n)));
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleDelete = async (noteId: string) => {
    if (!window.confirm("确定删除这条笔记？")) return;
    await deleteNote(noteId);
    setNotes((prev) => prev.filter((n) => n.id !== noteId));
    if (activeId === noteId) {
      setActiveId(null);
      setDraftJson(newNoteContentJson());
    }
  };

  const handleExport = async () => {
    setExportMessage(null);
    try {
      const path = await exportNotesMarkdown(bookId);
      if (path) setExportMessage(`已导出至 ${path}`);
    } catch (e) {
      setExportMessage(String(e));
    }
  };

  return (
    <div className="sidebar-block notes-panel">
      <div className="reader-panel-toolbar">
        <span className="reader-panel-meta">{notes.length} 条笔记</span>
        <div className="reader-panel-toolbar-actions">
          <button
            type="button"
            className="reader-panel-btn"
            onClick={() => void handleExport()}
          >
            导出
          </button>
          <button
            type="button"
            className="reader-panel-btn primary"
            disabled={saving}
            onClick={() => void handleCreate()}
          >
            {saving ? "创建中…" : "新建"}
          </button>
        </div>
      </div>

      {exportMessage && <p className="muted export-message">{exportMessage}</p>}
      {error && <p className="banner error">{error}</p>}

      {notes.length === 0 ? (
        <p className="reader-panel-empty">选中正文后可带引用创建笔记，也可直接新建空白笔记。</p>
      ) : (
      <ul className="notes-list">
        {notes.map((note) => {
          const quote = parseNoteQuoteAnchor(note.anchor);
          const canJump = Boolean(quote && onJumpToQuote);
          return (
          <li key={note.id} className="notes-list-row">
            <button
              type="button"
              className={activeId === note.id ? "notes-list-item active" : "notes-list-item"}
              onClick={() => handleSelect(note)}
              onDoubleClick={() => {
                if (quote && onJumpToQuote) onJumpToQuote(quote);
              }}
              title={canJump ? "双击跳转到原文" : undefined}
            >
              <strong>{note.title}</strong>
              <span>{tiptapDocToPlainText(parseTiptapDoc(note.content_json)).slice(0, 60)}</span>
            </button>
            <div className="notes-list-row-actions">
              {canJump && (
                <button
                  type="button"
                  className="reader-panel-btn"
                  onClick={() => onJumpToQuote?.(quote!)}
                >
                  原文
                </button>
              )}
              <button
                type="button"
                className="reader-panel-btn danger"
                onClick={() => void handleDelete(note.id)}
              >
                删除
              </button>
            </div>
          </li>
          );
        })}
      </ul>
      )}

      {activeNote && (
        <div className="notes-editor-block">
          <NoteEditor contentJson={draftJson} onChange={setDraftJson} />
          <button
            type="button"
            className="btn primary notes-save"
            disabled={saving}
            onClick={() => void handleSave()}
          >
            {saving ? "保存中…" : "保存笔记"}
          </button>
        </div>
      )}
    </div>
  );
}
