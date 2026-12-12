import { describe, expect, it } from "vitest";
import { defaultTier, rangeForValue, rollText, usedGroups } from "./craft";
import type { ModSeries } from "./engine";

const life: ModSeries = {
  key: "Prefix:1", label: "+# to maximum Life", group: "IncreasedLife",
  tiers: [
    { mod_id: "Life3", tier: 1, affix: "A", level: 80, lines: ["+(150-174) to maximum Life"] },
    { mod_id: "Life2", tier: 2, affix: "B", level: 44, lines: ["+(100-119) to maximum Life"] },
    { mod_id: "Life1", tier: 3, affix: "C", level: 1, lines: ["+(10-19) to maximum Life"] },
  ],
};

describe("craft helpers", () => {
  it("picks the best tier the item level allows", () => {
    expect(defaultTier(life, 82).mod_id).toBe("Life3");
    expect(defaultTier(life, 60).mod_id).toBe("Life2");
  });
  it("rolls ranges in text", () => {
    expect(rollText("+(150-174) to maximum Life", 0)).toBe("+150 to maximum Life");
    expect(rollText("+(150-174) to maximum Life", 1)).toBe("+174 to maximum Life");
    expect(rollText("Adds (2-4) to (5-8) Fire Damage", 0.5)).toBe("Adds 3 to 7 Fire Damage");
    expect(rollText("(0.5-1.5)% of Damage Leeched", 0.5)).toBe("1.0% of Damage Leeched");
  });
  it("maps a value back to a roll", () => {
    expect(rangeForValue(life.tiers[0], 162)).toBeCloseTo(0.5);
    expect(rangeForValue(life.tiers[0], 999)).toBe(1);
  });
  it("finds groups in use", () => {
    const spec = { base_id: "x", rarity: "RARE" as const, prefixes: [{ mod_id: "Life3", range: 0.5 }], suffixes: [] };
    const seriesOf = (id: string) => (id.startsWith("Life") ? life : undefined);
    expect([...usedGroups(spec, seriesOf)]).toEqual(["IncreasedLife"]);
    expect([...usedGroups(spec, seriesOf, { kind: "prefixes", index: 0 })]).toEqual([]);
  });
});
