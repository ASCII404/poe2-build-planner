// Gem search for the skills picker, modelled on Path of Building's gem
// selector: exact name first, then initials ("CtF" -> "Cold to Fire"),
// then names that start with the text, then names that contain it.
// ":tag" filters by gem tag (":fire", ":-minion"), like PoB.
import type { GemInfo } from "./engine";

const TAG_ALIASES: Record<string, string> = {
  int: "intelligence",
  str: "strength",
  dex: "dexterity",
  aoe: "area",
};

/** CSS colour for a gem's attribute: strength red, dexterity green, intelligence blue. */
export function gemColor(color?: number): string {
  return color === 1 ? "#d95c4c" : color === 2 ? "#7fc95a" : color === 3 ? "#6c9cf0" : "#a7a4ad";
}

/** Gem tags as a lower-case list, from PoB's "Fire, Spell, AoE" string. */
export function gemTags(g: Pick<GemInfo, "tags">): string[] {
  return (g.tags ?? "")
    .split(",")
    .map((t) => t.trim().toLowerCase())
    .filter(Boolean);
}

function hasTag(g: GemInfo, tag: string): boolean {
  const wants = [tag, TAG_ALIASES[tag]].filter(Boolean);
  return gemTags(g).some((t) => wants.includes(t) || wants.includes(t.replace(/\s+/g, "")));
}

function initialsPattern(text: string): RegExp | null {
  if (!/^[a-z]+$/i.test(text) || text.length < 2) return null;
  return new RegExp("^" + [...text.toLowerCase()].map((c) => `${c}[a-z]*`).join(" ") + "$");
}

/** Gems matching the search text, best matches first, one entry per name. */
export function searchGems(gems: GemInfo[], query: string): GemInfo[] {
  const [rawName, ...rawTags] = query.split(":");
  const name = rawName.trim().toLowerCase();
  const tags = rawTags.map((t) => t.replace(/\s+/g, "").toLowerCase()).filter(Boolean);
  const seen = new Set<string>();
  const unique = gems.filter((g) => (seen.has(g.name) ? false : (seen.add(g.name), true)));
  const tagged = unique.filter((g) =>
    tags.every((t) => (t.startsWith("-") ? !hasTag(g, t.slice(1)) : hasTag(g, t))),
  );
  if (!name) return [...tagged].sort((a, b) => a.name.localeCompare(b.name));
  const initials = initialsPattern(name);
  const rank = (g: GemInfo): number => {
    const n = g.name.toLowerCase();
    if (n === name) return 0;
    if (initials?.test(n)) return 1;
    if (n.startsWith(name)) return 2;
    if (n.split(" ").some((w) => w.startsWith(name))) return 3;
    if (n.includes(name)) return 4;
    // No name match: PoB also treats the text as a tag ("fire" finds fire gems).
    if (hasTag(g, name)) return 5;
    return -1;
  };
  return tagged
    .map((g) => ({ g, r: rank(g) }))
    .filter((x) => x.r >= 0)
    .sort((a, b) => a.r - b.r || a.g.name.localeCompare(b.g.name))
    .map((x) => x.g);
}
