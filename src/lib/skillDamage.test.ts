import { describe, expect, it } from "vitest";
import type { SkillGroup } from "./engine";
import { buildLabel, comboTotal, formatNumber, skillDps, skillLines } from "./skillDamage";

const group = (index: number, name: string, extra: Partial<SkillGroup> = {}): SkillGroup => ({
  index,
  enabled: true,
  gems: [
    { name, level: 20, quality: 0, enabled: true },
    { name: "Some Support", level: 20, quality: 0, enabled: true, support: true },
  ],
  ...extra,
});

describe("buildLabel", () => {
  const build = { class: "Sorceress", ascendancy: "Stormweaver", main_skill: "Spark" };
  it("names the main skill and the ascendancy", () => {
    expect(buildLabel([group(1, "Spark"), group(2, "Frost Bomb")], 1, build)).toBe("Spark Stormweaver");
  });
  it("names the combo, main skill first", () => {
    const groups = [group(1, "Frost Bomb", { full_dps: true }), group(2, "Spark", { full_dps: true }), group(3, "Flame Wall")];
    expect(buildLabel(groups, 2, build)).toBe("Spark + Frost Bomb Stormweaver");
  });
  it("leaves out disabled groups and falls back to the class", () => {
    const groups = [group(1, "Spark", { full_dps: true, enabled: false })];
    expect(buildLabel(groups, 1, { class: "Witch", main_skill: "Raise Zombie" })).toBe("Raise Zombie Witch");
  });
  it("is empty without skills", () => {
    expect(buildLabel([], 1, { class: "Witch" })).toBe("");
  });
  it("shortens long combos", () => {
    const groups = ["A", "B", "C", "D", "E"].map((n, i) => group(i + 1, n, { full_dps: true }));
    expect(buildLabel(groups, 1, { class: "Monk" })).toBe("A + B + C +2 Monk");
  });
});

describe("formatNumber", () => {
  it("abbreviates big numbers", () => {
    expect(formatNumber(2345678)).toBe("2.35M");
    expect(formatNumber(45678)).toBe("45.7k");
    expect(formatNumber(1234)).toBe("1,234");
    expect(formatNumber(1.5)).toBe("1.5");
    expect(formatNumber(12.0)).toBe("12");
  });
});

describe("skill numbers", () => {
  it("uses combined DPS and lists the details", () => {
    const s = { group: 1, name: "Fireball", kind: "spell" as const,
      stats: { TotalDPS: 1000, CombinedDPS: 1500, AverageHit: 800, Speed: 1.25, CritChance: 12.5, IgniteDPS: 500, ManaCost: 30 } };
    expect(skillDps(s)).toBe(1500);
    expect(skillLines(s).map((l) => `${l.label}: ${l.value}`)).toEqual([
      "Hit DPS: 1,000", "Average hit: 800", "Casts per second: 1.25", "Crit chance: 12.5%", "Ignite DPS: 500", "Mana cost: 30",
    ]);
  });
  it("uses the minion's numbers for minion skills", () => {
    const s = { group: 1, name: "Raise Zombie", minion: "Zombie", stats: { ManaCost: 10 },
      minion_stats: { TotalDPS: 300, AverageHit: 200, Speed: 1.5 } };
    expect(skillDps(s)).toBe(300);
    expect(skillLines(s)[0]).toEqual({ label: "Hit DPS", value: "300" });
  });
  it("shows a combo total only when skills are marked", () => {
    expect(comboTotal([{ group: 1, name: "A", stats: {} }], 500)).toBeUndefined();
    expect(comboTotal([{ group: 1, name: "A", stats: {}, full_dps: true }], 500)).toBe(500);
  });
});
