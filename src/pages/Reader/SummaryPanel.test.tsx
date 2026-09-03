import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { SummaryPanel } from "./SummaryPanel";
import { generateBookSummary } from "../../lib/tauri";

vi.mock("../../lib/tauri", () => ({
  getSettings: vi.fn().mockResolvedValue({ llm_api_key: "test" }),
  getBookSummaries: vi.fn().mockResolvedValue([]),
  getReadingPassages: vi.fn().mockResolvedValue([]),
  generateBookSummary: vi.fn().mockResolvedValue({ id: "s", summary_type: "reading", content: "新旧观点整合", created_at: "2026-09-03" }),
}));
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it("flushes read passages before requesting a combined reading summary", async () => {
  const flush = vi.fn().mockResolvedValue(undefined);
  render(<SummaryPanel bookId="book" onBeforeGenerate={flush} />);
  fireEvent.click(await screen.findByRole("button", { name: "总结已读" }));
  await waitFor(() => expect(generateBookSummary).toHaveBeenCalledWith({ book_id: "book", summary_type: "reading", chapter_id: null }));
  expect(flush.mock.invocationCallOrder[0]).toBeLessThan(vi.mocked(generateBookSummary).mock.invocationCallOrder[0]);
});

it("does not generate when saving reading records fails", async () => {
  render(<SummaryPanel bookId="book" onBeforeGenerate={vi.fn().mockRejectedValue(new Error("保存失败"))} />);
  fireEvent.click(await screen.findByRole("button", { name: "总结已读" }));
  await screen.findByText(/保存失败/);
  expect(generateBookSummary).not.toHaveBeenCalled();
});
