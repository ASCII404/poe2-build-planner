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

export interface SidebarSection {
  title: string;
  lines: SidebarLine[];
}

// What a block of PoB's sidebar is about, from its first line.
function sectionTitle(group: SidebarLine[]): string {
  const label = (group[0]?.label ?? "").toLowerCase();
  if (/resist/.test(label)) return "Resistances";
  if (/^(strength|dexterity|intelligence|omniscience)/.test(label)) return "Attributes";
  if (/movement speed|presence/.test(label)) return "Other";
  if (/cost/.test(label)) return "Offence";
  if (/max hit|hit pool|life|mana|energy shield|spirit|evasion|armour|ward|block|damage reduction|ehp|deflect|regen|recovery|leech|darkness/.test(label)) return "Defence";
  if (/damage|dps|attack|cast|crit|hit|accuracy|speed|projectile|area|duration|stun|ailment|ignite|poison|bleed|shock|freeze|chill/.test(label)) return "Offence";
  return "Other";
}

/**
 * PoB's sidebar blocks under headings (Offence, Defence, ...), each heading
 * once, where it first comes up. PoB lists some stats twice in a row under
 * one name (Unreserved Spirit as an amount and as a percentage): those
 * share a line, "50 · 25%".
 */
export function sidebarSections(lines: SidebarLine[]): SidebarSection[] {
  const out: SidebarSection[] = [];
  for (const group of sidebarGroups(lines)) {
    const title = sectionTitle(group);
    let section = out.find((s) => s.title === title);
    if (!section) out.push((section = { title, lines: [] }));
    for (const line of group) {
      const prev = section.lines[section.lines.length - 1];
      if (prev && prev.label === line.label) {
        section.lines[section.lines.length - 1] = {
          ...prev,
          value: [prev.value, line.value].filter((v) => v !== undefined && v !== "").join(" · "),
        };
      } else {
        section.lines.push(line);
      }
    }
  }
  return out;
}

/**
 * What to ask the engine to explain a headline stat: the main skill's full
 * damage breakdown for DPS, otherwise the sidebar line PoB explains it on.
 */
export function breakdownQuery(key: string, sidebar: SidebarLine[]): { stat: string } | { line: number } | null {
  if (key === "TotalDPS" || key === "CombinedDPS" || key === "FullDPS") return { stat: "dps" };
  const line = sidebar.find((l) => l.stat === key && l.line);
  return line?.line ? { line: line.line } : null;
}

export type { CalcResult };

// Stats where a smaller number is better.
const LOWER_IS_BETTER = new Set<string>([]);

/** Signed change per stat between two results, e.g. { Life: { text: "+12", good: true } }. */
export function statDeltas(
  before: Record<string, number>,
  after: Record<string, number>,
): Record<string, { text: string; good: boolean }> {
  const out: Record<string, { text: string; good: boolean }> = {};
  for (const key of Object.keys(after)) {
    const a = before[key] ?? 0;
    const b = after[key];
    const d = b - a;
    if (!Number.isFinite(d) || Math.abs(d) < 0.05) continue;
    const abs = Math.abs(d);
    const mag = abs >= 1e6 ? `${(abs / 1e6).toFixed(2)}M` : abs >= 1e4 ? `${(abs / 1e3).toFixed(1)}k` : abs >= 10 ? Math.round(abs).toLocaleString("en-US") : abs.toFixed(1);
    const up = d > 0;
    out[key] = { text: `${up ? "+" : "−"}${mag}`, good: LOWER_IS_BETTER.has(key) ? !up : up };
  }
  return out;
}
