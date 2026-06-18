import type { ReactNode } from "react";

export type AppRoute = "bookshelf" | "knowledge" | "stats" | "settings";

interface Props {
  route: AppRoute;
  onNavigate: (route: AppRoute) => void;
  children: ReactNode;
  bookCount?: number;
  bookCountLoading?: boolean;
  showImport?: boolean;
  importing?: boolean;
  onImport?: () => void;
}

export function AppShell({
  route,
  onNavigate,
  children,
  bookCount,
  bookCountLoading = false,
  showImport = false,
  importing = false,
  onImport,
}: Props) {
  const countLabel =
    bookCountLoading || bookCount == null ? null : (
      <span className="app-nav-count">{bookCount}</span>
    );

  return (
    <div className="app-frame">
      <header className="app-topbar">
        <div className="app-brand" aria-label="Readbook">
          <span className="app-brand-mark" aria-hidden="true">
            读
          </span>
          <div className="app-brand-text">
            <strong>Readbook</strong>
            <span className="app-brand-tagline">本地阅读</span>
          </div>
        </div>
        <div className="app-topbar-actions">
          {showImport && onImport && (
            <button
              type="button"
              className="btn primary app-import-btn"
              disabled={importing}
              onClick={onImport}
            >
              {importing ? "导入中…" : "导入书籍"}
            </button>
          )}
          <nav className="app-nav" aria-label="主导航">
            <button
              type="button"
              className={`app-nav-item${route === "bookshelf" ? " active" : ""}`}
              aria-current={route === "bookshelf" ? "page" : undefined}
              onClick={() => onNavigate("bookshelf")}
            >
              书架
              {countLabel}
            </button>
            <button
              type="button"
              className={`app-nav-item${route === "knowledge" ? " active" : ""}`}
              aria-current={route === "knowledge" ? "page" : undefined}
              onClick={() => onNavigate("knowledge")}
            >
              知识库
            </button>
            <button
              type="button"
              className={`app-nav-item${route === "stats" ? " active" : ""}`}
              aria-current={route === "stats" ? "page" : undefined}
              onClick={() => onNavigate("stats")}
            >
              统计
            </button>
          </nav>
          <nav className="app-nav" aria-label="设置">
            <button
              type="button"
              className={`app-nav-item${route === "settings" ? " active" : ""}`}
              aria-current={route === "settings" ? "page" : undefined}
              onClick={() => onNavigate(route === "settings" ? "bookshelf" : "settings")}
            >
              设置
            </button>
          </nav>
        </div>
      </header>
      <div className="app-content">{children}</div>
    </div>
  );
}
