import { describe, expect, it } from "vitest";
import { formatNextReview, sourceTypeLabel } from "./review";

describe("formatNextReview", () => {
  it("labels today and future dates", () => {
    const today = new Date();
    const y = today.getFullYear();
    const m = String(today.getMonth() + 1).padStart(2, "0");
    const d = String(today.getDate()).padStart(2, "0");
    expect(formatNextReview(`${y}-${m}-${d}`)).toBe("今天");
    expect(formatNextReview("2099-01-01")).toMatch(/天后/);
  });
});

describe("sourceTypeLabel", () => {
  it("maps known source types", () => {
    expect(sourceTypeLabel("annotation")).toBe("标注");
    expect(sourceTypeLabel("summary")).toBe("摘要");
  });
});
