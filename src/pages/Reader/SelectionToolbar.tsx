import { useLayoutEffect, useRef, useState } from "react";
import type { AnnotationColorId, AnnotationMarkType, SelectionAnchor } from "../../lib/annotations";
import {
  ANNOTATION_COLORS,
  ANNOTATION_MARK_TYPES,
  computeToolbarPosition,
} from "../../lib/annotations";

interface Props {
  anchor: SelectionAnchor;
  color: AnnotationColorId;
  markType: AnnotationMarkType;
  noteDraft: string;
  onColorChange: (color: AnnotationColorId) => void;
  onMarkTypeChange: (markType: AnnotationMarkType) => void;
  onNoteChange: (note: string) => void;
  onApply: () => void;
  onLookup: () => void;
  onDismiss: () => void;
}

export function SelectionToolbar({
  anchor,
  color,
  markType,
  noteDraft,
  onColorChange,
  onMarkTypeChange,
  onNoteChange,
  onApply,
  onLookup,
  onDismiss,
}: Props) {
  const ref = useRef<HTMLDivElement>(null);
  const [position, setPosition] = useState({ top: 0, left: 0 });

  useLayoutEffect(() => {
    const updatePosition = () => {
      const el = ref.current;
      if (!el) return;
      const { width, height } = el.getBoundingClientRect();
      setPosition(computeToolbarPosition(anchor.rect, width, height));
    };

    updatePosition();
    window.addEventListener("resize", updatePosition);
    window.addEventListener("scroll", updatePosition, true);

    return () => {
      window.removeEventListener("resize", updatePosition);
      window.removeEventListener("scroll", updatePosition, true);
    };
  }, [anchor]);

  return (
    <>
      <div className="selection-toolbar-backdrop" onMouseDown={onDismiss} />
      <div
        ref={ref}
        className="selection-toolbar"
        style={{ top: position.top, left: position.left }}
        onMouseDown={(e) => e.stopPropagation()}
      >
        <div className="selection-toolbar-styles" role="toolbar" aria-label="标注样式">
          {ANNOTATION_MARK_TYPES.map((item) => (
            <button
              key={item.id}
              type="button"
              className={`mark-type-btn ${markType === item.id ? "active" : ""}`}
              aria-label={item.label}
              title={item.label}
              onClick={() => onMarkTypeChange(item.id)}
            >
              <span className={`mark-type-icon mark-type-${item.id}`} aria-hidden />
            </button>
          ))}
        </div>

        <div className="selection-toolbar-divider" />

        <div className="selection-toolbar-colors" role="toolbar" aria-label="标注颜色">
          {ANNOTATION_COLORS.map((item) => (
            <button
              key={item.id}
              type="button"
              className={`color-swatch ${color === item.id ? "active" : ""}`}
              style={{ backgroundColor: item.swatch }}
              aria-label={item.id}
              title={item.id}
              onClick={() => onColorChange(item.id)}
            />
          ))}
        </div>

        <div className="selection-toolbar-divider" />

        <button
          type="button"
          className="selection-toolbar-lookup"
          aria-label="查词"
          title="查词"
          onClick={onLookup}
        >
          词
        </button>

        <div className="selection-toolbar-divider" />

        <input
          className="selection-toolbar-note"
          type="text"
          placeholder="笔记"
          value={noteDraft}
          onChange={(e) => onNoteChange(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              e.preventDefault();
              onApply();
            }
            if (e.key === "Escape") {
              e.preventDefault();
              onDismiss();
            }
          }}
        />

        <button type="button" className="selection-toolbar-apply" aria-label="应用标注" onClick={onApply}>
          ✓
        </button>
      </div>
    </>
  );
}
