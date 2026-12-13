import { describe, expect, it } from "vitest";
import type { TreeData, TreeNode } from "./engine";
import { prepareTree } from "./tree";
import { ascendancyCards, ascendancyClick, ascendancyPointsTaken } from "./ascendancy";

const node = (id: number, x: number, y: number, extra: Partial<TreeNode> = {}): TreeNode => ({
  id,
  x,
  y,
  type: "Normal",
  stats: [],
  links: [],
  ...extra,
});

const ranger = {
  id: 2,
  name: "Ranger",
  start_node: 1,
  ascendancies: [
    { id: 1, name: "Deadeye", start_node: 10 },
    { id: 2, name: "Pathfinder", start_node: 20 },
  ],
};

const data: TreeData = {
  tree_version: "1_0",
  nodes: [
    node(1, 0, 0, { type: "ClassStart" }),
    node(10, 1000, 0, { type: "AscendClassStart", ascendancy: "Deadeye", links: [11] }),
    node(11, 1100, 0, { ascendancy: "Deadeye" }),
    node(20, 3000, 0, { type: "AscendClassStart", ascendancy: "Pathfinder", links: [21] }),
    node(21, 3100, 0, { ascendancy: "Pathfinder" }),
  ],
  groups: {},
  orbit_radii: [0],
  classes: [ranger],
};
const tree = prepareTree(data);

describe("ascendancyCards", () => {
  it("shows every ascendancy of the class, all open before one is chosen", () => {
    const cards = ascendancyCards(tree, ranger, null, new Set([1]));
    expect(cards.map((c) => [c.name, c.state])).toEqual([
      ["Deadeye", "open"],
      ["Pathfinder", "open"],
    ]);
    expect(cards[0].nodes.map((n) => n.id)).toEqual([10, 11]);
  });

  it("keeps the others open while the chosen one has no passives taken", () => {
    const cards = ascendancyCards(tree, ranger, "Deadeye", new Set([1, 10]));
    expect(cards.map((c) => c.state)).toEqual(["chosen", "open"]);
  });

  it("locks the others once a passive is taken in the chosen one", () => {
    const cards = ascendancyCards(tree, ranger, "Deadeye", new Set([1, 10, 11]));
    expect(cards.map((c) => c.state)).toEqual(["chosen", "locked"]);
  });

  it("is empty without a class", () => {
    expect(ascendancyCards(tree, null, null, new Set())).toEqual([]);
  });
});

describe("ascendancyPointsTaken", () => {
  it("doesn't count the free start node", () => {
    expect(ascendancyPointsTaken(tree, "Deadeye", new Set([10]))).toBe(0);
    expect(ascendancyPointsTaken(tree, "Deadeye", new Set([10, 11, 21]))).toBe(1);
    expect(ascendancyPointsTaken(tree, null, new Set([10, 11]))).toBe(0);
  });
});

describe("ascendancyClick", () => {
  const byId = (id: number) => data.nodes.find((n) => n.id === id)!;

  it("chooses an open ascendancy and takes the clicked passive", () => {
    const cards = ascendancyCards(tree, ranger, null, new Set());
    expect(ascendancyClick(byId(21), cards)).toEqual({ kind: "choose", id: 2, take: true });
    expect(ascendancyClick(byId(20), cards)).toEqual({ kind: "choose", id: 2, take: false });
  });

  it("toggles passives in the chosen ascendancy", () => {
    const cards = ascendancyCards(tree, ranger, "Deadeye", new Set([10, 11]));
    expect(ascendancyClick(byId(11), cards)).toEqual({ kind: "toggle" });
  });

  it("does nothing in a locked ascendancy", () => {
    const cards = ascendancyCards(tree, ranger, "Deadeye", new Set([10, 11]));
    expect(ascendancyClick(byId(21), cards)).toEqual({ kind: "locked" });
  });
});
