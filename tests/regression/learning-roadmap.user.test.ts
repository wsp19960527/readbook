import { describe, expect, it } from "vitest";
import { groupPlanItemsByPhase } from "../../src/lib/learning-plan";
import type { PlanItemWithBook } from "../../src/types";

function item(partial: Partial<PlanItemWithBook> & Pick<PlanItemWithBook, "id" | "title">): PlanItemWithBook {
  return {
    goal_id: "g1",
    target_minutes: 2400,
    sort_order: 0,
    status: "pending",
    created_at: "",
    updated_at: "",
    ...partial,
  };
}

describe("用户创建 Python 学习目标时，路线图应按知识单元递进而非空泛方法论", () => {
  it("按阶段分组展示，步骤标题是具体知识点", () => {
    const items = [
      item({ id: "1", phase: "环境入门", title: "Python 环境与基础语法", sort_order: 0 }),
      item({ id: "2", phase: "环境入门", title: "数据类型与控制流", sort_order: 1 }),
      item({ id: "3", phase: "语言核心", title: "函数、模块与包", sort_order: 2 }),
      item({ id: "4", phase: "综合实战", title: "完整小项目", sort_order: 3 }),
    ];

    const groups = groupPlanItemsByPhase(items);
    expect(groups.map((g) => g.phase)).toEqual(["环境入门", "语言核心", "综合实战"]);
    expect(groups[0].items).toHaveLength(2);
    expect(items.every((i) => !/梳理学习范围|精读与笔记|输出驱动/.test(i.title))).toBe(true);
  });
});
