import { describe, expect, it } from "vitest";
import {
  cadenceLabel,
  formatPlanDuration,
  formatStudyEstimate,
  planProgressPercent,
  roadmapProgressPercent,
  PLAN_CADENCE_OPTIONS,
} from "./learning-plan";

describe("learning-plan", () => {
  it("labels cadence", () => {
    expect(cadenceLabel("weekly")).toBe("每周");
    expect(PLAN_CADENCE_OPTIONS).toHaveLength(4);
  });

  it("computes progress percent capped at 100", () => {
    expect(planProgressPercent(1800, 3600)).toBe(50);
    expect(planProgressPercent(7200, 3600)).toBe(100);
    expect(roadmapProgressPercent(3, 10)).toBe(30);
    expect(roadmapProgressPercent(10, 10)).toBe(100);
  });

  it("formats duration", () => {
    expect(formatPlanDuration(3600)).toBe("1 小时");
    expect(formatPlanDuration(900)).toBe("15 分钟");
    expect(formatStudyEstimate(120)).toBe("预计 2 小时");
    expect(formatStudyEstimate(7200)).toBe("预计 120 小时");
  });
});
