// The ascendancy tab: every ascendancy of the class side by side. One is
// chosen at a time (Path of Building keeps a single ascendancy per build);
// once a passive is taken in it, the others are locked until it's reset.
import type { TreeData, TreeNode } from "./engine";
import type { Edge, PreparedTree } from "./tree";

export type AscendancyState = "open" | "chosen" | "locked";

export interface AscendancyCard {
  id: number;
  name: string;
  nodes: TreeNode[];
  edges: Edge[];
  art?: string;
  state: AscendancyState;
}

type ClassInfo = TreeData["classes"][number];

/** Passives taken in an ascendancy, not counting its free start node. */
export function ascendancyPointsTaken(tree: PreparedTree, name: string | null, allocated: Set<number>): number {
  if (!name) return 0;
  let n = 0;
  for (const id of allocated) {
    const node = tree.byId.get(id);
    if (node?.ascendancy === name && node.type !== "AscendClassStart") n++;
  }
  return n;
}

/** One card per ascendancy of the class, in Path of Building's order. */
export function ascendancyCards(
  tree: PreparedTree,
  cls: ClassInfo | null,
  chosen: string | null,
  allocated: Set<number>,
): AscendancyCard[] {
  if (!cls) return [];
  const locked = ascendancyPointsTaken(tree, chosen, allocated) > 0;
  const cards: AscendancyCard[] = [];
  for (const a of cls.ascendancies) {
    const view = tree.ascendancies.get(a.name);
    if (!view) continue;
    const state: AscendancyState = a.name === chosen ? "chosen" : locked ? "locked" : "open";
    cards.push({ id: a.id, name: a.name, nodes: view.nodes, edges: view.edges, art: view.art, state });
  }
  return cards;
}

/**
 * What a click on an ascendancy passive does: take or remove it in the
 * chosen ascendancy, choose its ascendancy first, or nothing when that
 * ascendancy is locked.
 */
export function ascendancyClick(
  node: TreeNode,
  cards: AscendancyCard[],
): { kind: "toggle" } | { kind: "choose"; id: number; take: boolean } | { kind: "locked" } {
  const card = cards.find((c) => c.name === node.ascendancy);
  if (!card || card.state === "chosen") return { kind: "toggle" };
  if (card.state === "locked") return { kind: "locked" };
  return { kind: "choose", id: card.id, take: node.type !== "AscendClassStart" };
}
