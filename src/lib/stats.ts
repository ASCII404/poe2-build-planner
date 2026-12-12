// Picks and formats the headline numbers shown at the top of the stats view.
import type { BuildSummary, CalcResult, SidebarLine } from "./engine";

export interface KeyStat {
  key: string;
  label: string;
  value: string;
  tone?: "good" | "bad";
}

const int = (n: number) => Math.round(n).toLocaleString("en-US");
const dps = (n: number) =>
  n >= 1e6 ? `${(n / 1e6).toFixed(2)}M` : n >= 1e4 ? `${(n / 1e3).toFixed(1)}k` : n.toFixed(1);
const pct = (n: number) => `${Math.round(n)}%`;

const RES_CAP = 75;

/** The headline stats, in display order. Stats PoB didn't report are skipped. */
export function keyStats(stats: Record<string, number>): KeyStat[] {
  const out: KeyStat[] = [];
  const add = (key: string, label: string, fmt: (n: number) => string, tone?: (n: number) => KeyStat["tone"]) => {
    const v = stats[key];
    if (typeof v === "number" && Number.isFinite(v)) out.push({ key, label, value: fmt(v), tone: tone?.(v) });
  };
  const dpsKey = (stats.CombinedDPS ?? 0) > 0 ? "CombinedDPS" : "TotalDPS";
  add(dpsKey, "DPS", dps);
  add("Life", "Life", int);
  if ((stats.EnergyShield ?? 0) > 0) add("EnergyShield", "Energy Shield", int);
  add("Mana", "Mana", int);
  add("Spirit", "Spirit", int);
  add("TotalEHP", "Effective HP", int);
  const resTone = (n: number) => (n >= RES_CAP ? "good" : n < 0 ? "bad" : undefined);
  add("FireResist", "Fire Res", pct, resTone);
  add("ColdResist", "Cold Res", pct, resTone);
  add("LightningResist", "Lightning Res", pct, resTone);
  add("ChaosResist", "Chaos Res", pct, (n) => (n < 0 ? "bad" : undefined));
  return out;
}

/** "Level 60 Sorceress (Stormweaver), Fireball" */
export function describeBuild(b: BuildSummary): string {
  const who = [b.level ? `Level ${b.level}` : null, b.class ?? null].filter(Boolean).join(" ");
  const asc = b.ascendancy ? ` (${b.ascendancy})` : "";
  const skill = b.main_skill ? `, ${b.main_skill}` : "";
  return `${who || "Unknown character"}${asc}${skill}`;
}

/** Splits PoB's sidebar into groups at its separators, dropping empty groups. */
export function sidebarGroups(lines: SidebarLine[]): SidebarLine[][] {
  const groups: SidebarLine[][] = [[]];
  for (const l of lines) {
    if (l.separator) groups.push([]);
    else if (l.label) groups[groups.length - 1].push(l);
  }
  return groups.filter((g) => g.length > 0);
}

export type { CalcResult };
