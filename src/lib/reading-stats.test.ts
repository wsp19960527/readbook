import { describe, expect, it } from "vitest";
import {
  buildCalendarGrid,
  formatDuration,
  formatProgress,
  heatLevel,
  localDateString,
  maxDailySeconds,
} from "./reading-stats";

describe("formatDuration", () => {
  it("formats seconds and minutes", () => {
    expect(formatDuration(0)).toBe("0 分钟");
    expect(formatDuration(45)).toBe("45 秒");
    expect(formatDuration(120)).toBe("2 分钟");
    expect(formatDuration(3660)).toBe("1 小时 1 分钟");
  });
});

describe("heatLevel", () => {
  it("maps ratio to levels", () => {
    expect(heatLevel(0, 100)).toBe(0);
    expect(heatLevel(10, 100)).toBe(1);
    expect(heatLevel(90, 100)).toBe(4);
  });
});

describe("buildCalendarGrid", () => {
  it("builds 7 rows for weekday layout", () => {
    const grid = buildCalendarGrid(
      [{ date: localDateString(), seconds: 600 }],
      4,
    );
    expect(grid).toHaveLength(7);
    expect(grid[0]).toHaveLength(4);
  });
});

describe("maxDailySeconds", () => {
  it("finds peak day", () => {
    expect(
      maxDailySeconds([
        { date: "2026-06-10", seconds: 100 },
        { date: "2026-06-11", seconds: 500 },
      ]),
    ).toBe(500);
  });
});

describe("formatProgress", () => {
  it("clamps to percentage", () => {
    expect(formatProgress(0.456)).toBe("46%");
    expect(formatProgress(1.2)).toBe("100%");
  });
});
