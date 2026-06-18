import { describe, expect, it } from "vitest";
import {
  countMindmapNodes,
  mindmapTreeToPureNode,
  parseMindmapTree,
} from "./mindmap";

const sampleTree = {
  title: "娱乐至死",
  children: [
    {
      title: "媒介即隐喻",
      children: [{ title: "电视语言", children: [] }],
    },
    { title: "印刷术时代", children: [] },
  ],
};

describe("parseMindmapTree", () => {
  it("parses valid json", () => {
    const tree = parseMindmapTree(JSON.stringify(sampleTree));
    expect(tree?.title).toBe("娱乐至死");
    expect(tree?.children).toHaveLength(2);
  });

  it("returns null for invalid json", () => {
    expect(parseMindmapTree("{bad")).toBeNull();
    expect(parseMindmapTree(JSON.stringify({ title: "  ", children: [] }))).toBeNull();
  });
});

describe("mindmapTreeToPureNode", () => {
  it("maps title to content recursively", () => {
    const pure = mindmapTreeToPureNode(sampleTree);
    expect(pure.content).toBe("娱乐至死");
    expect(pure.children[0].content).toBe("媒介即隐喻");
    expect(pure.children[0].children[0].content).toBe("电视语言");
  });
});

describe("countMindmapNodes", () => {
  it("counts all nodes in tree", () => {
    expect(countMindmapNodes(sampleTree)).toBe(4);
  });
});
