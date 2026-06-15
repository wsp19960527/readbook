import { describe, expect, it } from "vitest";
import {
  capturePaginatedSectionAnchor,
  captureScrolledSectionAnchor,
  isPreciseCfi,
  resolveFlowSwitchTarget,
} from "./flow-switch";

describe("isPreciseCfi", () => {
  it("detects section-only vs text CFI", () => {
    expect(isPreciseCfi("epubcfi(/6/4!/2/4)")).toBe(false);
    expect(isPreciseCfi("epubcfi(/6/4!/2/4,/1:0,/1:5)")).toBe(true);
  });
});

describe("captureScrolledSectionAnchor", () => {
  it("returns in-section fraction", () => {
    expect(captureScrolledSectionAnchor(2100, 5000, 800)).toBeCloseTo(0.5, 5);
  });
});

describe("capturePaginatedSectionAnchor", () => {
  it("returns in-section fraction from page index", () => {
    expect(capturePaginatedSectionAnchor(3, 7)).toBeCloseTo(0.4, 5);
  });
});

describe("resolveFlowSwitchTarget", () => {
  it("prefers precise cfi over fraction", () => {
    expect(
      resolveFlowSwitchTarget({
        fraction: 0.37,
        cfi: "epubcfi(/6/4!/2/4,/1:0,/1:5)",
      }),
    ).toBe("epubcfi(/6/4!/2/4,/1:0,/1:5)");
  });

  it("ignores section-only cfi and uses book fraction", () => {
    expect(
      resolveFlowSwitchTarget({
        fraction: 0.37,
        cfi: "epubcfi(/6/4!/2/4)",
      }),
    ).toEqual({ fraction: 0.37 });
  });

  it("returns null for empty location", () => {
    expect(resolveFlowSwitchTarget({ fraction: 0 })).toBeNull();
    expect(resolveFlowSwitchTarget(null)).toBeNull();
  });
});
