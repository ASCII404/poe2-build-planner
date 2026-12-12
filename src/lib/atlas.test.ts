import { describe, expect, it } from "vitest";
import { describeStat, neighbours, pathTo, pointsByTree, withoutNode, type AtlasData, type AtlasNode } from "./atlas";

const node = (id: number, links: number[], subtree: string | null = null): AtlasNode => ({
  id, x: 0, y: 0, type: "Normal", stats: [], links, skill_id: `n${id}`, subtree, stat_ids: [],
});

// 1 (root) - 2 - 3 - 4, and 2 - 5; 10 (Breach root) - 11
const data: AtlasData = {
  tree_version: "atlas",
  nodes: [node(1, [2]), node(2, [3, 5]), node(3, []), node(4, [3]), node(5, []), node(10, [11], "Breach"), node(11, [], "Breach")],
  groups: {},
  orbit_radii: [],
  classes: [],
  roots: [1, 10],
  subtrees: [{ id: "Breach" }],
};
const adj = neighbours(data);

describe("atlas allocation", () => {
  it("finds the path from the allocated set to a node", () => {
    expect(pathTo(4, new Set(), data.roots, adj)).toEqual([2, 3, 4]);
    expect(pathTo(4, new Set([2]), data.roots, adj)).toEqual([3, 4]);
    expect(pathTo(11, new Set(), data.roots, adj)).toEqual([11]);
  });

  it("removes what only connected through a removed node", () => {
    expect([...withoutNode(2, new Set([2, 3, 4, 5]), data.roots, adj)]).toEqual([]);
    expect([...withoutNode(3, new Set([2, 3, 4, 5]), data.roots, adj)].sort()).toEqual([2, 5]);
  });

  it("counts points per tree, start points free", () => {
    const p = pointsByTree(data, new Set([1, 2, 3, 10, 11]));
    expect(p.get("Core")).toBe(2);
    expect(p.get("Breach")).toBe(1);
  });

  it("makes stat ids readable", () => {
    expect(describeStat("map_ritual_tribute_+%", 5)).toBe("5% increased ritual tribute");
    expect(describeStat("map_monster_potency_+%", -10)).toBe("10% reduced monster potency");
    expect(describeStat("map_ritual_encircled_chance_%", 20)).toBe("Ritual encircled chance: 20%");
    expect(describeStat("map_spirits_spawn_in_ritual_circles", 1)).toBe("Spirits spawn in ritual circles");
  });
});
