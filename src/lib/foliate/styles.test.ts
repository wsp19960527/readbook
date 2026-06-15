import { describe, expect, it } from "vitest";
import { buildReaderCss } from "./styles";

describe("buildReaderCss", () => {
  it("uses !important for line-height so epub styles do not override", () => {
    const css = buildReaderCss({ lineHeight: 2.2, fontSize: 18, theme: "light" });
    expect(css).toContain("line-height: 2.2 !important");
  });
});
