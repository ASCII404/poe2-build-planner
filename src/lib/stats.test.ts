import { describe, expect, it } from "vitest";
import { describeBuild, keyStats, sidebarGroups, sidebarSections } from "./stats";

describe("keyStats", () => {
  it("prefers combined DPS and formats numbers", () => {
    const s = keyStats({ TotalDPS: 100, CombinedDPS: 12345.6, Life: 1234.4, FireResist: 75, ColdResist: -20 });
    expect(s[0]).toEqual({ key: "CombinedDPS", label: "DPS", value: "12.3k", tone: undefined });
    expect(s.find((x) => x.key === "Life")?.value).toBe("1,234");
    expect(s.find((x) => x.key === "FireResist")?.tone).toBe("good");
    expect(s.find((x) => x.key === "ColdResist")?.tone).toBe("bad");
  });

  it("falls back to hit DPS and hides zero energy shield", () => {
    const s = keyStats({ TotalDPS: 124.8, CombinedDPS: 0, EnergyShield: 0 });
    expect(s.map((x) => x.key)).toEqual(["TotalDPS"]);
  });
});

describe("describeBuild", () => {
  it("reads naturally", () => {
    expect(describeBuild({ level: 60, class: "Sorceress", main_skill: "Fireball" })).toBe("Level 60 Sorceress, Fireball");
    expect(describeBuild({ level: 90, class: "Ranger", ascendancy: "Deadeye" })).toBe("Level 90 Ranger (Deadeye)");
    expect(describeBuild({})).toBe("Unknown character");
  });
});

describe("sidebarGroups", () => {
  it("splits on separators", () => {
    const g = sidebarGroups([
      { label: "A", value: "1" },
      { separator: true },
      { separator: true },
      { label: "B", value: "2" },
      { label: "C", value: "3" },
    ]);
    expect(g.map((x) => x.map((l) => l.label))).toEqual([["A"], ["B", "C"]]);
  });
});

import { statDeltas } from "./stats";

describe("statDeltas", () => {
  it("reports signed changes and ignores noise", () => {
    const d = statDeltas({ Life: 100, FireResist: -20, TotalDPS: 5000 }, { Life: 112, FireResist: -30, TotalDPS: 5000.01, Mana: 40 });
    expect(d.Life).toEqual({ text: "+12", good: true });
    expect(d.FireResist).toEqual({ text: "−10", good: false });
    expect(d.TotalDPS).toBeUndefined();
    expect(d.Mana.text).toBe("+40");
  });
});

describe("sidebarSections", () => {
  it("puts PoB's blocks under headings", () => {
    const sep = { separator: true };
    const s = sidebarSections([
      { label: "Average Damage", value: "5" }, { label: "Attack Rate", value: "1.5" }, sep,
      { label: "Strength", value: "9" }, { label: "Dexterity", value: "15" }, sep,
      { label: "Effective Hit Pool", value: "48" }, sep,
      { label: "Total Life", value: "65" }, sep,
      { label: "Mana Cost", value: "6" }, sep,
      { label: "Fire Resistance", value: "-50%" }, sep,
      { label: "Movement Speed Modifier", value: "+0%" }, sep,
      { label: "Presence Radius", value: "40" },
    ]);
    expect(s.map((x) => [x.title, x.lines.length])).toEqual([
      ["Offence", 3], ["Attributes", 2], ["Defence", 2], ["Resistances", 1], ["Other", 2],
    ]);
  });

  it("shows each heading once and joins a stat PoB lists twice", () => {
    const sep = { separator: true };
    const s = sidebarSections([
      { label: "Effective Hit Pool", value: "48" }, sep,
      { label: "Total Darkness", value: "100" }, sep,
      { label: "Movement Speed Modifier", value: "+0%" }, sep,
      { label: "Total Spirit", value: "100" },
      { label: "Unreserved Spirit", value: "-20" },
      { label: "Unreserved Spirit", value: "-20%" },
    ]);
    expect(s.map((x) => x.title)).toEqual(["Defence", "Other"]);
    expect(s[0].lines.map((l) => [l.label, l.value])).toEqual([
      ["Effective Hit Pool", "48"], ["Total Darkness", "100"], ["Total Spirit", "100"], ["Unreserved Spirit", "-20 · -20%"],
    ]);
  });
});
