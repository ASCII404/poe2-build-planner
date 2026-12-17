import { describe, expect, it } from "vitest";
import data from "./filterData.json";
import { CATEGORIES, categoryState, composeLootFilter, defaultLootOptions, lootBlocks, namedBases, namedClasses } from "./lootFilter";
import { HEADER } from "./itemFilter";

const allNames = new Set(Object.values(data.names as Record<string, string[]>).flat());

describe("loot filter", () => {
  it("only names classes and bases the game has", () => {
    const classes = new Set(data.classes);
    expect(namedClasses().filter((c) => !classes.has(c))).toEqual([]);
    expect(namedBases().filter((n) => !allNames.has(n))).toEqual([]);
    // BaseType without == matches part of a name: each part must match something.
    const parts = CATEGORIES.flatMap((c) => c.rules.flatMap((r) => r.conditions))
      .filter((c) => c.startsWith("BaseType ") && !c.startsWith("BaseType =="))
      .flatMap((c) => [...c.matchAll(/"([^"]+)"/g)].map((m) => m[1]));
    expect(parts.filter((p) => ![...allNames].some((n) => n.includes(p)))).toEqual([]);
  });

  it("hides more as strictness goes up, and never hides top currency or uniques", () => {
    const hidden = (s: number) => lootBlocks({ ...defaultLootOptions(), strictness: s }).filter((b) => b.startsWith("Hide")).length;
    expect(hidden(0)).toBe(0);
    for (let s = 1; s < 5; s++) expect(hidden(s)).toBeGreaterThanOrEqual(hidden(s - 1));
    const veryStrict = lootBlocks({ ...defaultLootOptions(), strictness: 4 });
    expect(veryStrict.find((b) => b.includes("Divine Orb"))?.startsWith("Show")).toBe(true);
    expect(veryStrict.find((b) => b.includes("Rarity Unique"))?.startsWith("Show")).toBe(true);
    expect(veryStrict.find((b) => b.includes("Rarity Normal"))?.startsWith("Hide")).toBe(true);
  });

  it("lets a category be forced to show or hide, and restyled", () => {
    const o = defaultLootOptions();
    o.strictness = 4;
    const normal = CATEGORIES.find((c) => c.id === "normal")!;
    expect(categoryState(normal, o)).toBe("hidden");
    o.settings.normal = { visibility: "show" };
    expect(categoryState(normal, o)).toBe("shown");
    const top = CATEGORIES.find((c) => c.id === "currency-top")!;
    o.settings["currency-top"] = { visibility: "auto", style: { ...top.style, size: 30, sound: 0, beam: "", icon: "" } };
    const block = lootBlocks(o).find((b) => b.includes("Divine Orb"))!;
    expect(block).toContain("SetFontSize 30");
    expect(block).not.toContain("PlayEffect");
    o.settings["currency-top"] = { visibility: "hide" };
    expect(lootBlocks(o).find((b) => b.includes("Divine Orb"))!.startsWith("Hide")).toBe(true);
  });

  it("writes a file the app knows as its own, build rules first", () => {
    const text = composeLootFilter(defaultLootOptions(), [
      { kind: "exact", comment: "Your gear's bases", conditions: ['BaseType == "Hunter Hood"'], style: CATEGORIES[0].style },
    ], "Monk", new Date("2026-12-17"));
    expect(text.startsWith(HEADER)).toBe(true);
    expect(text).toContain("Regular · build: Monk · made 2026-12-17");
    expect(text.indexOf("Hunter Hood")).toBeLessThan(text.indexOf("Divine Orb"));
    // Every block is Show or Hide followed by tab-indented lines.
    for (const block of text.split("\n\n").slice(1)) {
      const [first, ...rest] = block.trim().split("\n");
      expect(first).toMatch(/^(Show|Hide) # /);
      for (const l of rest) expect(l).toMatch(/^\t[A-Z]/);
    }
  });
});
