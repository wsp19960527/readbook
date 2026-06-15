import { useEffect, useState, type ReactNode } from "react";
import { READER_TOOLS, type ReaderToolId } from "./reader-tools";

const PANEL_CLOSE_MS = 220;

interface Props {
  active: ReaderToolId;
  onClose: () => void;
  children: ReactNode;
}

export function ReaderToolPanel({ active, onClose, children }: Props) {
  const [closing, setClosing] = useState(false);
  const title = READER_TOOLS.find((tool) => tool.id === active)?.label ?? "";

  useEffect(() => {
    setClosing(false);
  }, [active]);

  useEffect(() => {
    if (!closing) return;
    const timer = window.setTimeout(onClose, PANEL_CLOSE_MS);
    return () => clearTimeout(timer);
  }, [closing, onClose]);

  const requestClose = () => {
    if (closing) return;
    setClosing(true);
  };

  return (
    <aside
      className={`reader-sidebar reader-sidebar-right${closing ? " is-closing" : ""}`}
    >
      <div className="reader-tool-panel-header">
        <h3>{title}</h3>
        <button
          type="button"
          className="reader-panel-close"
          onClick={requestClose}
          aria-label="关闭面板"
        >
          ×
        </button>
      </div>
      <div className="reader-tool-panel-body">{children}</div>
    </aside>
  );
}
