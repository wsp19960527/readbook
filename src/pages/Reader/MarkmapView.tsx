import { useEffect, useRef } from "react";
import { Markmap } from "markmap-view";
import { mindmapTreeToPureNode, parseMindmapTree } from "../../lib/mindmap";

interface Props {
  contentJson: string;
}

export function MarkmapView({ contentJson }: Props) {
  const containerRef = useRef<HTMLDivElement>(null);
  const svgRef = useRef<SVGSVGElement>(null);
  const markmapRef = useRef<Markmap | null>(null);

  useEffect(() => {
    const svg = svgRef.current;
    const container = containerRef.current;
    if (!svg || !container) return;

    const tree = parseMindmapTree(contentJson);
    if (!tree) return;

    const data = mindmapTreeToPureNode(tree);
    if (!markmapRef.current) {
      markmapRef.current = Markmap.create(
        svg,
        {
          autoFit: true,
          zoom: true,
          pan: true,
          initialExpandLevel: 4,
          maxWidth: 280,
        },
        data,
      );
    } else {
      void markmapRef.current.setData(data);
      void markmapRef.current.fit();
    }

    const observer = new ResizeObserver(() => {
      void markmapRef.current?.fit();
    });
    observer.observe(container);

    return () => {
      observer.disconnect();
      markmapRef.current?.destroy();
      markmapRef.current = null;
    };
  }, [contentJson]);

  return (
    <div ref={containerRef} className="mindmap-viewport">
      <svg ref={svgRef} className="mindmap-svg" role="img" aria-label="书籍思维导图" />
    </div>
  );
}
