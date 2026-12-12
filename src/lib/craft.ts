// Helpers for the item crafter: picking tiers and showing rolled values.
import type { CraftSpec, ModSeries, ModTier } from "./engine";

export const DEFAULT_ITEM_LEVEL = 82;

/** Tiers that can roll on an item of this level (mod level <= item level). */
export const tiersFor = (series: ModSeries, itemLevel: number): ModTier[] =>
  series.tiers.filter((t) => t.level <= itemLevel);

/** The best tier an item of this level can have, or the lowest tier. */
export function defaultTier(series: ModSeries, itemLevel: number): ModTier {
  return tiersFor(series, itemLevel)[0] ?? series.tiers[series.tiers.length - 1];
}

const RANGE = /\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)/g;

/** A mod line with its "(min-max)" ranges replaced by the rolled values. */
export function rollText(line: string, range: number): string {
  return line.replace(RANGE, (_, a: string, b: string) => {
    const lo = parseFloat(a);
    const hi = parseFloat(b);
    const decimals = Math.max((a.split(".")[1] ?? "").length, (b.split(".")[1] ?? "").length);
    const v = lo + (hi - lo) * range;
    return decimals ? v.toFixed(decimals) : String(Math.round(v));
  });
}

/** The first range of a tier's lines as [min, max], if it has one. */
export function firstRange(tier: ModTier): [number, number] | null {
  for (const line of tier.lines) {
    const m = /\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)/.exec(line);
    if (m) return [parseFloat(m[1]), parseFloat(m[2])];
  }
  return null;
}

/** The range (0-1) that rolls `value` on a tier's first range. */
export function rangeForValue(tier: ModTier, value: number): number {
  const r = firstRange(tier);
  if (!r || r[1] === r[0]) return 0.5;
  return Math.max(0, Math.min(1, (value - r[0]) / (r[1] - r[0])));
}

/** Mod groups already used by the item's mods, except the one at `skip`. */
export function usedGroups(
  spec: CraftSpec,
  seriesOf: (modId: string) => ModSeries | undefined,
  skip?: { kind: "prefixes" | "suffixes"; index: number },
): Set<string> {
  const out = new Set<string>();
  for (const kind of ["prefixes", "suffixes"] as const) {
    spec[kind].forEach((a, i) => {
      if (skip && skip.kind === kind && skip.index === i) return;
      const g = seriesOf(a.mod_id)?.group;
      if (g) out.add(g);
    });
  }
  return out;
}
