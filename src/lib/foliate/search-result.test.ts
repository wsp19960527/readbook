import { describe, expect, it } from "vitest";
import { formatSearchExcerpt, formatSearchLabel } from "./search-result";

describe("formatSearchExcerpt", () => {
  it("joins foliate excerpt parts", () => {
    expect(
      formatSearchExcerpt({ pre: "…start ", match: "foo", post: " end…" }),
    ).toBe("…start foo end…");
  });

  it("passes through strings", () => {
    expect(formatSearchExcerpt("plain")).toBe("plain");
  });
});

describe("formatSearchLabel", () => {
  it("picks first locale from object label", () => {
    expect(formatSearchLabel({ en: "Chapter 1", zh: "第一章" })).toBe("Chapter 1");
  });
});
