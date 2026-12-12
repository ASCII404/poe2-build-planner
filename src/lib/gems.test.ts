import { describe, expect, it } from "vitest";
import type { GemInfo } from "./engine";
import { gemColor, searchGems } from "./gems";

const gem = (name: string, tags: string, support = false): GemInfo => ({ id: name, name, tags, support });
const gems = [
  gem("Fireball", "Spell, Projectile, Fire, AoE"),
  gem("Flame Wall", "Spell, Fire, AoE"),
  gem("Frost Bomb", "Spell, Cold, AoE"),
  gem("Cold to Fire", "Support, Fire, Cold", true),
  gem("Raise Zombie", "Spell, Minion"),
  gem("Fireball", "Spell, Projectile, Fire, AoE"),
];
const names = (q: string) => searchGems(gems, q).map((g) => g.name);

describe("searchGems", () => {
  it("puts exact, then initials, then prefix, then word matches first", () => {
    expect(names("fireball")[0]).toBe("Fireball");
    expect(names("ctf")).toEqual(["Cold to Fire"]);
    expect(names("f")).toEqual(["Fireball", "Flame Wall", "Frost Bomb", "Cold to Fire"]);
  });
  it("lists each name once", () => {
    expect(names("").filter((n) => n === "Fireball")).toHaveLength(1);
  });
  it("filters by tag, including negated tags and aliases", () => {
    expect(names(":cold")).toEqual(["Cold to Fire", "Frost Bomb"]);
    expect(names(":spell:-fire")).toEqual(["Frost Bomb", "Raise Zombie"]);
    expect(names("f:aoe")).toEqual(["Fireball", "Flame Wall", "Frost Bomb"]);
  });
  it("falls back to tags when no name matches", () => {
    expect(names("minion")).toEqual(["Raise Zombie"]);
  });
});

describe("gemColor", () => {
  it("colours gems by attribute", () => {
    expect(gemColor(1)).not.toBe(gemColor(3));
    expect(gemColor(undefined)).toBe(gemColor(0));
  });
});
