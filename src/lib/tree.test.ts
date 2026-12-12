import { describe, expect, it } from "vitest";
import type { TreeData, TreeNode } from "./engine";
import { hitTest, makeEdge, prepareTree, searchNodes } from "./tree";

const node = (id: number, x: number, y: number, extra: Partial<TreeNode> = {}): TreeNode => ({
  id,
  x,
  y,
  type: "Normal",
  stats: [],
  links: [],
  ...extra,
});

const data = (nodes: TreeNode[]): TreeData => ({
  tree_version: "1_0",
  nodes,
  groups: { "1": { x: 0, y: 0 } },
  orbit_radii: [0, 100],
  classes: [],
});

describe("makeEdge", () => {
  it("draws nodes on the same orbit as a short arc", () => {
    const a = node(1, 100, 0, { group: 1, orbit: 1 });
    const b = node(2, 0, 100, { group: 1, orbit: 1 });
    const e = makeEdge(a, b, data([a, b]));
    expect(e.arc).toBeDefined();
    expect(e.arc!.r).toBe(100);
    expect(e.arc!.end - e.arc!.start).toBeCloseTo(Math.PI / 2);
  });

  it("takes the short way across the -pi/pi seam", () => {
    const a = node(1, -100, 1, { group: 1, orbit: 1 });
    const b = node(2, -100, -1, { group: 1, orbit: 1 });
    const e = makeEdge(a, b, data([a, b]));
    expect(e.arc!.end - e.arc!.start).toBeLessThan(0.1);
  });

  it("uses a straight line between groups", () => {
    const a = node(1, 0, 0, { group: 1, orbit: 1 });
    const b = node(2, 500, 0, { group: 2, orbit: 1 });
    expect(makeEdge(a, b, data([a, b])).arc).toBeUndefined();
  });
});

describe("prepareTree", () => {
  it("splits ascendancy nodes out and recentres them", () => {
    const nodes = [
      node(1, 0, 0, { links: [2] }),
      node(2, 50, 0),
      node(3, 1000, 1000, { ascendancy: "Titan", links: [4] }),
      node(4, 1200, 1000, { ascendancy: "Titan" }),
    ];
    const t = prepareTree(data(nodes));
    expect(t.main.map((n) => n.id)).toEqual([1, 2]);
    expect(t.mainEdges).toHaveLength(1);
    const titan = t.ascendancies.get("Titan")!;
    expect(titan.nodes.map((n) => [n.x, n.y])).toEqual([
      [-100, 0],
      [100, 0],
    ]);
    expect(titan.edges).toHaveLength(1);
  });
});

describe("hitTest and search", () => {
  const nodes = [node(1, 0, 0, { name: "Heart of Flame", stats: ["+10% Fire"] }), node(2, 100, 0, { type: "Keystone" })];
  it("finds the node under the pointer", () => {
    expect(hitTest(nodes, 5, 5)?.id).toBe(1);
    expect(hitTest(nodes, 160, 0)?.id).toBe(2);
    expect(hitTest(nodes, 50, 200)).toBeUndefined();
  });
  it("searches names and stats", () => {
    expect([...searchNodes(nodes, "fire")]).toEqual([1]);
    expect([...searchNodes(nodes, "f")]).toEqual([]);
  });
});
