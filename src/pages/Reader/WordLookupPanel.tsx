import { useEffect, useRef } from "react";
import type { DictResult } from "../../types";
import type { SelectionAnchor } from "../../lib/annotations";

interface Props {
  anchorRect: SelectionAnchor["rect"];
  result: DictResult | null;
  loading: boolean;
  error: string | null;
  onClose: () => void;
}

export function WordLookupPanel({ anchorRect, result, loading, error, onClose }: Props) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [onClose]);

  const top = Math.min(anchorRect.bottom + 8, window.innerHeight - 220);
  const left = Math.min(Math.max(8, anchorRect.left), window.innerWidth - 320);

  return (
    <>
      <div className="word-lookup-backdrop" onMouseDown={onClose} />
      <div
        ref={ref}
        className="word-lookup-panel"
        style={{ top, left }}
        onMouseDown={(e) => e.stopPropagation()}
      >
        {loading && <p className="muted">查词中…</p>}
        {error && <p className="banner error">{error}</p>}
        {!loading && !error && result && (
          <>
            <header className="word-lookup-header">
              <strong>{result.word}</strong>
              {result.phonetic && <span className="muted">{result.phonetic}</span>}
              <span className="word-lookup-source">{result.source}</span>
            </header>
            <ul className="word-lookup-defs">
              {result.definitions.map((def, i) => (
                <li key={i}>{def}</li>
              ))}
            </ul>
          </>
        )}
      </div>
    </>
  );
}
