import type { Annotation } from "../../types";
import { DEFAULT_ANNOTATION_MARK_TYPE } from "../annotations";
import type { FoliateViewElement } from "./types";

const FOLIATE_BASE = `${import.meta.env.BASE_URL}foliate-js/`;

export interface FoliateStoredAnnotation {
  value: string;
  color: string;
  mark_type: string;
  note?: string;
}

export function toFoliateAnnotation(ann: Annotation): FoliateStoredAnnotation | null {
  if (ann.anchor_type !== "cfi") return null;
  return {
    value: ann.anchor_value,
    color: ann.color,
    mark_type: ann.mark_type || DEFAULT_ANNOTATION_MARK_TYPE,
    note: ann.note_text ?? undefined,
  };
}

export function toFoliateAnnotations(items: Annotation[]): FoliateStoredAnnotation[] {
  return items.map(toFoliateAnnotation).filter((item): item is FoliateStoredAnnotation => item != null);
}

export async function resolveCfiSectionIndex(cfi: string): Promise<number | null> {
  const { parse, fake } = await import(/* @vite-ignore */ `${FOLIATE_BASE}epubcfi.js`) as {
    parse: (value: string) => { parent?: unknown[] } & unknown[];
    fake: { toIndex: (parts: { index: number }) => number };
  };

  try {
    const parts = parse(cfi);
    const spineParts = (parts.parent ?? parts) as Array<{ index: number }>;
    const index = fake.toIndex(spineParts.shift()!);
    return Number.isFinite(index) ? index : null;
  } catch {
    return null;
  }
}

export async function reapplyAnnotationsForSection(
  view: FoliateViewElement,
  items: FoliateStoredAnnotation[],
  sectionIndex: number,
): Promise<void> {
  for (const ann of items) {
    const annIndex = await resolveCfiSectionIndex(ann.value);
    if (annIndex === sectionIndex) {
      await view.addAnnotation(ann);
    }
  }
}

export function setupFoliateAnnotationRestore(
  view: FoliateViewElement,
  getItems: () => FoliateStoredAnnotation[],
  onDraw: (detail: {
    draw: (fn: unknown, opts: { color?: string }) => void;
    annotation: { color?: string; mark_type?: string };
  }) => void,
): () => void {
  const drawHandler = (event: Event) => {
    onDraw((event as CustomEvent).detail);
  };

  const overlayHandler = (event: Event) => {
    const { index } = (event as CustomEvent<{ index: number }>).detail;
    void reapplyAnnotationsForSection(view, getItems(), index);
  };

  view.addEventListener("draw-annotation", drawHandler);
  view.addEventListener("create-overlay", overlayHandler);

  return () => {
    view.removeEventListener("draw-annotation", drawHandler);
    view.removeEventListener("create-overlay", overlayHandler);
  };
}
