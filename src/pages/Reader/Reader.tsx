import { useEffect, useState } from "react";
import { getBook, usesFoliateRenderer } from "../../lib/tauri";
import { useReadingTimer } from "../../hooks/useReadingTimer";
import { FoliateReader } from "./FoliateReader";
import { TxtReader } from "./TxtReader";

interface Props {
  bookId: string;
  onBack: () => void;
}

export function Reader({ bookId, onBack }: Props) {
  const [format, setFormat] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useReadingTimer(bookId);

  useEffect(() => {
    void (async () => {
      try {
        const book = await getBook(bookId);
        setFormat(book.format);
      } catch (e) {
        setError(String(e));
      }
    })();
  }, [bookId]);

  if (error) {
    return (
      <div className="reader-shell">
        <header className="reader-toolbar">
          <button type="button" className="reader-back-btn" onClick={onBack}>
            ← 书架
          </button>
        </header>
        <div className="banner error">{error}</div>
      </div>
    );
  }

  if (!format) {
    return (
      <div className="reader-shell">
        <div className="empty">加载中…</div>
      </div>
    );
  }

  if (usesFoliateRenderer(format)) {
    return <FoliateReader bookId={bookId} onBack={onBack} />;
  }

  return <TxtReader bookId={bookId} onBack={onBack} />;
}
