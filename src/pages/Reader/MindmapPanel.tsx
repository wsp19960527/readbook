import { useCallback, useEffect, useMemo, useState } from "react";
import type { Mindmap } from "../../types";
import { formatInvokeError, withTimeout } from "../../lib/invoke-error";
import {
  countMindmapNodes,
  formatMindmapGeneratedAt,
  parseMindmapTree,
} from "../../lib/mindmap";
import { generateBookMindmap, getBookMindmap, getSettings } from "../../lib/tauri";
import { MarkmapView } from "./MarkmapView";

const MINDMAP_TIMEOUT_MS = 180_000;

interface Props {
  bookId: string;
}

export function MindmapPanel({ bookId }: Props) {
  const [mindmap, setMindmap] = useState<Mindmap | null>(null);
  const [loading, setLoading] = useState(false);
  const [generating, setGenerating] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [apiKeyConfigured, setApiKeyConfigured] = useState<boolean | null>(null);

  const tree = useMemo(
    () => (mindmap ? parseMindmapTree(mindmap.content_json) : null),
    [mindmap],
  );
  const nodeCount = tree ? countMindmapNodes(tree) : 0;

  useEffect(() => {
    void getSettings()
      .then((settings) => setApiKeyConfigured(Boolean(settings.llm_api_key.trim())))
      .catch(() => setApiKeyConfigured(false));
  }, []);

  const loadMindmap = useCallback(async () => {
    setError(null);
    try {
      const existing = await getBookMindmap(bookId);
      setMindmap(existing);
    } catch (e) {
      setError(formatInvokeError(e));
    }
  }, [bookId]);

  useEffect(() => {
    setLoading(true);
    void loadMindmap().finally(() => setLoading(false));
  }, [loadMindmap]);

  const handleGenerate = async () => {
    setGenerating(true);
    setError(null);
    try {
      const created = await withTimeout(
        generateBookMindmap({ book_id: bookId }),
        MINDMAP_TIMEOUT_MS,
        "思维导图生成超时，请稍后重试",
      );
      setMindmap(created);
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setGenerating(false);
    }
  };

  const handleRefresh = () => {
    setLoading(true);
    void loadMindmap().finally(() => setLoading(false));
  };

  return (
    <div className="sidebar-block mindmap-panel">
      <div className="reader-panel-toolbar">
        <div className="reader-panel-toolbar-start">
          <span className="reader-panel-meta">
            {mindmap ? `${nodeCount} 个节点 · ${formatMindmapGeneratedAt(mindmap.created_at)}` : "暂无导图"}
          </span>
          <button
            type="button"
            className="reader-panel-link-btn"
            disabled={loading}
            onClick={handleRefresh}
          >
            {loading ? "刷新中…" : "刷新"}
          </button>
        </div>
        <div className="reader-panel-toolbar-actions">
          <button
            type="button"
            className="reader-panel-btn primary"
            disabled={generating}
            onClick={() => void handleGenerate()}
          >
            {generating ? "生成中…" : mindmap ? "重新生成" : "生成导图"}
          </button>
        </div>
      </div>

      {error && <p className="banner error">{error}</p>}

      {apiKeyConfigured === false && (
        <p className="banner error">
          未检测到已保存的 API Key，请前往「设置」填写后点击「保存设置」。
        </p>
      )}

      {!mindmap || !tree ? (
        <p className="reader-panel-empty">
          {apiKeyConfigured
            ? "点击「生成导图」基于章节结构与生成的摘要，一键构建书籍思维导图。"
            : "配置并保存百炼按量计费 API Key（sk- 开头）后可生成思维导图。"}
        </p>
      ) : (
        <MarkmapView contentJson={mindmap.content_json} />
      )}
    </div>
  );
}
