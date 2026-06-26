import type { ReactNode } from "react";

export type AppRoute = "bookshelf" | "knowledge" | "library-chat" | "stats" | "review" | "learning" | "settings";

interface Props {
  route: AppRoute;
  onNavigate: (route: AppRoute) => void;
  children: ReactNode;
  bookCount?: number;
  bookCountLoading?: boolean;
  showImport?: boolean;
  showImportFolder?: boolean;
  importing?: boolean;
  onImport?: () => void;
  onImportFolder?: () => void;
}

export function AppShell({
  route,
  onNavigate,
  children,
  bookCount,
  bookCountLoading = false,
  showImport = false,
  showImportFolder = false,
  importing = false,
  onImport,
  onImportFolder,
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
          {(showImport || showImportFolder) && (
            <div className="app-topbar-imports">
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
              {showImportFolder && onImportFolder && (
                <button
                  type="button"
                  className="btn secondary app-import-btn"
                  disabled={importing}
                  onClick={onImportFolder}
                >
                  {importing ? "导入中…" : "导入文件夹"}
                </button>
              )}
            </div>
          )}
          <div className="app-nav-scroll">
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
                className={`app-nav-item${route === "library-chat" ? " active" : ""}`}
                aria-current={route === "library-chat" ? "page" : undefined}
                onClick={() => onNavigate("library-chat")}
              >
                全书问答
              </button>
              <button
                type="button"
                className={`app-nav-item${route === "stats" ? " active" : ""}`}
                aria-current={route === "stats" ? "page" : undefined}
                onClick={() => onNavigate("stats")}
              >
                统计
              </button>
              <button
                type="button"
                className={`app-nav-item${route === "review" ? " active" : ""}`}
                aria-current={route === "review" ? "page" : undefined}
                onClick={() => onNavigate("review")}
              >
                复习
              </button>
              <button
                type="button"
                className={`app-nav-item${route === "learning" ? " active" : ""}`}
                aria-current={route === "learning" ? "page" : undefined}
                onClick={() => onNavigate("learning")}
              >
                学习
              </button>
            </nav>
            <span className="app-nav-divider" aria-hidden="true" />
            <nav className="app-nav app-nav-settings" aria-label="设置">
              <button
                type="button"
                className={`app-nav-item${route === "settings" ? " active" : ""}`}
                aria-current={route === "settings" ? "page" : undefined}
                onClick={() => onNavigate("settings")}
              >
                设置
              </button>
            </nav>
          </div>
        </div>
      </header>
      <main className="app-content">{children}</main>
    </div>
  );
}
