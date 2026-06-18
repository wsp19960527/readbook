import { useCallback, useEffect, useMemo, useState } from "react";
import type { ReadingStats } from "../../types";
import { formatInvokeError } from "../../lib/invoke-error";
import {
  buildCalendarGrid,
  formatDuration,
  formatProgress,
  heatLevel,
  maxDailySeconds,
  WEEKDAY_LABELS,
} from "../../lib/reading-stats";
import { getReadingStats } from "../../lib/tauri";

interface Props {
  onOpenBook?: (bookId: string) => void;
}

export function ReadingStatsPage({ onOpenBook }: Props) {
  const [stats, setStats] = useState<ReadingStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const data = await getReadingStats({ days: 90 });
      setStats(data);
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const calendar = useMemo(
    () => (stats ? buildCalendarGrid(stats.daily, 12) : []),
    [stats],
  );
  const peakSeconds = useMemo(
    () => (stats ? maxDailySeconds(stats.daily) : 0),
    [stats],
  );

  return (
    <div className="page stats-page">
      <header className="stats-header">
        <div>
          <h1 className="stats-title">阅读统计</h1>
          <p className="stats-subtitle">
            {loading ? "加载中…" : "最近 90 天 · 仅在阅读器打开时计时"}
          </p>
        </div>
        <button type="button" className="btn ghost" disabled={loading} onClick={() => void refresh()}>
          刷新
        </button>
      </header>

      {error && <p className="error-banner">{error}</p>}

      {stats && (
        <>
          <div className="stats-cards">
            <article className="stats-card">
              <span className="stats-card-label">今日阅读</span>
              <strong className="stats-card-value">{formatDuration(stats.today_seconds)}</strong>
            </article>
            <article className="stats-card">
              <span className="stats-card-label">本周累计</span>
              <strong className="stats-card-value">{formatDuration(stats.week_seconds)}</strong>
            </article>
            <article className="stats-card">
              <span className="stats-card-label">连续天数</span>
              <strong className="stats-card-value">{stats.streak_days} 天</strong>
            </article>
            <article className="stats-card">
              <span className="stats-card-label">总阅读时长</span>
              <strong className="stats-card-value">{formatDuration(stats.total_seconds)}</strong>
            </article>
          </div>

          <section className="stats-section">
            <h2 className="stats-section-title">阅读日历</h2>
            <div className="stats-calendar">
              <div className="stats-calendar-labels" aria-hidden="true">
                {WEEKDAY_LABELS.map((label) => (
                  <span key={label}>{label}</span>
                ))}
              </div>
              <div className="stats-calendar-grid">
                {calendar.map((row, rowIndex) => (
                  <div key={rowIndex} className="stats-calendar-row">
                    {row.map((cell) => (
                      <span
                        key={cell.date || `${rowIndex}-${cell.seconds}`}
                        className={`stats-calendar-cell level-${heatLevel(cell.seconds, peakSeconds)}${cell.inRange ? "" : " future"}`}
                        title={
                          cell.date
                            ? `${cell.date} · ${formatDuration(cell.seconds)}`
                            : undefined
                        }
                      />
                    ))}
                  </div>
                ))}
              </div>
            </div>
            <p className="stats-calendar-hint">颜色越深表示当日阅读时间越长</p>
          </section>

          <section className="stats-section">
            <h2 className="stats-section-title">按书统计</h2>
            {stats.by_book.length === 0 ? (
              <p className="stats-empty">暂无阅读记录，打开书籍开始阅读后会自动统计。</p>
            ) : (
              <ul className="stats-book-list">
                {stats.by_book.map((book) => (
                  <li key={book.book_id}>
                    <button
                      type="button"
                      className="stats-book-item"
                      onClick={() => onOpenBook?.(book.book_id)}
                    >
                      <div className="stats-book-main">
                        <strong>{book.title}</strong>
                        <span>{formatDuration(book.seconds)}</span>
                      </div>
                      <div className="stats-book-progress">
                        <div className="stats-progress-track">
                          <div
                            className="stats-progress-fill"
                            style={{ width: formatProgress(book.progress) }}
                          />
                        </div>
                        <span>{formatProgress(book.progress)}</span>
                      </div>
                    </button>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </>
      )}
    </div>
  );
}
