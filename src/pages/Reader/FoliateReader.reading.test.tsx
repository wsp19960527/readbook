import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { FoliateReader } from "./FoliateReader";
import { recordReadingPassage } from "../../lib/tauri";

vi.mock("../../lib/foliate/loader", () => ({
  loadFoliateView: vi.fn().mockResolvedValue(undefined),
  loadFoliateOverlayer: vi.fn().mockResolvedValue({ Overlayer: {} }),
}));
vi.mock("../../lib/tauri", () => ({
  getReaderState: vi.fn().mockResolvedValue({ book: { title: "测试", format: "epub", author: null }, chapters: [] }),
  readBookFile: vi.fn().mockResolvedValue([]),
  getAnnotations: vi.fn().mockResolvedValue([]),
  saveReadingProgress: vi.fn().mockResolvedValue(undefined),
  formatAuthor: vi.fn().mockReturnValue(""),
  getSettings: vi.fn().mockResolvedValue({ llm_api_key: "test" }),
  getBookSummaries: vi.fn().mockResolvedValue([]),
  getReadingPassages: vi.fn().mockResolvedValue([]),
  recordReadingPassage: vi.fn().mockResolvedValue(undefined),
  generateBookSummary: vi.fn().mockResolvedValue({ id: "summary" }),
}));

class TestView extends HTMLElement {
  book = { sections: [{ id: "chapter1" }], toc: [] };
  renderer = Object.assign(document.createElement("div"), { setStyles: vi.fn(), render: vi.fn(), getContents: () => [] });
  async open(): Promise<void> {}
  async init(): Promise<void> {
    const doc = document.implementation.createHTMLDocument();
    doc.body.innerHTML = "<p>已读的段落</p><p>尚未读到的后文</p>";
    const range = doc.createRange();
    range.selectNodeContents(doc.body.firstChild!);
    this.dispatchEvent(new CustomEvent("relocate", { detail: { fraction: 0.1, cfi: "epubcfi(/6/2!/4/2)", range } }));
  }
  close(): void {}
}
customElements.define("foliate-view", TestView);
vi.stubGlobal("ResizeObserver", class { observe(): void {} disconnect(): void {} });
afterEach(() => { cleanup(); vi.clearAllMocks(); });

it("records the relocated visible EPUB range when summarizing, excluding unread text", async () => {
  render(<FoliateReader bookId="book" onBack={() => {}} />);
  await waitFor(() => expect(screen.queryByText("正在打开书籍…")).toBeNull());
  fireEvent.click(screen.getByRole("button", { name: "摘要" }));
  fireEvent.click(await screen.findByRole("button", { name: "总结已读" }));
  await waitFor(() => expect(recordReadingPassage).toHaveBeenCalledWith({
    book_id: "book", section: "epubcfi(/6/2", anchor: "epubcfi(/6/2!/4/2)", start_offset: 0, text: "已读的段落",
  }));
});
