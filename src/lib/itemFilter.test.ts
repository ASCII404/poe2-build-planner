import { describe, expect, it } from "vitest";
import { buildBlocks, blockText, composeFilter, defaultOptions, HEADER, rgbOf, hexOf, stripOurs, type FilterGear } from "./itemFilter";

const staves = ["Sinister Quarterstaff", "Striking Quarterstaff", "Aegis Quarterstaff", "Wrapped Quarterstaff", "Long Quarterstaff"];
const gear: FilterGear[] = [
  { slot: "Weapon 1", name: "Storm Pole", base: "Striking Quarterstaff", rarity: "RARE", kind: "Staff: Warstaff", similar: staves.map((name, i) => ({ name, level: 80 - i * 10 })) },
  { slot: "Helmet", name: "Thrillsteel", base: "Hunter Hood", rarity: "UNIQUE", kind: "Helmet: Evasion", similar: [{ name: "Hunter Hood", level: 1 }] },
  { slot: "Flask 1", name: "Life Flask", base: "Ultimate Life Flask", rarity: "MAGIC", kind: "Flask: Life", similar: [{ name: "Ultimate Life Flask", level: 60 }] },
];

describe("item filter", () => {
  it("makes a rule for uniques, own bases and the best bases of each kind", () => {
    const o = defaultOptions("Monk");
    o.similarTop = 3;
    o.minItemLevel = 75;
    const blocks = buildBlocks(gear, o);
    expect(blocks.map((b) => b.kind)).toEqual(["unique", "exact", "similar"]);
    expect(blocks[0].conditions).toEqual(["Rarity Unique", 'BaseType == "Hunter Hood"']);
    expect(blocks[0].comment).toContain("Thrillsteel");
    expect(blocks[1].conditions[1]).toBe('BaseType == "Striking Quarterstaff" "Ultimate Life Flask"');
    // Top 3 quarterstaves, minus the one already in "your bases".
    expect(blocks[2].conditions).toEqual(["Rarity Magic Rare", "ItemLevel >= 75", 'BaseType == "Sinister Quarterstaff" "Aegis Quarterstaff"']);
    expect(blocks[2].comment).toBe("Other Quarterstaves bases");
  });

  it("leaves out skipped slots and turned-off sections", () => {
    const o = defaultOptions();
    o.skipSlots = ["Flask 1", "Helmet"];
    o.similar = false;
    const blocks = buildBlocks(gear, o);
    expect(blocks).toHaveLength(1);
    expect(blocks[0].conditions[1]).toBe('BaseType == "Striking Quarterstaff"');
  });

  it("writes the game's syntax", () => {
    const o = defaultOptions();
    const text = blockText(buildBlocks(gear, o)[0]);
    expect(text.split("\n")).toEqual([
      "Show # Your uniques: Thrillsteel",
      "\tRarity Unique",
      '\tBaseType == "Hunter Hood"',
      "\tSetFontSize 45",
      "\tSetTextColor 175 96 37",
      "\tSetBorderColor 175 96 37",
      "\tSetBackgroundColor 255 255 255 240",
      "\tPlayAlertSound 6 300",
      "\tPlayEffect Brown",
      "\tMinimapIcon 0 Brown Star",
    ]);
  });

  it("puts the rules on top of the base filter, and can be rebuilt from its own output", () => {
    const o = defaultOptions("Monk");
    const base = { label: "NeverSink", text: "Show\n\tClass \"Currency\"\n" };
    const once = composeFilter(buildBlocks(gear, o), o, base, new Date("2026-12-17"));
    expect(once.startsWith(HEADER)).toBe(true);
    expect(once.indexOf("Your uniques")).toBeLessThan(once.indexOf('Class "Currency"'));
    expect(once.endsWith('Show\n\tClass "Currency"\n\n')).toBe(true);
    // Using our own file as the base doesn't stack the build's rules twice.
    expect(stripOurs(once)).toBe(base.text + "\n");
    const twice = composeFilter(buildBlocks(gear, o), o, { label: "again", text: once }, new Date("2026-12-17"));
    expect(twice.match(/Your uniques/g)).toHaveLength(1);
    expect(stripOurs("Show\n")).toBe("Show\n");
    // A filter made before the app was renamed is still recognised as ours.
    expect(stripOurs(once.replace(HEADER, "# Made by PoE2 Build Planner"))).toBe(base.text + "\n");
  });

  it("keeps names and colours safe", () => {
    const blocks = buildBlocks([{ slot: "Ring 1", name: "x", base: 'Bad "Ring"', rarity: "RARE" }], defaultOptions());
    expect(blocks[0].conditions[1]).toBe('BaseType == "Bad Ring"');
    expect(rgbOf("#ff8000")).toEqual([255, 128, 0]);
    expect(hexOf([255, 128, 0])).toBe("#ff8000");
  });
});
