import { useState } from "react";
import type { Page } from "./types";
import { AppShell } from "./components/AppShell";
import { Bookshelf } from "./pages/Bookshelf/Bookshelf";
import { Reader } from "./pages/Reader/Reader";
import { SettingsPage } from "./pages/Settings/Settings";
import "./App.css";

function App() {
  const [page, setPage] = useState<Page>({ name: "bookshelf" });

  if (page.name === "reader") {
    return <Reader bookId={page.bookId} onBack={() => setPage({ name: "bookshelf" })} />;
  }

  const shellRoute = page.name === "settings" ? "settings" : "bookshelf";

  return (
    <AppShell
      route={shellRoute}
      onNavigate={(route) =>
        setPage(route === "settings" ? { name: "settings" } : { name: "bookshelf" })
      }
    >
      {page.name === "bookshelf" ? (
        <Bookshelf onOpenBook={(bookId) => setPage({ name: "reader", bookId })} />
      ) : (
        <SettingsPage />
      )}
    </AppShell>
  );
}

export default App;
