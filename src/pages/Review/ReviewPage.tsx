import { useCallback, useEffect, useState } from "react";
import type { ReviewCardWithBook } from "../../types";
import { formatInvokeError } from "../../lib/invoke-error";
import { formatNextReview, REVIEW_QUALITY_OPTIONS, sourceTypeLabel } from "../../lib/review";
import {
  generateReviewCards,
  getReviewCards,
  getReviewQueueSummary,
  submitReview,
} from "../../lib/tauri";

export function ReviewPage() {
  const [cards, setCards] = useState<ReviewCardWithBook[]>([]);
  const [summary, setSummary] = useState<{ due: number; total: number } | null>(null);
  const [activeIndex, setActiveIndex] = useState(0);
  const [revealed, setRevealed] = useState(false);
  const [loading, setLoading] = useState(true);
  const [generating, setGenerating] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [doneMessage, setDoneMessage] = useState<string | null>(null);

  const activeCard = cards[activeIndex] ?? null;

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    setDoneMessage(null);
    try {
      const [queue, dueCards] = await Promise.all([
        getReviewQueueSummary(),
        getReviewCards({ due_only: true, limit: 50 }),
      ]);
      setSummary({ due: queue.due_count, total: queue.total_count });
      setCards(dueCards);
      setActiveIndex(0);
      setRevealed(false);
      if (dueCards.length === 0) {
        setDoneMessage("今日复习已完成，或暂无到期卡片。");
      }
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const handleGenerate = async () => {
    setGenerating(true);
    setError(null);
    try {
      const created = await generateReviewCards({});
      await refresh();
      if (created === 0) {
        setDoneMessage("没有新的标注或摘要可生成卡片（可能已全部生成过）。");
      }
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setGenerating(false);
    }
  };

  const handleRate = async (quality: number) => {
    if (!activeCard || submitting) return;
    setSubmitting(true);
    setError(null);
    try {
      await submitReview({ card_id: activeCard.id, quality });
      const next = cards.filter((card) => card.id !== activeCard.id);
      setCards(next);
      setActiveIndex(0);
      setRevealed(false);
      if (next.length === 0) {
        const queue = await getReviewQueueSummary();
        setSummary({ due: queue.due_count, total: queue.total_count });
        setDoneMessage("本轮复习完成！");
      }
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="page review-page">
      <header className="review-header">
        <div>
          <h1 className="review-title">今日复习</h1>
          <p className="review-subtitle">
            {loading
              ? "加载中…"
              : summary
                ? `到期 ${summary.due} 张 · 共 ${summary.total} 张卡片 · SM-2 间隔重复`
                : "从标注与摘要自动生成复习卡片"}
          </p>
        </div>
        <div className="review-header-actions">
          <button type="button" className="btn ghost" disabled={loading} onClick={() => void refresh()}>
            刷新
          </button>
          <button
            type="button"
            className="btn primary"
            disabled={generating}
            onClick={() => void handleGenerate()}
          >
            {generating ? "生成中…" : "从书库生成卡片"}
          </button>
        </div>
      </header>

      {error && <p className="error-banner">{error}</p>}

      {activeCard ? (
        <div className="review-session">
          <div className="review-card-meta">
            <span className="review-source">{sourceTypeLabel(activeCard.source_type)}</span>
            <span className="review-book">{activeCard.book_title}</span>
            <span className="review-progress">
              {activeIndex + 1} / {cards.length}
            </span>
          </div>

          <article className={`review-flip-card${revealed ? " revealed" : ""}`}>
            <div className="review-card-face review-card-front">
              <h2 className="review-card-label">{revealed ? "答案" : "问题"}</h2>
              <p className="review-card-text">{revealed ? activeCard.back : activeCard.front}</p>
            </div>
          </article>

          {!revealed ? (
            <button
              type="button"
              className="btn primary review-reveal-btn"
              onClick={() => setRevealed(true)}
            >
              显示答案
            </button>
          ) : (
            <div className="review-rate-row">
              <p className="review-rate-hint">回忆程度如何？</p>
              <div className="review-rate-buttons">
                {REVIEW_QUALITY_OPTIONS.map((option) => (
                  <button
                    key={option.quality}
                    type="button"
                    className="review-rate-btn"
                    disabled={submitting}
                    onClick={() => void handleRate(option.quality)}
                  >
                    <strong>{option.label}</strong>
                    <span>{option.hint}</span>
                  </button>
                ))}
              </div>
              <p className="review-next-hint">
                下次复习：{formatNextReview(activeCard.next_review)}
              </p>
            </div>
          )}
        </div>
      ) : (
        !loading && (
          <div className="review-empty">
            <p className="review-empty-title">{doneMessage ?? "暂无到期卡片"}</p>
            <p className="review-empty-hint">
              先在阅读器中添加标注或生成摘要，再点击「从书库生成卡片」。
            </p>
          </div>
        )
      )}
    </div>
  );
}
