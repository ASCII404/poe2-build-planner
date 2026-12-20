import { describe, expect, it } from "vitest";
import { BELT_SLOTS, INVENTORY_H, PANEL_SLOTS, PANEL_W, SIDE_SLOTS, impactList, inventoryScale, slotShown, slotWeaponSet, weaponSlot } from "./overview";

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

describe("inventoryScale", () => {
  it("grows with the space it has", () => {
    expect(inventoryScale(1200, 900)).toBeGreaterThan(inventoryScale(600, 500));
  });
  it("is held back by whichever side is shorter", () => {
    expect(inventoryScale(3000, 600)).toBe(inventoryScale(4000, 600));
    expect(inventoryScale(700, 3000)).toBe(inventoryScale(700, 4000));
  });
  it("fits the inventory in the space it gets", () => {
    const k = inventoryScale(900, 800);
    expect(PANEL_W * k).toBeLessThanOrEqual(900);
    expect(INVENTORY_H * k).toBeLessThanOrEqual(800);
  });
  it("stays within its limits", () => {
    expect(inventoryScale(0, 0)).toBe(0.3);
    expect(inventoryScale(100, 100)).toBe(0.3);
    expect(inventoryScale(10000, 10000)).toBe(1);
  });
});

describe("inventory layout", () => {
  const all = [...PANEL_SLOTS, ...BELT_SLOTS, ...SIDE_SLOTS];
  it("keeps every slot inside the inventory and apart from the others", () => {
    for (const a of all) {
      expect(a.x).toBeGreaterThanOrEqual(0);
      expect(a.x + a.w).toBeLessThanOrEqual(PANEL_W);
      expect(a.y + a.h).toBeLessThanOrEqual(INVENTORY_H);
      for (const b of all) {
        if (a === b) continue;
        const overlap = a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
        expect(overlap, `${a.slot} / ${b.slot}`).toBe(false);
      }
    }
  });
});

describe("weapon sets", () => {
  it("names each set's weapon slots like Path of Building", () => {
    expect(weaponSlot("Weapon 1", 1)).toBe("Weapon 1");
    expect(weaponSlot("Weapon 2", 2)).toBe("Weapon 2 Swap");
    expect(weaponSlot("Weapon 1", 3)).toBe("Weapon 1 Set 3");
    expect(weaponSlot("Helmet", 3)).toBe("Helmet");
    expect([ "Weapon 1", "Weapon 2 Swap", "Weapon 1 Set 3", "Ring 1"].map(slotWeaponSet)).toEqual([1, 2, 3, 0]);
  });
});

describe("slotShown", () => {
  it("shows extra slots only when the build has them or they hold an item", () => {
    expect(slotShown({ slot: "Ring 3", locked: true }, false)).toBe(false);
    expect(slotShown({ slot: "Ring 3" }, false)).toBe(true);
    expect(slotShown({ slot: "Ring 3", locked: true, item: {} }, false)).toBe(true);
    expect(slotShown({ slot: "Arm 1" }, false)).toBe(false);
    expect(slotShown({ slot: "Arm 1", item: {} }, false)).toBe(true);
    expect(slotShown(undefined, true)).toBe(false);
    expect(slotShown({ slot: "Helmet" }, true)).toBe(true);
  });
});

describe("slot names and groups", () => {
  it("names slots the way the game does", async () => {
    const { slotLabel, placeholderBase, hasMods, SLOT_GROUPS, weaponSets } = await import("./overview");
    expect(slotLabel("Flask 1")).toBe("Life Flask");
    expect(slotLabel("Flask 2")).toBe("Mana Flask");
    expect(slotLabel("Weapon 1 Swap")).toBe("Main hand (weapon set II)");
    expect(slotLabel("Weapon 2 Set 3")).toBe("Off hand (weapon set III)");
    expect(slotLabel("Helmet")).toBe("Helmet");
    expect(placeholderBase("Weapon 1 Swap")).toBe(placeholderBase("Weapon 1"));
    expect(hasMods("Arm 1")).toBe(false);
    expect(hasMods("Helmet")).toBe(true);
    // Every gear slot PoB has is in one of the Items tab's groups.
    const all = SLOT_GROUPS.flatMap((g) => g.slots);
    for (const s of [...PANEL_SLOTS, ...BELT_SLOTS, ...SIDE_SLOTS]) expect(all).toContain(s.slot);
    const none = () => undefined;
    expect(weaponSets(none)).toEqual([1, 2]);
    expect(weaponSets((s) => (s === "Weapon 1 Set 3" ? { slot: s } : undefined))).toEqual([1, 2, 3]);
  });
});
