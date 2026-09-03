import { describe, expect, it } from "vitest";
import { passageFromRange } from "./reading-passages";

describe("reading passages", () => {
  it("keeps character offsets stable across highlighted text nodes", () => {
    document.body.innerHTML = '<main>甲😀<mark>乙丙</mark>丁</main>';
    const root = document.querySelector("main")!;
    const range = document.createRange();
    range.setStart(root.querySelector("mark")!.firstChild!, 0);
    range.setEnd(root.lastChild!, 1);
    expect(passageFromRange(root, range)).toEqual({ start_offset: 2, text: "乙丙丁" });
  });
});

it("captures visible text only, leaving offscreen text unread", async () => {
  const { visiblePassages } = await import("./reading-passages");
  document.body.innerHTML = '<main><span>已读</span><span data-hidden="true">未读</span></main>';
  const root = document.querySelector("main")!;
  const rectangle = (top: number, bottom: number): DOMRect => ({ top, bottom, left: 0, right: 200, width: 200, height: bottom - top, x: 0, y: top, toJSON: () => ({}) });
  root.getBoundingClientRect = () => rectangle(0, 2000);
  const original = Object.getOwnPropertyDescriptor(Range.prototype, "getBoundingClientRect");
  Object.defineProperty(Range.prototype, "getBoundingClientRect", { configurable: true, value: function(this: Range) {
    return this.startContainer.parentElement?.dataset.hidden ? rectangle(1500, 1530) : rectangle(30, 60);
  } });
  try {
    expect(visiblePassages(root)).toEqual([{ start_offset: 0, text: "已读" }]);
  } finally {
    if (original) Object.defineProperty(Range.prototype, "getBoundingClientRect", original);
    else Reflect.deleteProperty(Range.prototype, "getBoundingClientRect");
  }
});
