// Geometry for drawing PoB2's passive tree: which connections are arcs,
// bounds, hit testing and search. Kept free of rendering code so it can be
// unit tested.
import type { TreeData, TreeNode } from "./engine";

export interface Edge {
  a: TreeNode;
  b: TreeNode;
  /** Set when both nodes sit on the same orbit of the same group: draw an arc. */
  arc?: { cx: number; cy: number; r: number; start: number; end: number };
}

export interface PreparedTree {
  data: TreeData;
  byId: Map<number, TreeNode>;
  /** Main-tree nodes (no ascendancy nodes). */
  main: TreeNode[];
  mainEdges: Edge[];
  /**
   * Ascendancy name -> its nodes and edges, recentred on (0, 0): on the
   * centre of its artwork when the tree has one, else on its nodes.
   */
  ascendancies: Map<string, { nodes: TreeNode[]; edges: Edge[]; art?: string }>;
  bounds: Bounds;
}

export interface Bounds {
  minX: number;
  minY: number;
  maxX: number;
  maxY: number;
}

// Half the size of each node's frame in GGG's art, in tree units.
const NODE_RADIUS: Record<string, number> = {
  Keystone: 110,
  Notable: 76,
  Socket: 76,
  ClassStart: 60,
  AscendClassStart: 45,
  AtlasStart: 60,
};

export const nodeRadius = (n: TreeNode) =>
  n.ascendancy && n.type === "Notable" ? 102 : n.ascendancy && n.type === "Normal" ? 80 : (NODE_RADIUS[n.type] ?? 51);

/** Angle of a point around a centre, in the same convention as canvas arcs. */
const angleOf = (cx: number, cy: number, x: number, y: number) => Math.atan2(y - cy, x - cx);

export function makeEdge(a: TreeNode, b: TreeNode, data: TreeData): Edge {
  if (a.group !== undefined && a.group === b.group && a.orbit !== undefined && a.orbit === b.orbit && a.orbit > 0) {
    const g = data.groups[String(a.group)];
    const r = data.orbit_radii[a.orbit];
    if (g && r) {
      let start = angleOf(g.x, g.y, a.x, a.y);
      let end = angleOf(g.x, g.y, b.x, b.y);
      // Always take the short way round.
      let delta = end - start;
      while (delta > Math.PI) delta -= 2 * Math.PI;
      while (delta < -Math.PI) delta += 2 * Math.PI;
      if (delta < 0) {
        [start, end] = [end, start];
        delta = -delta;
      }
      return { a, b, arc: { cx: g.x, cy: g.y, r, start, end: start + delta } };
    }
  }
  return { a, b };
}

function boundsOf(nodes: TreeNode[]): Bounds {
  const b = { minX: Infinity, minY: Infinity, maxX: -Infinity, maxY: -Infinity };
  for (const n of nodes) {
    b.minX = Math.min(b.minX, n.x);
    b.minY = Math.min(b.minY, n.y);
    b.maxX = Math.max(b.maxX, n.x);
    b.maxY = Math.max(b.maxY, n.y);
  }
  return b;
}

export function prepareTree(data: TreeData): PreparedTree {
  const byId = new Map(data.nodes.map((n) => [n.id, n]));
  const main = data.nodes.filter((n) => !n.ascendancy);
  const edgesFor = (nodes: TreeNode[], allow: (n: TreeNode) => boolean) => {
    const edges: Edge[] = [];
    for (const n of nodes) {
      for (const id of n.links) {
        const m = byId.get(id);
        if (m && allow(m)) edges.push(makeEdge(n, m, data));
      }
    }
    return edges;
  };
  const mainEdges = edgesFor(main, (m) => !m.ascendancy);

  const ascendancies = new Map<string, { nodes: TreeNode[]; edges: Edge[]; art?: string }>();
  const ascArt = new Map<string, { art?: string; x?: number; y?: number }>();
  for (const c of data.classes) for (const a of c.ascendancies) ascArt.set(a.name, { art: a.art, x: a.art_x, y: a.art_y });
  const byAsc = new Map<string, TreeNode[]>();
  for (const n of data.nodes) {
    if (n.ascendancy) {
      if (!byAsc.has(n.ascendancy)) byAsc.set(n.ascendancy, []);
      byAsc.get(n.ascendancy)!.push(n);
    }
  }
  for (const [name, nodes] of byAsc) {
    // Recentre so the ascendancy view can be drawn on its own.
    const b = boundsOf(nodes);
    const art = ascArt.get(name);
    const onArt = art?.x !== undefined && art?.y !== undefined;
    const dx = onArt ? art!.x! : (b.minX + b.maxX) / 2;
    const dy = onArt ? art!.y! : (b.minY + b.maxY) / 2;
    const moved = nodes.map((n) => ({ ...n, x: n.x - dx, y: n.y - dy }));
    const movedById = new Map(moved.map((n) => [n.id, n]));
    const movedGroups: TreeData["groups"] = {};
    for (const n of nodes) {
      const g = n.group !== undefined ? data.groups[String(n.group)] : undefined;
      if (g) movedGroups[String(n.group)] = { x: g.x - dx, y: g.y - dy };
    }
    const local: TreeData = { ...data, groups: movedGroups };
    const edges: Edge[] = [];
    for (const n of moved) {
      for (const id of n.links) {
        const m = movedById.get(id);
        if (m) edges.push(makeEdge(n, m, local));
      }
    }
    ascendancies.set(name, { nodes: moved, edges, art: onArt ? art!.art : undefined });
  }

  return { data, byId, main, mainEdges, ascendancies, bounds: boundsOf(main) };
}

/** The node under a point (tree coordinates), if any. */
export function hitTest(nodes: TreeNode[], x: number, y: number, slack = 1): TreeNode | undefined {
  let best: TreeNode | undefined;
  let bestD = Infinity;
  for (const n of nodes) {
    const r = nodeRadius(n) * slack;
    const dx = n.x - x;
    const dy = n.y - y;
    const d = dx * dx + dy * dy;
    if (d <= r * r && d < bestD) {
      best = n;
      bestD = d;
    }
  }
  return best;
}

/** Ids of nodes whose name or stat text contains the query (case-insensitive). */
export function searchNodes(nodes: TreeNode[], query: string): Set<number> {
  const q = query.trim().toLowerCase();
  const out = new Set<number>();
  if (q.length < 2) return out;
  for (const n of nodes) {
    if (n.name?.toLowerCase().includes(q) || n.stats.some((s) => s.toLowerCase().includes(q))) out.add(n.id);
  }
  return out;
}
