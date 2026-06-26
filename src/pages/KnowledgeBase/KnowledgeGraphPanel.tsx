import { useCallback, useEffect, useMemo, useState } from "react";
import type { Book, GetNoteGraphFilter, GraphData, GraphNode, Note } from "../../types";
import { formatInvokeError } from "../../lib/invoke-error";
import { NOTE_LINK_TYPES, stripNodePrefix } from "../../lib/note-graph";
import { getNoteGraph, getNotes, linkNotes } from "../../lib/tauri";
import { NoteGraphView } from "./NoteGraphView";

interface Props {
  books: Book[];
  activeBookId: string | null;
}

export function KnowledgeGraphPanel({ books, activeBookId }: Props) {
  const [graph, setGraph] = useState<GraphData | null>(null);
  const [notes, setNotes] = useState<Note[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [selectedNodeId, setSelectedNodeId] = useState<string | null>(null);
  const [sourceId, setSourceId] = useState("");
  const [targetId, setTargetId] = useState("");
  const [linkType, setLinkType] = useState("reference");
  const [linking, setLinking] = useState(false);
  const [includeAnnotations, setIncludeAnnotations] = useState(true);

  const filter = useMemo<GetNoteGraphFilter>(
    () => ({
      book_id: activeBookId,
      include_annotations: includeAnnotations,
      depth: 2,
    }),
    [activeBookId, includeAnnotations],
  );

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [graphData, noteList] = await Promise.all([
        getNoteGraph(filter),
        getNotes(activeBookId ? { book_id: activeBookId } : {}),
      ]);
      setGraph(graphData);
      setNotes(noteList);
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setLoading(false);
    }
  }, [filter, activeBookId]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const selectedNode = useMemo(
    () => graph?.nodes.find((node) => node.id === selectedNodeId) ?? null,
    [graph, selectedNodeId],
  );

  const handleCreateLink = async () => {
    if (!sourceId || !targetId) return;
    setLinking(true);
    setError(null);
    try {
      await linkNotes({
        source_id: sourceId,
        target_id: targetId,
        link_type: linkType,
      });
      setSourceId("");
      setTargetId("");
      await refresh();
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setLinking(false);
    }
  };

  const handleSelectNode = (nodeId: string | null) => {
    setSelectedNodeId(nodeId);
    if (!nodeId?.startsWith("note:")) return;
    const rawId = stripNodePrefix(nodeId);
    if (!sourceId) {
      setSourceId(rawId);
    } else if (!targetId && rawId !== sourceId) {
      setTargetId(rawId);
    }
  };

  const bookLabel =
    activeBookId != null
      ? books.find((book) => book.id === activeBookId)?.title ?? "当前书籍"
      : "全部书籍";

  return (
    <section className="kb-graph-panel">
      <div className="kb-graph-toolbar">
        <div>
          <h2 className="kb-graph-title">笔记图谱</h2>
          <p className="muted kb-graph-subtitle">
            {bookLabel} · {graph?.nodes.length ?? 0} 节点 · {graph?.edges.length ?? 0} 关系
          </p>
        </div>
        <div className="kb-graph-toolbar-actions">
          <label className="kb-graph-toggle">
            <input
              type="checkbox"
              checked={includeAnnotations}
              onChange={(e) => setIncludeAnnotations(e.target.checked)}
            />
            包含标注
          </label>
          <button type="button" className="btn ghost" disabled={loading} onClick={() => void refresh()}>
            刷新
          </button>
        </div>
      </div>

      {error && <p className="error-banner">{error}</p>}

      {loading ? (
        <div className="kb-graph-empty muted">加载图谱…</div>
      ) : !graph || graph.nodes.length === 0 ? (
        <div className="kb-graph-empty">
          <p className="muted">暂无笔记或标注可展示。在阅读器中添加笔记，或使用 `[[另一篇笔记标题]]` 建立双链。</p>
        </div>
      ) : (
        <div className="kb-graph-layout">
          <NoteGraphView data={graph} onSelectNode={handleSelectNode} />
          <aside className="kb-graph-sidebar">
            <h3 className="kb-graph-sidebar-title">节点与链接</h3>
            {selectedNode ? (
              <NodeSummary node={selectedNode} />
            ) : (
              <p className="muted">点击节点查看详情；连续点击两个笔记可填入链接表单。</p>
            )}

            <div className="kb-graph-link-form">
              <h4>手动建立链接</h4>
              <label>
                源笔记
                <select value={sourceId} onChange={(e) => setSourceId(e.target.value)}>
                  <option value="">选择笔记</option>
                  {notes.map((note) => (
                    <option key={note.id} value={note.id}>
                      {note.title}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                目标笔记
                <select value={targetId} onChange={(e) => setTargetId(e.target.value)}>
                  <option value="">选择笔记</option>
                  {notes.map((note) => (
                    <option key={note.id} value={note.id}>
                      {note.title}
                    </option>
                  ))}
                </select>
              </label>
              <label>
                关系类型
                <select value={linkType} onChange={(e) => setLinkType(e.target.value)}>
                  {NOTE_LINK_TYPES.map((option) => (
                    <option key={option.id} value={option.id}>
                      {option.label}
                    </option>
                  ))}
                </select>
              </label>
              <button
                type="button"
                className="btn secondary"
                disabled={linking || !sourceId || !targetId}
                onClick={() => void handleCreateLink()}
              >
                {linking ? "创建中…" : "创建链接"}
              </button>
            </div>
          </aside>
        </div>
      )}
    </section>
  );
}

function NodeSummary({ node }: { node: GraphNode }) {
  return (
    <div className="kb-graph-node-summary">
      <span className={`kb-kind kb-kind-${node.node_type === "note" ? "note" : "annotation"}`}>
        {node.node_type === "book" ? "书籍" : node.node_type === "note" ? "笔记" : "标注"}
      </span>
      <strong>{node.label}</strong>
      {node.book_title && <p className="muted">来自 {node.book_title}</p>}
      {node.preview && <p className="kb-graph-node-preview">{node.preview}</p>}
    </div>
  );
}
