import { describe, expect, it } from "vitest";
import { extractLookupWord } from "./lookup-word";

describe("extractLookupWord", () => {
  it("returns first token from multi-word selection", () => {
    expect(extractLookupWord("hello world")).toBe("hello");
  });

  it("strips surrounding punctuation", () => {
    expect(extractLookupWord('"整洁"')).toBe("整洁");
  });

  it("returns empty for whitespace", () => {
    expect(extractLookupWord("   ")).toBe("");
  });
});
