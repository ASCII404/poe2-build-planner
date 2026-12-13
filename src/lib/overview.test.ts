import { describe, expect, it } from "vitest";
import { dollUnit, impactList } from "./overview";

describe("impactList", () => {
  it("shows DPS as a share of the build's DPS without the item, first", () => {
    const list = impactList({ TotalDPS: 500, Life: 60, FireResist: 30 }, { TotalDPS: 1500 });
    expect(list.map((i) => `${i.label} ${i.text}`)).toEqual(["DPS +50%", "Life +60", "Fire Res +30%"]);
  });
  it("marks losses and skips tiny changes", () => {
    const list = impactList({ Mana: -12, Life: 0.01 }, {});
    expect(list).toEqual([{ key: "Mana", label: "Mana", text: "−12", good: false }]);
  });
  it("uses combined DPS when the build reports it", () => {
    const list = impactList({ CombinedDPS: 100, TotalDPS: 80 }, { CombinedDPS: 1100 });
    expect(list.map((i) => i.text)).toEqual(["+10%"]);
  });
});

describe("dollUnit", () => {
  it("grows with the space it has", () => {
    expect(dollUnit(1200, 900)).toBeGreaterThan(dollUnit(600, 500));
    expect(dollUnit(1200, 900)).toBeGreaterThan(90);
  });
  it("is held back by whichever side is shorter", () => {
    expect(dollUnit(3000, 600)).toBe(dollUnit(4000, 600));
    expect(dollUnit(700, 3000)).toBe(dollUnit(700, 4000));
  });
  it("fits the doll in the width it gets", () => {
    const u = dollUnit(900, 5000);
    expect(7.8 * u + 7 * 6 + 34).toBeLessThanOrEqual(900);
  });
  it("stays within its limits", () => {
    expect(dollUnit(0, 0)).toBe(40);
    expect(dollUnit(200, 200)).toBe(40);
    expect(dollUnit(10000, 10000)).toBe(130);
  });
});
