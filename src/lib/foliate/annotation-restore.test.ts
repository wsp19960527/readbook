import { describe, expect, it } from "vitest";
import { toFoliateAnnotation } from "./annotation-restore";
import type { Annotation } from "../../types";

describe("toFoliateAnnotation", () => {
  it("maps db annotation to foliate payload", () => {
    const ann: Annotation = {
      id: "1",
      book_id: "b1",
      chapter_id: null,
      anchor_type: "cfi",
      anchor_value: "epubcfi(/6/4!/2/4,/1:0,/1:5)",
      color: "green",
      mark_type: "underline",
      selected_text: "hello",
      note_text: "note",
      created_at: "",
      updated_at: "",
    };

    expect(toFoliateAnnotation(ann)).toEqual({
      value: ann.anchor_value,
      color: "green",
      mark_type: "underline",
      note: "note",
    });
  });
});
