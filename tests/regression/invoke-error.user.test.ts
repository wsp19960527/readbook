import { describe, expect, it } from "vitest";
import { formatInvokeError } from "../../src/lib/invoke-error";

describe("formatInvokeError", () => {
  it("extracts message from Error", () => {
    expect(formatInvokeError(new Error("LLM 请求失败"))).toBe("LLM 请求失败");
  });

  it("extracts message from command error object", () => {
    expect(formatInvokeError({ message: "database error: no such table" })).toBe(
      "database error: no such table",
    );
  });

  it("falls back for unknown errors", () => {
    expect(formatInvokeError(null)).toContain("请求失败");
  });

  it("formats tauri command error object", () => {
    expect(
      formatInvokeError({
        code: "OTHER",
        message: "LLM API 错误 (401): invalid api key",
      }),
    ).toBe("[OTHER] LLM API 错误 (401): invalid api key");
  });
});
