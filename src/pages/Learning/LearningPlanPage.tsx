import { useCallback, useEffect, useState } from "react";
import type {
  LearningGoalWithProgress,
  PlanCadence,
  PlanItemWithBook,
  UserReadingProfile,
} from "../../types";
import { formatInvokeError } from "../../lib/invoke-error";
import {
  cadenceLabel,
  formatPlanDuration,
  formatStudyEstimate,
  groupPlanItemsByPhase,
  planItemStatusLabel,
  planProgressPercent,
  roadmapProgressPercent,
  PLAN_CADENCE_OPTIONS,
  PUBLIC_BOOK_SOURCES,
} from "../../lib/learning-plan";
import {
  createLearningGoal,
  deleteLearningGoal,
  getLearningGoals,
  getPlanItems,
  getUserReadingProfile,
  regenerateLearningPlan,
  updatePlanItem,
} from "../../lib/tauri";

interface Props {
  onOpenBook: (bookId: string) => void;
  onImportBooks?: () => void;
}

export function LearningPlanPage({ onOpenBook, onImportBooks }: Props) {
  const [goals, setGoals] = useState<LearningGoalWithProgress[]>([]);
  const [profile, setProfile] = useState<UserReadingProfile | null>(null);
  const [selectedGoalId, setSelectedGoalId] = useState<string | null>(null);
  const [items, setItems] = useState<PlanItemWithBook[]>([]);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [message, setMessage] = useState<string | null>(null);

  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [targetDate, setTargetDate] = useState("");
  const [cadence, setCadence] = useState<PlanCadence>("daily");
  const [dailyMinutes, setDailyMinutes] = useState(30);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const [goalList, userProfile] = await Promise.all([
        getLearningGoals(),
        getUserReadingProfile(),
      ]);
      setGoals(goalList);
      setProfile(userProfile);
      if (selectedGoalId && !goalList.some((goal) => goal.id === selectedGoalId)) {
        setSelectedGoalId(null);
      }
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setLoading(false);
    }
  }, [selectedGoalId]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  useEffect(() => {
    if (!selectedGoalId) {
      setItems([]);
      return;
    }
    void (async () => {
      try {
        const list = await getPlanItems(selectedGoalId);
        setItems(list);
      } catch (e) {
        setError(formatInvokeError(e));
      }
    })();
  }, [selectedGoalId, goals]);

  const handleCreate = async (event: React.FormEvent) => {
    event.preventDefault();
    if (!title.trim()) return;
    setBusy(true);
    setMessage(null);
    setError(null);
    try {
      const created = await createLearningGoal({
        title: title.trim(),
        description: description.trim() || null,
        target_date: targetDate || null,
        cadence,
        daily_minutes: dailyMinutes,
        generate_plan: true,
      });
      setTitle("");
      setDescription("");
      setTargetDate("");
      setSelectedGoalId(created.id);
      setMessage(`已创建目标「${created.title}」并生成学习路线图`);
      await refresh();
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setBusy(false);
    }
  };

  const handleRegenerate = async (goalId: string) => {
    setBusy(true);
    setError(null);
    try {
      await regenerateLearningPlan(goalId);
      setMessage("已重新生成学习计划");
      await refresh();
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setBusy(false);
    }
  };

  const handleToggleItem = async (item: PlanItemWithBook) => {
    const next = item.status === "done" ? "pending" : "done";
    try {
      await updatePlanItem({ item_id: item.id, status: next });
      if (selectedGoalId) {
        setItems(await getPlanItems(selectedGoalId));
      }
      await refresh();
    } catch (e) {
      setError(formatInvokeError(e));
    }
  };

  const handleDeleteGoal = async (goalId: string) => {
    setBusy(true);
    try {
      await deleteLearningGoal(goalId);
      if (selectedGoalId === goalId) setSelectedGoalId(null);
      await refresh();
    } catch (e) {
      setError(formatInvokeError(e));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="page learning-page">
      <header className="learning-header">
        <div>
          <h1 className="learning-title">学习规划</h1>
          <p className="learning-subtitle">
            {loading ? "加载中…" : "设定目标 · AI 拆解递进路线 · 按步骤推进学习"}
          </p>
        </div>
        <button type="button" className="btn ghost" disabled={loading} onClick={() => void refresh()}>
          刷新
        </button>
      </header>

      {error && <p className="error-banner">{error}</p>}
      {message && <div className="banner success learning-banner">{message}</div>}

      {profile && (
        <section className="learning-profile-card">
          <div className="learning-profile-head">
            <div>
              <h2 className="learning-section-title">AI 阅读画像</h2>
              <p className="muted learning-profile-hint">
                基于书架、学习目标与阅读记忆，问答时自动注入上下文（无需训练模型）。
              </p>
            </div>
          </div>
          <div className="learning-profile-stats">
            <article className="learning-profile-stat">
              <span className="learning-profile-stat-label">累计阅读</span>
              <strong>{profile.total_reading_hours.toFixed(1)} 小时</strong>
            </article>
            <article className="learning-profile-stat">
              <span className="learning-profile-stat-label">当前目标</span>
              <strong>{profile.active_goals.length || "暂无"}</strong>
            </article>
            <article className="learning-profile-stat">
              <span className="learning-profile-stat-label">正在阅读</span>
              <strong>{profile.recent_books.length || "—"}</strong>
            </article>
            <article className="learning-profile-stat">
              <span className="learning-profile-stat-label">已读完</span>
              <strong>{profile.completed_books.length} 本</strong>
            </article>
          </div>
          {(profile.active_goals.length > 0 || profile.recent_books.length > 0) && (
            <div className="learning-profile-details">
              {profile.active_goals.length > 0 && (
                <p className="muted">
                  <span className="learning-profile-tag">目标</span>
                  {profile.active_goals.join("、")}
                </p>
              )}
              {profile.recent_books.length > 0 && (
                <p className="muted">
                  <span className="learning-profile-tag">在读</span>
                  {profile.recent_books.join("、")}
                </p>
              )}
            </div>
          )}
        </section>
      )}

      <div className="learning-grid">
        <section className="learning-panel learning-panel-primary">
          <h2 className="learning-section-title">新建学习目标</h2>
          <form className="learning-form" onSubmit={(e) => void handleCreate(e)}>
            <label className="learning-field">
              <span>目标名称</span>
              <input
                value={title}
                onChange={(e) => setTitle(e.target.value)}
                placeholder="例如：系统学习前端开发"
                required
              />
            </label>
            <label className="learning-field">
              <span>补充说明</span>
              <textarea
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                rows={3}
                placeholder="可选：当前基础、想掌握的方向（如 HTML/CSS/JS → React）"
              />
            </label>
            <div className="learning-form-row">
              <label className="learning-field">
                <span>节奏</span>
                <select value={cadence} onChange={(e) => setCadence(e.target.value as PlanCadence)}>
                  {PLAN_CADENCE_OPTIONS.map((option) => (
                    <option key={option.id} value={option.id}>
                      {option.label}
                    </option>
                  ))}
                </select>
              </label>
              <label className="learning-field">
                <span>每日阅读习惯（分钟）</span>
                <input
                  type="number"
                  min={5}
                  max={480}
                  value={dailyMinutes}
                  onChange={(e) => setDailyMinutes(Number(e.target.value))}
                />
              </label>
              <label className="learning-field">
                <span>目标日期</span>
                <input type="date" value={targetDate} onChange={(e) => setTargetDate(e.target.value)} />
              </label>
            </div>
            <button type="submit" className="btn primary learning-submit" disabled={busy}>
              {busy ? "生成路线图中…" : "创建并生成路线图"}
            </button>
          </form>
        </section>

        <section className="learning-panel learning-panel-side">
          <h2 className="learning-section-title">合法书源指引</h2>
          <p className="muted learning-sources-intro">
            ReadBook 不提供版权书籍下载，请自行获取文件后导入。
          </p>
          <ul className="learning-sources">
            {PUBLIC_BOOK_SOURCES.map((source) => (
              <li key={source.name} className="learning-source-card">
                <a href={source.url} target="_blank" rel="noreferrer" className="learning-source-link">
                  {source.name}
                </a>
                <span className="muted">{source.hint}</span>
              </li>
            ))}
          </ul>
          {onImportBooks && (
            <button type="button" className="btn secondary learning-import-btn" onClick={onImportBooks}>
              导入本地书籍
            </button>
          )}
        </section>
      </div>

      <section className="learning-goals">
        <div className="learning-goals-head">
          <h2 className="learning-section-title">我的计划</h2>
          {goals.length > 0 && (
            <span className="learning-goals-count muted">{goals.length} 个目标</span>
          )}
        </div>
        {goals.length === 0 && !loading && (
          <div className="learning-empty">
            <p className="learning-empty-title">还没有学习目标</p>
            <p className="muted">在上方填写目标，AI 会拆解由浅入深的学习步骤（如 HTML → CSS → JS）。</p>
          </div>
        )}
        <div className="learning-goal-list">
          {goals.map((goal) => {
            const roadmapPercent = roadmapProgressPercent(goal.done_count, goal.item_count);
            const habitPercent = planProgressPercent(
              goal.period_actual_seconds,
              goal.period_target_seconds,
            );
            const active = selectedGoalId === goal.id;
            const phaseGroups = groupPlanItemsByPhase(items);
            return (
              <article
                key={goal.id}
                className={`learning-goal-card${active ? " active" : ""}`}
              >
                <button
                  type="button"
                  className="learning-goal-head"
                  onClick={() => setSelectedGoalId(active ? null : goal.id)}
                  aria-expanded={active}
                >
                  <div className="learning-goal-main">
                    <div className="learning-goal-title-row">
                      <h3>{goal.title}</h3>
                      <span className={`learning-goal-badge${roadmapPercent >= 100 ? " done" : ""}`}>
                        {cadenceLabel(goal.cadence)}
                      </span>
                    </div>
                    <p className="muted learning-goal-meta">
                      路线图 {goal.done_count}/{goal.item_count} 步
                      {goal.item_count > 0 ? "" : " · 待生成"}
                      {" · "}
                      {goal.daily_minutes} 分钟/天习惯
                    </p>
                  </div>
                  <div className="learning-goal-percent" aria-label={`路线图进度 ${roadmapPercent}%`}>
                    <svg viewBox="0 0 36 36" className="learning-goal-ring" aria-hidden="true">
                      <circle className="learning-goal-ring-bg" cx="18" cy="18" r="15.5" />
                      <circle
                        className="learning-goal-ring-fill"
                        cx="18"
                        cy="18"
                        r="15.5"
                        style={{ strokeDashoffset: 97.4 * (1 - roadmapPercent / 100) }}
                      />
                    </svg>
                    <span>{roadmapPercent}%</span>
                  </div>
                </button>
                <div className="learning-progress-bar" aria-hidden="true">
                  <span style={{ width: `${roadmapPercent}%` }} />
                </div>
                <p className="learning-progress-meta muted">
                  学习路线 {goal.done_count}/{goal.item_count} 步
                  {goal.period_target_seconds > 0 && (
                    <>
                      {" · 本周期阅读 "}
                      {formatPlanDuration(goal.period_actual_seconds)} /{" "}
                      {formatPlanDuration(goal.period_target_seconds)}
                      {habitPercent >= 100 ? " ✓" : ""}
                    </>
                  )}
                </p>
                {active && (
                  <>
                    <div className="learning-goal-actions">
                      <button
                        type="button"
                        className="btn ghost"
                        disabled={busy}
                        onClick={() => void handleRegenerate(goal.id)}
                      >
                        重新生成
                      </button>
                      <button
                        type="button"
                        className="btn ghost danger"
                        disabled={busy}
                        onClick={() => void handleDeleteGoal(goal.id)}
                      >
                        删除
                      </button>
                    </div>
                    <ul className="learning-item-list">
                      {phaseGroups.map((group) => (
                        <li key={group.phase} className="learning-phase-group">
                          <h4 className="learning-phase-title">{group.phase}</h4>
                          <ul className="learning-phase-items">
                            {group.items.map((item) => (
                              <li key={item.id} className={`learning-item status-${item.status}`}>
                                <label className="learning-item-check">
                                  <input
                                    type="checkbox"
                                    checked={item.status === "done"}
                                    onChange={() => void handleToggleItem(item)}
                                  />
                                  <span className="learning-item-body">
                                    <strong>{item.title}</strong>
                                    {item.description && (
                                      <span className="learning-item-desc muted">{item.description}</span>
                                    )}
                                    <span className="learning-item-meta muted">
                                      {planItemStatusLabel(item.status)}
                                      {formatStudyEstimate(item.target_minutes)}
                                      {item.external_book_title
                                        ? ` · 推荐：${item.external_book_title}`
                                        : ""}
                                      {item.book_title && item.book_id ? ` · ${item.book_title}` : ""}
                                    </span>
                                  </span>
                                </label>
                                {item.book_id && (
                                  <button
                                    type="button"
                                    className="btn ghost learning-item-open"
                                    onClick={() => onOpenBook(item.book_id!)}
                                  >
                                    打开
                                  </button>
                                )}
                              </li>
                            ))}
                          </ul>
                        </li>
                      ))}
                      {items.length === 0 && (
                        <li className="learning-item-empty muted">
                          暂无学习步骤，可点击「重新生成」获取递进路线图
                        </li>
                      )}
                    </ul>
                  </>
                )}
              </article>
            );
          })}
        </div>
      </section>
    </div>
  );
}
