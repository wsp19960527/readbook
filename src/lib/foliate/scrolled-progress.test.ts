import { describe, expect, it } from "vitest";
import {
  scrolledAtBottom,
  scrolledAtTop,
  scrolledMaxScrollTop,
  scrolledSectionFraction,
  scrollTopFromSectionFraction,
} from "./scrolled-progress";

describe("scrolledSectionFraction", () => {
  it("returns 0 at chapter start", () => {
    expect(scrolledSectionFraction(0, 5000, 800)).toBe(0);
  });

  it("returns 1 at chapter end", () => {
    expect(scrolledSectionFraction(4200, 5000, 800)).toBe(1);
  });

  it("returns 0 when content fits viewport", () => {
    expect(scrolledSectionFraction(0, 800, 800)).toBe(0);
  });

  it("round-trips with scrollTopFromSectionFraction", () => {
    const scrollHeight = 4800;
    const clientHeight = 900;
    const fraction = 0.65;
    const top = scrollTopFromSectionFraction(fraction, scrollHeight, clientHeight);
    expect(scrolledSectionFraction(top, scrollHeight, clientHeight)).toBeCloseTo(fraction, 5);
  });
});

describe("scrolledAtBottom", () => {
  it("detects bottom within threshold", () => {
    const h = 5000;
    const c = 800;
    const max = scrolledMaxScrollTop(h, c);
    expect(scrolledAtBottom(max, h, c)).toBe(true);
    expect(scrolledAtBottom(max - 1, h, c)).toBe(true);
    expect(scrolledAtBottom(max - 10, h, c)).toBe(false);
  });

  it("treats non-scrollable content as bottom", () => {
    expect(scrolledAtBottom(0, 600, 600)).toBe(true);
  });
});

describe("scrolledAtTop", () => {
  it("detects top within threshold", () => {
    expect(scrolledAtTop(0)).toBe(true);
    expect(scrolledAtTop(2)).toBe(true);
    expect(scrolledAtTop(3)).toBe(false);
  });
});
