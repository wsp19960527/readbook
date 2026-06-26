import { useState } from "react";
import type { Page } from "./types";
import { AppShell } from "./components/AppShell";
import { Bookshelf, type BookshelfHeaderMeta } from "./pages/Bookshelf/Bookshelf";
import { KnowledgeBase } from "./pages/KnowledgeBase/KnowledgeBase";
import { LibraryChatPage } from "./pages/LibraryChat/LibraryChatPage";
import { LearningPlanPage } from "./pages/Learning/LearningPlanPage";
import { ReadingStatsPage } from "./pages/Stats/ReadingStatsPage";
import { ReviewPage } from "./pages/Review/ReviewPage";
import { Reader } from "./pages/Reader/Reader";
import { SettingsPage } from "./pages/Settings/Settings";
import { useLearningReminders } from "./hooks/useLearningReminders";
import "./styles/design-system.css";
import "./App.css";

function App() {
  const [page, setPage] = useState<Page>({ name: "bookshelf" });
  const [bookshelfHeader, setBookshelfHeader] = useState<BookshelfHeaderMeta | null>(null);

  useLearningReminders();

  if (page.name === "reader") {
    return <Reader bookId={page.bookId} onBack={() => setPage({ name: "bookshelf" })} />;
  }

  const shellRoute =
    page.name === "settings"
      ? "settings"
      : page.name === "knowledge"
        ? "knowledge"
        : page.name === "library-chat"
          ? "library-chat"
          : page.name === "stats"
            ? "stats"
            : page.name === "review"
              ? "review"
              : page.name === "learning"
                ? "learning"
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
        } else if (route === "library-chat") {
          setPage({ name: "library-chat" });
        } else if (route === "stats") {
          setPage({ name: "stats" });
        } else if (route === "review") {
          setPage({ name: "review" });
        } else if (route === "learning") {
          setPage({ name: "learning" });
        } else {
          setPage({ name: "bookshelf" });
        }
      }}
      bookCount={bookshelfHeader?.bookCount}
      bookCountLoading={onBookshelf ? (bookshelfHeader?.loading ?? true) : false}
      showImport={onBookshelf}
      showImportFolder={onBookshelf}
      importing={bookshelfHeader?.importing ?? false}
      onImport={bookshelfHeader?.import}
      onImportFolder={bookshelfHeader?.importFolder}
    >
      {page.name === "knowledge" ? (
        <KnowledgeBase onOpenBook={(bookId) => setPage({ name: "reader", bookId })} />
      ) : page.name === "library-chat" ? (
        <LibraryChatPage onOpenBook={(bookId) => setPage({ name: "reader", bookId })} />
      ) : page.name === "stats" ? (
        <ReadingStatsPage onOpenBook={(bookId) => setPage({ name: "reader", bookId })} />
      ) : page.name === "review" ? (
        <ReviewPage />
      ) : page.name === "learning" ? (
        <LearningPlanPage
          onOpenBook={(bookId) => setPage({ name: "reader", bookId })}
          onImportBooks={bookshelfHeader?.import}
        />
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
