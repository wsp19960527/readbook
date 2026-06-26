import { describe, expect, it } from "vitest";
import { graphToCytoscapeElements, stripNodePrefix } from "./note-graph";

describe("note-graph", () => {
  it("converts graph data to cytoscape elements", () => {
    const elements = graphToCytoscapeElements({
      nodes: [
        {
          id: "note:a",
          label: "A",
          node_type: "note",
          book_id: null,
          book_title: null,
          preview: null,
        },
      ],
      edges: [
        {
          id: "e1",
          source: "note:a",
          target: "note:b",
          edge_type: "reference",
          label: "引用",
        },
      ],
    });
    expect(elements).toHaveLength(2);
  });

  it("strips node prefix", () => {
    expect(stripNodePrefix("note:abc")).toBe("abc");
  });
});
