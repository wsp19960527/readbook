import { useEffect, useRef, useState } from "react";
import type { ReaderFlow, ReaderTheme } from "../../types";

interface Props {
  theme: ReaderTheme;
  fontSize: number;
  lineHeight: number;
  onThemeChange: (theme: ReaderTheme) => void;
  onFontSizeChange: (size: number) => void;
  onLineHeightChange: (height: number) => void;
  flow?: ReaderFlow;
  onFlowChange?: (flow: ReaderFlow) => void;
  typographyDisabled?: boolean;
  typographyDisabledReason?: string;
}

export function RendererSettingsPanel({
  theme,
  fontSize,
  lineHeight,
  onThemeChange,
  onFontSizeChange,
  onLineHeightChange,
  flow,
  onFlowChange,
  typographyDisabled = false,
  typographyDisabledReason,
}: Props) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) return;
    const handlePointerDown = (event: MouseEvent) => {
      if (!rootRef.current?.contains(event.target as Node)) {
        setOpen(false);
      }
    };
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") setOpen(false);
    };
    document.addEventListener("mousedown", handlePointerDown);
    document.addEventListener("keydown", handleKeyDown);
    return () => {
      document.removeEventListener("mousedown", handlePointerDown);
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [open]);

  return (
    <div className="renderer-settings" ref={rootRef}>
      <button
        type="button"
        className={`reader-chrome-btn${open ? " active" : ""}`}
        aria-expanded={open}
        onClick={() => setOpen((value) => !value)}
      >
        外观
      </button>

      {open && (
        <div className="renderer-settings-panel" role="dialog" aria-label="渲染器设置">
          <h4 className="renderer-settings-title">渲染器设置</h4>

          {flow !== undefined && onFlowChange && (
            <label className="renderer-settings-field">
              阅读模式
              <select value={flow} onChange={(e) => onFlowChange(e.target.value as ReaderFlow)}>
                <option value="paginated">分页</option>
                <option value="scrolled">滚动</option>
              </select>
            </label>
          )}

          <label className="renderer-settings-field">
            主题
            <select value={theme} onChange={(e) => onThemeChange(e.target.value as ReaderTheme)}>
              <option value="light">浅色</option>
              <option value="sepia">护眼</option>
              <option value="dark">深色</option>
            </select>
          </label>

          <label
            className="renderer-settings-field"
            title={typographyDisabled ? typographyDisabledReason : undefined}
          >
            字号 {fontSize}px
            <input
              type="range"
              min={14}
              max={28}
              value={fontSize}
              disabled={typographyDisabled}
              onChange={(e) => onFontSizeChange(Number(e.target.value))}
            />
          </label>

          <label
            className="renderer-settings-field"
            title={typographyDisabled ? typographyDisabledReason : undefined}
          >
            行距 {lineHeight.toFixed(1)}
            <input
              type="range"
              min={14}
              max={24}
              value={Math.round(lineHeight * 10)}
              disabled={typographyDisabled}
              onChange={(e) => onLineHeightChange(Number(e.target.value) / 10)}
            />
          </label>

          {typographyDisabled && typographyDisabledReason && (
            <p className="muted small renderer-settings-note">{typographyDisabledReason}</p>
          )}
        </div>
      )}
    </div>
  );
}
