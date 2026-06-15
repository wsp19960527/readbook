import { describe, expect, it } from "vitest";
import {
  computeToolbarPosition,
  getAnnotationDrawColor,
  resolveOverlayerDraw,
  translateRectToViewport,
} from "./annotations";

describe("getAnnotationDrawColor", () => {
  it("returns hex for known color id", () => {
    expect(getAnnotationDrawColor("yellow")).toBe("#f4d03f");
  });
});

describe("computeToolbarPosition", () => {
  it("prefers above when both sides have enough space", () => {
    const rect = { top: 300, left: 200, width: 120, height: 20, bottom: 320, right: 320 };
    const pos = computeToolbarPosition(rect, 240, 48, { width: 800, height: 600 });
    expect(pos.top).toBe(300 - 48 - 8);
  });

  it("places toolbar below when above is too tight", () => {
    const rect = { top: 20, left: 200, width: 120, height: 20, bottom: 40, right: 320 };
    const pos = computeToolbarPosition(rect, 240, 48, { width: 800, height: 600 });
    expect(pos.top).toBe(40 + 8);
  });
});

describe("translateRectToViewport", () => {
  it("offsets iframe-local coordinates", () => {
    const rect = {
      top: 10,
      left: 20,
      width: 100,
      height: 16,
      bottom: 26,
      right: 120,
    };
    const doc = {
      defaultView: {
        frameElement: {
          getBoundingClientRect: () => ({
            top: 100,
            left: 200,
            bottom: 900,
            right: 1000,
            width: 800,
            height: 800,
          }),
        },
      },
    } as unknown as Document;

    expect(translateRectToViewport(rect, doc)).toEqual({
      top: 110,
      left: 220,
      bottom: 126,
      right: 320,
      width: 100,
      height: 16,
    });
  });
});

describe("resolveOverlayerDraw", () => {
  it("maps mark types to overlayer draw functions", () => {
    const Overlayer = {
      highlight: () => document.createElementNS("http://www.w3.org/2000/svg", "g"),
      underline: () => document.createElementNS("http://www.w3.org/2000/svg", "g"),
      strikethrough: () => document.createElementNS("http://www.w3.org/2000/svg", "g"),
      squiggly: () => document.createElementNS("http://www.w3.org/2000/svg", "g"),
    };
    expect(resolveOverlayerDraw(Overlayer, "underline")).toBe(Overlayer.underline);
    expect(resolveOverlayerDraw(Overlayer, "unknown")).toBe(Overlayer.highlight);
  });
});
