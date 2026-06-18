import type { ReactNode } from "react";
import { ReaderPanelChip } from "./ReaderPanelSegment";

interface Props {
  query: string;
  searching: boolean;
  error: string | null;
  caseInsensitive: boolean;
  wholeWord: boolean;
  onQueryChange: (value: string) => void;
  onCaseInsensitiveChange: (value: boolean) => void;
  onWholeWordChange: (value: boolean) => void;
  onSearch: () => void;
  children?: ReactNode;
}

export function SearchPanel({
  query,
  searching,
  error,
  caseInsensitive,
  wholeWord,
  onQueryChange,
  onCaseInsensitiveChange,
  onWholeWordChange,
  onSearch,
  children,
}: Props) {
  return (
    <div className="sidebar-block search-panel">
      <form
        className="reader-panel-search"
        onSubmit={(e) => {
          e.preventDefault();
          onSearch();
        }}
      >
        <input
          className="reader-panel-search-input"
          type="search"
          value={query}
          onChange={(e) => onQueryChange(e.target.value)}
          placeholder="搜索全书内容"
          aria-label="搜索全书内容"
        />
        <button
          type="submit"
          className="reader-panel-btn primary"
          disabled={searching || !query.trim()}
        >
          {searching ? "搜索中…" : "搜索"}
        </button>
      </form>

      <div className="reader-panel-chips" role="group" aria-label="搜索选项">
        <ReaderPanelChip
          active={caseInsensitive}
          onClick={() => onCaseInsensitiveChange(!caseInsensitive)}
        >
          忽略大小写
        </ReaderPanelChip>
        <ReaderPanelChip
          active={wholeWord}
          onClick={() => onWholeWordChange(!wholeWord)}
        >
          整词匹配
        </ReaderPanelChip>
      </div>

      {error && <p className="banner error">{error}</p>}
      {children && <div className="search-results">{children}</div>}
    </div>
  );
}
