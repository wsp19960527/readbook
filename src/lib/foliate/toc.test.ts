import { describe, expect, it } from "vitest";
import {
  buildPdfPageToc,
  parsePdfPageHref,
  resolveBookToc,
  resolvePdfInitialPage,
  sanitizePdfOutline,
} from "./toc";
import type { FoliateViewElement } from "./types";

describe("buildPdfPageToc", () => {
  it("creates one entry per page", () => {
    const toc = buildPdfPageToc(3);
    expect(toc).toHaveLength(3);
    expect(toc[0]?.href).toBe("pdf-page:0");
    expect(toc[2]?.label).toBe("第 3 页");
  });
});

describe("sanitizePdfOutline", () => {
  it("drops items without label and href", () => {
    const result = sanitizePdfOutline([
      { label: "", href: "" },
      { label: "第一章", href: '["Dest"]' },
    ]);
    expect(result).toHaveLength(1);
    expect(result[0]?.label).toBe("第一章");
  });
});

describe("resolveBookToc", () => {
  it("falls back to page list for pdf without outline", () => {
    const view = {
      book: {
        toc: [],
        sections: new Array(5),
      },
    } as unknown as FoliateViewElement;

    const toc = resolveBookToc(view, "pdf");
    expect(toc).toHaveLength(5);
    expect(toc[0]?.href).toBe("pdf-page:0");
  });

  it("keeps epub toc unchanged", () => {
    const epubToc = [{ label: "序", href: "chapter1.xhtml" }];
    const view = { book: { toc: epubToc } } as unknown as FoliateViewElement;
    expect(resolveBookToc(view, "epub")).toEqual(epubToc);
  });
});

describe("parsePdfPageHref", () => {
  it("parses page index", () => {
    expect(parsePdfPageHref("pdf-page:12")).toBe(12);
    expect(parsePdfPageHref('["named-dest"]')).toBeNull();
  });
});

describe("resolvePdfInitialPage", () => {
  it("prefers saved page_index anchor", () => {
    expect(
      resolvePdfInitialPage(0.5, 100, JSON.stringify({ page_index: 7 })),
    ).toBe(7);
  });

  it("derives page from progress", () => {
    expect(resolvePdfInitialPage(0.25, 100, null)).toBe(25);
  });
});
