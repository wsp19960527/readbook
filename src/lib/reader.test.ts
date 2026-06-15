import { describe, expect, it } from "vitest";
import { calcChapterProgress } from "./tauri";

describe("calcChapterProgress", () => {
  it("returns 1 for single chapter book", () => {
    expect(calcChapterProgress(0, 1)).toBe(1);
  });

  it("calculates progress by chapter index", () => {
    expect(calcChapterProgress(0, 4)).toBe(0.25);
    expect(calcChapterProgress(3, 4)).toBe(1);
  });
});
