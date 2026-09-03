import { useCallback, useEffect, useState } from "react";
import type { Chapter, Summary } from "../../types";
import { formatInvokeError, withTimeout } from "../../lib/invoke-error";
import { generateBookSummary, getBookSummaries, getSettings, getReadingPassages, type ReadingPassage } from "../../lib/tauri";

const SUMMARY_TIMEOUT_MS = 180_000;

interface Props {
  bookId: string;
  onBeforeGenerate?: () => Promise<void>;
  onOpenSource?: (anchor: string, quote: string) => void;
  currentChapterId?: string | null;
  currentChapterTitle?: string | null;
  chapters?: Chapter[];
}

function summaryLabel(summary: Summary, chapters: Chapter[]): string {
  if (summary.summary_type === "reading") return "历次阅读总结";
  if (summary.summary_type === "reading_cumulative") return "本书累计总结";
  if (summary.summary_type === "chapter") {
    const chapter = chapters.find((c) => c.id === summary.chapter_id);
    return chapter ? `章节 · ${chapter.title}` : "章节摘要";
  }
  return "全书摘要";
}

export function SummaryPanel({
  bookId,
  onBeforeGenerate,
  onOpenSource,
  currentChapterId,
  currentChapterTitle,
  chapters = [],
}: Props) {
  const [passages, setPassages] = useState<ReadingPassage[]>([]);
  const [summaries, setSummaries] = useState<Summary[]>([]);
  const [activeId, setActiveId] = useState<string | null>(null);
  const [selectedChapterId, setSelectedChapterId] = useState<string>("");
  const [loading, setLoading] = useState(false);
  const [generating, setGenerating] = useState<"full" | "chapter" | "reading" | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [apiKeyConfigured, setApiKeyConfigured] = useState<boolean | null>(null);

  const chapterIdForSummary = currentChapterId ?? (selectedChapterId || null);
  const activeSummary = summaries.find((s) => s.id === activeId) ?? summaries[0] ?? null;
  const chapterLabel = currentChapterTitle ? "本章" : "章节";

  useEffect(() => {
    if (currentChapterId) {
      setSelectedChapterId(currentChapterId);
    } else if (!selectedChapterId && chapters[0]) {
      setSelectedChapterId(chapters[0].id);
    }
  }, [currentChapterId, chapters, selectedChapterId]);

  useEffect(() => {
    void getSettings()
      .then((settings) => setApiKeyConfigured(Boolean(settings.llm_api_key.trim())))
      .catch(() => setApiKeyConfigured(false));
  }, []);

  const loadSummaries = useCallback(async () => {
    setError(null);
    try {
      const [list, records] = await Promise.all([getBookSummaries(bookId), getReadingPassages(bookId)]);
      setPassages(records);
      setSummaries(list);
    } catch (e) {
      setError(formatInvokeError(e));
    }
  }, [bookId]);

  useEffect(() => {
    void loadSummaries();
  }, [loadSummaries]);

  const handleGenerate = async (type: "full" | "chapter" | "reading") => {
    if (type === "chapter" && !chapterIdForSummary) {
      setError("请先选择或打开某一章节再生成章节摘要。");
      return;
    }
    setGenerating(type);
    setError(null);
    try {
      if (type === "reading") await onBeforeGenerate?.();
      const request = generateBookSummary({
        book_id: bookId,
        summary_type: type,
        chapter_id: type === "chapter" ? chapterIdForSummary : null,
      });
      const created = type === "reading" ? await request : await withTimeout(
        request, SUMMARY_TIMEOUT_MS, "摘要生成超时，请稍后刷新查看结果",
      );
      await loadSummaries();
      setActiveId(created.id);
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setGenerating(null);
    }
  };

  const handleRefresh = () => {
    setLoading(true);
    void loadSummaries().finally(() => setLoading(false));
  };

  return (
    <div className="sidebar-block summary-panel">
      <div className="reader-panel-toolbar">
        <div className="reader-panel-toolbar-start">
          <span className="reader-panel-meta">{summaries.length} 条摘要</span>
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
          <button type="button" className="reader-panel-btn primary" disabled={generating !== null}
            onClick={() => void handleGenerate("reading")}>
            {generating === "reading" ? "整理中…" : "总结已读"}
          </button>
          <button
            type="button"
            className="reader-panel-btn"
            disabled={generating !== null}
            onClick={() => void handleGenerate("full")}
          >
            {generating === "full" ? "生成中…" : "全书"}
          </button>
          <button
            type="button"
            className="reader-panel-btn primary"
            disabled={generating !== null || !chapterIdForSummary}
            title={chapterIdForSummary ? undefined : "需先定位到某一章节"}
            onClick={() => void handleGenerate("chapter")}
          >
            {generating === "chapter" ? "生成中…" : chapterLabel}
          </button>
        </div>
      </div>

      <p className="reader-panel-meta">合并本书多次未整理的阅读内容，结合历史总结核对观点，保存到知识库并更新复习卡片。</p>
      <p className="reader-panel-meta">{passages.filter((p) => !p.summary_id).length} 段待整理 · {passages.length} 段已记录。打开的正文每 2 秒记录一次。</p>
      {generating === "reading" && <p role="status">正在结合历史观点整理，请保持当前阅读器打开。较多内容会分批处理。</p>}
      {passages.length > 0 && (
        <details>
          <summary>已读原文与来源</summary>
          {passages.map((passage) => (
            <div key={passage.id}>
              <button type="button" className="reader-panel-link-btn" disabled={!onOpenSource} onClick={() => onOpenSource?.(passage.anchor, passage.text)}>回到原文 · {passage.created_at.slice(0, 10)}</button>
              <small>[{passage.id}] · {passage.summary_id ? "已整理" : "待整理"}</small>
              <p>{passage.text}</p>
            </div>
          ))}
        </details>
      )}

      {!currentChapterId && chapters.length > 0 && (
        <div className="reader-panel-field">
          <span className="renderer-settings-label">摘要章节</span>
          <select
            className="reader-panel-select"
            value={selectedChapterId}
            onChange={(e) => setSelectedChapterId(e.target.value)}
          >
            {chapters.map((chapter) => (
              <option key={chapter.id} value={chapter.id}>
                {chapter.title}
              </option>
            ))}
          </select>
        </div>
      )}

      {error && <p className="banner error">{error}</p>}

      {apiKeyConfigured === false && (
        <p className="banner error">
          未检测到已保存的 API Key，请前往「设置」填写后点击「保存设置」。
        </p>
      )}

      {summaries.length === 0 ? (
        <p className="reader-panel-empty">
          {apiKeyConfigured
            ? "点击「总结已读」整理多次阅读记录，或选择全书、章节摘要。"
            : "配置并保存百炼按量计费 API Key（sk- 开头）后可生成摘要。"}
        </p>
      ) : (
        <>
          <ul className="summary-list">
            {summaries.map((summary) => (
              <li key={summary.id}>
                <button
                  type="button"
                  className={
                    activeSummary?.id === summary.id
                      ? "summary-list-item active"
                      : "summary-list-item"
                  }
                  onClick={() => setActiveId(summary.id)}
                >
                  <strong>{summaryLabel(summary, chapters)}</strong>
                  <span>{summary.created_at.slice(0, 10)}</span>
                </button>
              </li>
            ))}
          </ul>
          {activeSummary && (
            <div className="summary-content">{activeSummary.content}</div>
          )}
        </>
      )}
    </div>
  );
}
