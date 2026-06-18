import type { ReactNode } from "react";

export interface SegmentOption<T extends string> {
  value: T;
  label: string;
  disabled?: boolean;
}

interface Props<T extends string> {
  options: SegmentOption<T>[];
  value: T;
  onChange: (value: T) => void;
  disabled?: boolean;
  ariaLabel: string;
}

export function ReaderPanelSegment<T extends string>({
  options,
  value,
  onChange,
  disabled = false,
  ariaLabel,
}: Props<T>) {
  return (
    <div className="renderer-segment" role="group" aria-label={ariaLabel}>
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          className={`renderer-segment-btn${value === option.value ? " active" : ""}`}
          aria-pressed={value === option.value}
          disabled={disabled || option.disabled}
          onClick={() => onChange(option.value)}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}

interface ChipProps {
  active: boolean;
  onClick: () => void;
  children: ReactNode;
}

export function ReaderPanelChip({ active, onClick, children }: ChipProps) {
  return (
    <button
      type="button"
      className={`reader-panel-chip${active ? " active" : ""}`}
      aria-pressed={active}
      onClick={onClick}
    >
      {children}
    </button>
  );
}
