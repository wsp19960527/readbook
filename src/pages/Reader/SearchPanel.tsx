import type { ReactNode } from "react";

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
    <div className="sidebar-block">
      <h3>搜索</h3>
      <div className="search-row">
        <input
          value={query}
          onChange={(e) => onQueryChange(e.target.value)}
          placeholder="全书搜索"
          onKeyDown={(e) => {
            if (e.key === "Enter") onSearch();
          }}
        />
        <button type="button" className="btn secondary" disabled={searching} onClick={onSearch}>
          {searching ? "…" : "搜"}
        </button>
      </div>
      <div className="search-options">
        <label className="inline-control">
          <input
            type="checkbox"
            checked={caseInsensitive}
            onChange={(e) => onCaseInsensitiveChange(e.target.checked)}
          />
          忽略大小写
        </label>
        <label className="inline-control">
          <input
            type="checkbox"
            checked={wholeWord}
            onChange={(e) => onWholeWordChange(e.target.checked)}
          />
          整词匹配
        </label>
      </div>
      {error && <p className="banner error">{error}</p>}
      {children}
    </div>
  );
}
