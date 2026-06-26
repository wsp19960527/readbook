import { useEffect, useRef } from "react";
import cytoscape from "cytoscape";
import type { GraphData } from "../../types";
import { applyGraphStyle, graphToCytoscapeElements } from "../../lib/note-graph";

interface Props {
  data: GraphData;
  onSelectNode?: (nodeId: string | null) => void;
}

export function NoteGraphView({ data, onSelectNode }: Props) {
  const containerRef = useRef<HTMLDivElement>(null);
  const cyRef = useRef<cytoscape.Core | null>(null);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;

    const elements = graphToCytoscapeElements(data);
    if (!cyRef.current) {
      cyRef.current = cytoscape({
        container,
        elements,
        layout: { name: "cose", animate: false, padding: 40 },
        minZoom: 0.2,
        maxZoom: 2.5,
      });
      applyGraphStyle(cyRef.current);
      cyRef.current.on("tap", "node", (event) => {
        onSelectNode?.(event.target.id());
      });
      cyRef.current.on("tap", (event) => {
        if (event.target === cyRef.current) {
          onSelectNode?.(null);
        }
      });
    } else {
      const cy = cyRef.current;
      cy.elements().remove();
      cy.add(elements);
      applyGraphStyle(cy);
      cy.layout({ name: "cose", animate: false, padding: 40 }).run();
    }

    const observer = new ResizeObserver(() => {
      cyRef.current?.resize();
      cyRef.current?.fit(undefined, 40);
    });
    observer.observe(container);

    return () => {
      observer.disconnect();
    };
  }, [data, onSelectNode]);

  useEffect(() => {
    return () => {
      cyRef.current?.destroy();
      cyRef.current = null;
    };
  }, []);

  return <div ref={containerRef} className="note-graph-viewport" role="img" aria-label="笔记关系图谱" />;
}
