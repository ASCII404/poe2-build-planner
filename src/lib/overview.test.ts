import { describe, expect, it } from "vitest";
import { impactList } from "./overview";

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
