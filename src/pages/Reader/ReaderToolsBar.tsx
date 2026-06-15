import { READER_TOOLS, type ReaderToolId } from "./reader-tools";

interface Props {
  active: ReaderToolId | null;
  onChange: (tool: ReaderToolId | null) => void;
  counts?: Partial<Record<ReaderToolId, number>>;
}

export function ReaderToolsBar({ active, onChange, counts }: Props) {
  return (
    <div className="reader-tools-bar" role="toolbar" aria-label="阅读工具">
      {READER_TOOLS.map((tool) => {
        const count = counts?.[tool.id];
        const label = count != null && count > 0 ? `${tool.label} ${count}` : tool.label;
        return (
          <button
            key={tool.id}
            type="button"
            className={`reader-tool-btn${active === tool.id ? " active" : ""}`}
            aria-pressed={active === tool.id}
            onClick={() => onChange(active === tool.id ? null : tool.id)}
          >
            {label}
          </button>
        );
      })}
    </div>
  );
}
