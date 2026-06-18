export function formatInvokeError(error: unknown): string {
  if (typeof error === "string") {
    try {
      const parsed = JSON.parse(error) as unknown;
      return formatInvokeError(parsed);
    } catch {
      return error;
    }
  }
  if (error instanceof Error) return error.message;
  if (error && typeof error === "object") {
    const record = error as Record<string, unknown>;
    if (typeof record.message === "string") {
      const message = record.message;
      if (message.includes("API Key 无效") || message.includes("API Key 认证失败")) {
        return message;
      }
      const code = typeof record.code === "string" ? record.code : null;
      return code && code !== "OTHER" ? `[${code}] ${message}` : message;
    }
  }
  try {
    const text = JSON.stringify(error);
    if (text && text !== "{}" && text !== "null") return text;
  } catch {
    // ignore
  }
  return "请求失败，请检查 API Key 是否已在设置页保存，并确认 Base URL 与模型名称正确";
}

export function withTimeout<T>(promise: Promise<T>, ms: number, message: string): Promise<T> {
  return new Promise((resolve, reject) => {
    const timer = window.setTimeout(() => reject(new Error(message)), ms);
    promise
      .then((value) => {
        window.clearTimeout(timer);
        resolve(value);
      })
      .catch((err: unknown) => {
        window.clearTimeout(timer);
        reject(err instanceof Error ? err : new Error(formatInvokeError(err)));
      });
  });
}
