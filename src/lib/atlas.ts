import { gameDataUrl } from "./gameData";
// The Atlas passive tree (public/atlas, built by scripts/convert-atlas.py from
// data copied out of the player's own game install). Allocation rules are the
// game's: a passive needs a path to a start point; removing one also removes
// what only connected through it. Points are counted per tree: the core tree
// and each league tree (Breach, Ritual, ...) have their own.
import type { TreeData, TreeNode } from "./engine";

export interface AtlasNode extends TreeNode {
  skill_id: string;
  subtree: string | null;
  stat_ids: { id: string; value: number | null }[];
}

export interface AtlasData extends TreeData {
  nodes: AtlasNode[];
  roots: number[];
  subtrees: { id: string; description?: string }[];
}

/** Undirected neighbours of every node. */
export function neighbours(data: AtlasData): Map<number, number[]> {
  const out = new Map<number, number[]>(data.nodes.map((n) => [n.id, []]));
  for (const n of data.nodes) {
    for (const id of n.links) {
      if (!out.has(id) || id === n.id) continue;
      if (!out.get(n.id)!.includes(id)) out.get(n.id)!.push(id);
      if (!out.get(id)!.includes(n.id)) out.get(id)!.push(n.id);
    }
  }
  return out;
}

/** Shortest path of unallocated nodes that connects `target` to the allocated set (roots count as allocated). */
export function pathTo(target: number, allocated: Set<number>, roots: number[], adj: Map<number, number[]>): number[] {
  const have = (id: number) => allocated.has(id) || roots.includes(id);
  if (have(target)) return [];
  const prev = new Map<number, number>();
  const queue = [target];
  prev.set(target, target);
  while (queue.length) {
    const id = queue.shift()!;
    for (const next of adj.get(id) ?? []) {
      if (prev.has(next)) continue;
      prev.set(next, id);
      if (have(next)) {
        const path: number[] = [];
        for (let cur = id; ; cur = prev.get(cur)!) {
          path.push(cur);
          if (cur === target) break;
        }
        return path;
      }
      queue.push(next);
    }
  }
  return [];
}

/** Allocated nodes still connected to a start point once `removed` is taken away. */
export function withoutNode(removed: number, allocated: Set<number>, roots: number[], adj: Map<number, number[]>): Set<number> {
  const keep = new Set<number>();
  const queue = roots.filter((r) => r !== removed);
  const seen = new Set(queue);
  while (queue.length) {
    const id = queue.shift()!;
    for (const next of adj.get(id) ?? []) {
      if (seen.has(next) || next === removed || !allocated.has(next)) continue;
      seen.add(next);
      keep.add(next);
      queue.push(next);
    }
  }
  return keep;
}

/** Points spent per tree ("Core" for the main Atlas tree). Start points are free. */
export function pointsByTree(data: AtlasData, allocated: Set<number>): Map<string, number> {
  const out = new Map<string, number>([["Core", 0], ...data.subtrees.map((s) => [s.id, 0] as [string, number])]);
  for (const n of data.nodes) {
    if (!allocated.has(n.id) || data.roots.includes(n.id)) continue;
    const key = n.subtree ?? "Core";
    out.set(key, (out.get(key) ?? 0) + 1);
  }
  return out;
}

/**
 * Readable text for a stat the app has no description for yet:
 * "map_ritual_tribute_+%" with 5 -> "5% increased ritual tribute".
 */
export function describeStat(id: string, value: number | null): string {
  let words = id.replace(/^map_/, "").replace(/^dummy_display_/, "");
  let v = value ?? 0;
  let text: string;
  if (/_permyriad/.test(words)) {
    v = v / 100;
    words = words.replace(/_permyriad/, "");
  }
  if (/_\+%(_final)?$/.test(words) || /_\+%_/.test(words)) {
    const name = words.replace(/_\+%(_final)?/, "").replace(/_/g, " ");
    text = `${Math.abs(v)}% ${v < 0 ? "reduced" : "increased"} ${name}`;
  } else if (/_%/.test(words)) {
    text = `${words.replace(/_%/g, "").replace(/_/g, " ")}: ${v}%`;
  } else if (value === null || value === 0 || value === 1) {
    text = words.replace(/_/g, " ");
  } else {
    text = `${words.replace(/_/g, " ")}: ${v}`;
  }
  return text.charAt(0).toUpperCase() + text.slice(1);
}

export async function loadAtlas(base = gameDataUrl("atlas/")): Promise<AtlasData | null> {
  try {
    const res = await fetch(`${base}atlas.json`);
    if (!res.ok) return null;
    const data = (await res.json()) as AtlasData;
    // The game's own wording when the export had its stat descriptions.
    for (const n of data.nodes) if (!n.stats?.length) n.stats = n.stat_ids.map((s) => describeStat(s.id, s.value));
    return data;
  } catch {
    return null;
  }
}
