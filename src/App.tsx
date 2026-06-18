import { useState } from "react";
import type { Page } from "./types";
import { AppShell } from "./components/AppShell";
import { Bookshelf, type BookshelfHeaderMeta } from "./pages/Bookshelf/Bookshelf";
import { Reader } from "./pages/Reader/Reader";
import { SettingsPage } from "./pages/Settings/Settings";
import "./App.css";

function App() {
  const [page, setPage] = useState<Page>({ name: "bookshelf" });
  const [bookshelfHeader, setBookshelfHeader] = useState<BookshelfHeaderMeta | null>(null);

  if (page.name === "reader") {
    return <Reader bookId={page.bookId} onBack={() => setPage({ name: "bookshelf" })} />;
  }

  const shellRoute = page.name === "settings" ? "settings" : "bookshelf";
  const onBookshelf = page.name === "bookshelf";

  return (
    <AppShell
      route={shellRoute}
      onNavigate={(route) =>
        setPage(route === "settings" ? { name: "settings" } : { name: "bookshelf" })
      }
      bookCount={bookshelfHeader?.bookCount}
      bookCountLoading={onBookshelf ? (bookshelfHeader?.loading ?? true) : false}
      showImport={onBookshelf}
      importing={bookshelfHeader?.importing ?? false}
      onImport={bookshelfHeader?.import}
    >
      {onBookshelf ? (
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
