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
    ).toBe("LLM API 错误 (401): invalid api key");
  });

  it("shows friendly api key message without OTHER prefix", () => {
    expect(
      formatInvokeError({
        code: "OTHER",
        message: "API Key 无效或未授权。请在阿里云百炼控制台创建",
      }),
    ).toBe("API Key 无效或未授权。请在阿里云百炼控制台创建");
  });
});
