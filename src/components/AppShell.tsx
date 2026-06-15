import type { ReactNode } from "react";

export type AppRoute = "bookshelf" | "settings";

interface Props {
  route: AppRoute;
  onNavigate: (route: AppRoute) => void;
  children: ReactNode;
}

export function AppShell({ route, onNavigate, children }: Props) {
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
        <nav className="app-nav" aria-label="主导航">
          <button
            type="button"
            className={`app-nav-item${route === "bookshelf" ? " active" : ""}`}
            aria-current={route === "bookshelf" ? "page" : undefined}
            onClick={() => onNavigate("bookshelf")}
          >
            书架
          </button>
          <button
            type="button"
            className={`app-nav-item${route === "settings" ? " active" : ""}`}
            aria-current={route === "settings" ? "page" : undefined}
            onClick={() => onNavigate("settings")}
          >
            设置
          </button>
        </nav>
      </header>
      <div className="app-content">{children}</div>
    </div>
  );
}
