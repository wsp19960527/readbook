import { describe, expect, it } from "vitest";
import { hasActiveTextSelection } from "./active-selection";
import type { FoliateViewElement } from "./types";

describe("hasActiveTextSelection", () => {
  it("returns false when view is missing", () => {
    expect(hasActiveTextSelection(null)).toBe(false);
  });

  it("detects non-collapsed range selection", () => {
    const doc = {
      getSelection: () => ({
        type: "Range",
        rangeCount: 1,
        isCollapsed: false,
      }),
    } as unknown as Document;

    const view = {
      renderer: {
        getContents: () => [{ doc, index: 0 }],
      },
    } as unknown as FoliateViewElement;

    expect(hasActiveTextSelection(view)).toBe(true);
  });
});
