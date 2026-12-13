import { describe, expect, it } from "vitest";
import { buildProfile, radarPoints } from "./radar";

const score = (stats: Record<string, number>, key: string, damage?: number) =>
  buildProfile(stats, damage).find((a) => a.key === key)!;

describe("buildProfile", () => {
  it("scores damage and effective HP on a log scale", () => {
    expect(score({ TotalDPS: 10 }, "damage").score).toBe(0);
    expect(score({ TotalDPS: 1e4 }, "damage").score).toBeCloseTo(0.5);
    expect(score({ TotalDPS: 1e9 }, "damage").score).toBe(1);
    expect(score({ TotalDPS: 100 }, "damage", 2e5).text).toBe("200.0k DPS");
    expect(score({ TotalEHP: 1e5 }, "ehp").score).toBe(1);
  });
  it("combines armour, evasion and block into one mitigation", () => {
    const m = score({ PhysicalDamageReduction: 50, EvadeChance: 50, BlockChance: 0 }, "mitigation");
    expect(m.score).toBeCloseTo(0.75);
    expect(m.text).toBe("75%");
  });
  it("caps resistances at 75% and counts chaos a quarter", () => {
    const r = score({ FireResist: 90, ColdResist: 75, LightningResist: 75, ChaosResist: 0 }, "resists");
    expect(r.score).toBeCloseTo(0.75);
    expect(r.text).toBe("90/75/75/0");
    expect(score({ FireResist: -50, ColdResist: -50, LightningResist: -50, ChaosResist: -50 }, "resists").score).toBe(0);
  });
  it("handles an empty build", () => {
    for (const a of buildProfile({})) expect(Number.isFinite(a.score)).toBe(true);
    expect(score({}, "movement").text).toBe("0%");
  });
});

describe("radarPoints", () => {
  it("starts straight up", () => {
    const [p] = radarPoints([1, 1, 1, 1], 100, 100, 50);
    expect(p[0]).toBeCloseTo(100);
    expect(p[1]).toBeCloseTo(50);
  });
});
