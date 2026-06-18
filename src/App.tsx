import { useState } from "react";
import type { Page } from "./types";
import { AppShell } from "./components/AppShell";
import { Bookshelf, type BookshelfHeaderMeta } from "./pages/Bookshelf/Bookshelf";
import { KnowledgeBase } from "./pages/KnowledgeBase/KnowledgeBase";
import { ReadingStatsPage } from "./pages/Stats/ReadingStatsPage";
import { Reader } from "./pages/Reader/Reader";
import { SettingsPage } from "./pages/Settings/Settings";
import "./App.css";

function App() {
  const [page, setPage] = useState<Page>({ name: "bookshelf" });
  const [bookshelfHeader, setBookshelfHeader] = useState<BookshelfHeaderMeta | null>(null);

  if (page.name === "reader") {
    return <Reader bookId={page.bookId} onBack={() => setPage({ name: "bookshelf" })} />;
  }

  const shellRoute =
    page.name === "settings"
      ? "settings"
      : page.name === "knowledge"
        ? "knowledge"
        : page.name === "stats"
          ? "stats"
          : "bookshelf";
  const onBookshelf = page.name === "bookshelf";

  return (
    <AppShell
      route={shellRoute}
      onNavigate={(route) => {
        if (route === "settings") {
          setPage(page.name === "settings" ? { name: "bookshelf" } : { name: "settings" });
        } else if (route === "knowledge") {
          setPage({ name: "knowledge" });
        } else if (route === "stats") {
          setPage({ name: "stats" });
        } else {
          setPage({ name: "bookshelf" });
        }
      }}
      bookCount={bookshelfHeader?.bookCount}
      bookCountLoading={onBookshelf ? (bookshelfHeader?.loading ?? true) : false}
      showImport={onBookshelf}
      importing={bookshelfHeader?.importing ?? false}
      onImport={bookshelfHeader?.import}
    >
      {page.name === "knowledge" ? (
        <KnowledgeBase onOpenBook={(bookId) => setPage({ name: "reader", bookId })} />
      ) : page.name === "stats" ? (
        <ReadingStatsPage onOpenBook={(bookId) => setPage({ name: "reader", bookId })} />
      ) : onBookshelf ? (
        <Bookshelf
          onOpenBook={(bookId) => setPage({ name: "reader", bookId })}
          onHeaderMeta={setBookshelfHeader}
        />
      ) : (
        <SettingsPage />
      )}
    </AppShell>
  );
}

export default App;
