import type { Core, ElementDefinition, NodeSingular } from "cytoscape";
import type { GraphData, GraphEdge, GraphNode } from "../types";

export const NOTE_LINK_TYPES = [
  { id: "reference", label: "引用" },
  { id: "related", label: "相关" },
  { id: "contrast", label: "对比" },
] as const;

export function graphToCytoscapeElements(data: GraphData): ElementDefinition[] {
  const nodes: ElementDefinition[] = data.nodes.map((node) => ({
    data: {
      id: node.id,
      label: node.label,
      nodeType: node.node_type,
      bookId: node.book_id ?? "",
      bookTitle: node.book_title ?? "",
      preview: node.preview ?? "",
    },
  }));

  const edges: ElementDefinition[] = data.edges.map((edge) => ({
    data: {
      id: edge.id,
      source: edge.source,
      target: edge.target,
      edgeType: edge.edge_type,
      label: edge.label ?? "",
    },
  }));

  return [...nodes, ...edges];
}

export function nodeColor(nodeType: string): string {
  switch (nodeType) {
    case "book":
      return "#6c5ce7";
    case "annotation":
      return "#f39c12";
    default:
      return "#0984e3";
  }
}

export function applyGraphStyle(cy: Core) {
  cy.style()
    .selector("node")
    .style({
      label: "data(label)",
      "text-wrap": "wrap",
      "text-max-width": "120px",
      "font-size": 11,
      "background-color": (ele) => nodeColor(ele.data("nodeType")),
      color: "#fff",
      "text-valign": "center",
      "text-halign": "center",
      width: (ele: NodeSingular) => (ele.data("nodeType") === "book" ? 56 : 42),
      height: (ele: NodeSingular) => (ele.data("nodeType") === "book" ? 56 : 42),
    })
    .selector("edge")
    .style({
      width: 2,
      "line-color": "#b2bec3",
      "target-arrow-color": "#b2bec3",
      "target-arrow-shape": "triangle",
      "curve-style": "bezier",
      label: "data(label)",
      "font-size": 9,
      color: "#636e72",
      "text-background-opacity": 1,
      "text-background-color": "#fff",
      "text-background-padding": "2px",
    })
    .selector(":selected")
    .style({
      "border-width": 3,
      "border-color": "#2d3436",
    })
    .update();
}

export function stripNodePrefix(nodeId: string): string {
  const idx = nodeId.indexOf(":");
  return idx >= 0 ? nodeId.slice(idx + 1) : nodeId;
}

export function isNoteNode(node: GraphNode): boolean {
  return node.node_type === "note";
}

export function edgeEndpoints(edge: GraphEdge): { source: string; target: string } {
  return { source: edge.source, target: edge.target };
}
