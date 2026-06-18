import { useEffect, useRef, useState } from "react";
import type { ReaderFlow, ReaderTheme } from "../../types";
import { ReaderPanelSegment, type SegmentOption } from "./ReaderPanelSegment";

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

const FLOW_OPTIONS: SegmentOption<ReaderFlow>[] = [
  { value: "paginated", label: "分页" },
  { value: "scrolled", label: "滚动" },
];

const THEME_OPTIONS: SegmentOption<ReaderTheme>[] = [
  { value: "light", label: "浅色" },
  { value: "sepia", label: "护眼" },
  { value: "dark", label: "深色" },
];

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
        <div className="renderer-settings-panel" role="dialog" aria-label="外观设置">
          {flow !== undefined && onFlowChange && (
            <div className="renderer-settings-field">
              <span className="renderer-settings-label">阅读模式</span>
              <ReaderPanelSegment
                ariaLabel="阅读模式"
                options={FLOW_OPTIONS}
                value={flow}
                onChange={onFlowChange}
              />
            </div>
          )}

          <div className="renderer-settings-field">
            <span className="renderer-settings-label">主题</span>
            <ReaderPanelSegment
              ariaLabel="主题"
              options={THEME_OPTIONS}
              value={theme}
              onChange={onThemeChange}
            />
          </div>

          <div
            className={`renderer-settings-field${typographyDisabled ? " disabled" : ""}`}
            title={typographyDisabled ? typographyDisabledReason : undefined}
          >
            <div className="renderer-settings-field-head">
              <span className="renderer-settings-label">字号</span>
              <span className="renderer-settings-value">{fontSize}px</span>
            </div>
            <input
              className="renderer-range"
              type="range"
              min={14}
              max={28}
              value={fontSize}
              disabled={typographyDisabled}
              onChange={(e) => onFontSizeChange(Number(e.target.value))}
            />
          </div>

          <div
            className={`renderer-settings-field${typographyDisabled ? " disabled" : ""}`}
            title={typographyDisabled ? typographyDisabledReason : undefined}
          >
            <div className="renderer-settings-field-head">
              <span className="renderer-settings-label">行距</span>
              <span className="renderer-settings-value">{lineHeight.toFixed(1)}</span>
            </div>
            <input
              className="renderer-range"
              type="range"
              min={14}
              max={24}
              value={Math.round(lineHeight * 10)}
              disabled={typographyDisabled}
              onChange={(e) => onLineHeightChange(Number(e.target.value) / 10)}
            />
          </div>

          {typographyDisabled && typographyDisabledReason && (
            <p className="renderer-settings-note">{typographyDisabledReason}</p>
          )}
        </div>
      )}
    </div>
  );
}
