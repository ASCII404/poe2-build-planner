// Helpers for the Build overview's damage section: the build's label (like
// poe.ninja's "Spark Stormweaver") and readable numbers for each skill.
import type { BuildSummary, SkillDamage, SkillGroup } from "./engine";

/** The skill a group is about: its first enabled active gem, or PoB's label for granted groups. */
export function groupSkillName(g: SkillGroup): string | undefined {
  const active = g.gems.find((x) => !x.support && x.enabled) ?? g.gems.find((x) => !x.support);
  return active?.name ?? (g.display || undefined);
}

/**
 * A short label for the build from the skills it's built around, followed by
 * the ascendancy (or class): "Spark Stormweaver", "Spark + Frost Bomb
 * Stormweaver". The skills are the groups counted in the combined damage;
 * when none are, the main skill. Empty when there's no skill yet.
 */
export function buildLabel(groups: SkillGroup[], mainGroup: number, build: BuildSummary): string {
  const combo = groups.filter((g) => g.enabled && g.full_dps && g.gems.length);
  // The main skill leads when it's part of the combo.
  combo.sort((a, b) => Number(b.index === mainGroup) - Number(a.index === mainGroup));
  let names = [...new Set(combo.map(groupSkillName).filter((n): n is string => !!n))];
  if (!names.length && build.main_skill) names = [build.main_skill];
  if (!names.length) return "";
  const shown = names.slice(0, 3).join(" + ") + (names.length > 3 ? ` +${names.length - 3}` : "");
  const who = build.ascendancy || build.class;
  return who ? `${shown} ${who}` : shown;
}

/** 1234 → "1,234", 45678 → "45.7k", 2345678 → "2.35M". */
export function formatNumber(n: number): string {
  const a = Math.abs(n);
  const sign = n < 0 ? "-" : "";
  if (a >= 1e9) return `${sign}${(a / 1e9).toFixed(2)}B`;
  if (a >= 1e6) return `${sign}${(a / 1e6).toFixed(2)}M`;
  if (a >= 1e4) return `${sign}${(a / 1e3).toFixed(1)}k`;
  if (a >= 100) return `${sign}${Math.round(a).toLocaleString("en-US")}`;
  return sign + a.toFixed(a >= 10 ? 1 : 2).replace(/\.?0+$/, "");
}

/** The numbers that matter for a skill's damage: the minion's for minion skills. */
const damageStats = (s: SkillDamage) =>
  s.minion && s.minion_stats && (s.minion_stats.TotalDPS ?? 0) > 0 ? s.minion_stats : s.stats;

/** A skill's headline damage per second, ailments and damage over time included (PoB's Combined DPS). */
export function skillDps(s: SkillDamage): number {
  const st = damageStats(s);
  return Math.max(st.CombinedDPS ?? 0, st.TotalDPS ?? 0, st.TotalDot ?? 0);
}

export interface SkillLine {
  label: string;
  value: string;
}

/** The detail lines under a skill's DPS, in the order PoB's sidebar shows them. */
export function skillLines(s: SkillDamage): SkillLine[] {
  const st = damageStats(s);
  const out: SkillLine[] = [];
  const add = (label: string, v: number | undefined, unit = "", min = 0) => {
    if (v !== undefined && Number.isFinite(v) && v > min) out.push({ label, value: formatNumber(v) + unit });
  };
  const hit = st.AverageHit ?? st.AverageDamage;
  if ((st.TotalDPS ?? 0) > 0) {
    add("Hit DPS", st.TotalDPS);
    add("Average hit", hit);
    add(s.kind === "spell" ? "Casts per second" : s.kind === "attack" ? "Attacks per second" : "Uses per second", st.Speed);
    add("Crit chance", st.CritChance, "%");
    if (s.kind === "attack" && (st.HitChance ?? 100) < 100) add("Hit chance", st.HitChance, "%");
  }
  add("Damage over time", st.TotalDot);
  add("Ignite DPS", st.IgniteDPS);
  add("Bleed DPS", st.BleedDPS);
  add("Poison DPS", st.PoisonDPS);
  add("Impale DPS", st.ImpaleDPS);
  add("Mana cost", s.stats.ManaCost);
  return out;
}

/**
 * The combined damage to show for the skills marked as the build's combo:
 * PoB's Full DPS when it has one, otherwise nothing.
 */
export function comboTotal(skills: SkillDamage[], fullDps: number): number | undefined {
  return skills.some((s) => s.full_dps) && fullDps > 0 ? fullDps : undefined;
}

/** What the "Count in build damage" tick does, for its tooltip. */
export const COUNT_TIP =
  "Adds this skill to your build's combined damage (Path of Building's \"Include in Full DPS\"). " +
  "The ticked skills are added together into the Combined damage total in Build overview, and they name the build " +
  "in its title, like \"Spark + Frost Bomb Stormweaver\". Unticked skills still show their own damage, but are left " +
  "out of the total and the title.";
