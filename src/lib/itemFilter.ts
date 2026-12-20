// Item filters made from a build: rules that show the build's own gear bases
// (and the other bases of the same kind) put on top of a filter the player
// already uses. The game uses the first rule an item matches, so the build's
// rules win; everything else falls through to the base filter untouched.
// Syntax: https://www.pathofexile.com/item-filter/about

/** One equipped item, as the engine's filter_info gives it. */
export interface FilterGear {
  slot: string;
  name: string;
  base: string;
  /** NORMAL, MAGIC, RARE or UNIQUE. */
  rarity?: string;
  /** How Path of Building groups bases: "Helmet: Evasion/Energy Shield". */
  kind?: string;
  /** Every base of the same kind, highest level first. */
  similar?: { name: string; level: number }[];
}

export type Rgb = [number, number, number];
export const BEAM_COLOURS = ["Red", "Green", "Blue", "Brown", "White", "Yellow", "Cyan", "Grey", "Orange", "Pink", "Purple"] as const;
export type BeamColour = (typeof BEAM_COLOURS)[number];
export const ICON_SHAPES = ["Circle", "Diamond", "Hexagon", "Square", "Star", "Triangle", "Cross", "Moon", "Raindrop", "Kite", "Pentagon", "UpsideDownHouse"] as const;
export type IconShape = (typeof ICON_SHAPES)[number];

export interface FilterStyle {
  text: Rgb;
  border: Rgb;
  background: Rgb;
  /** 1-45; the game's default label is 32. */
  size: number;
  /** Built-in alert sound 1-16, 0 for none. */
  sound: number;
  beam: BeamColour | "";
  /** Minimap icon colour, "" for none. */
  icon: BeamColour | "";
  shape: IconShape;
}

export type RuleKind = "unique" | "exact" | "similar";

export interface FilterOptions {
  /** Shown in the file's header. */
  buildName: string;
  /** Gear slots left out of the filter. */
  skipSlots: string[];
  uniques: boolean;
  exact: boolean;
  similar: boolean;
  /** Keep the highest-level N bases of each kind (0 = all of them). */
  similarTop: number;
  /** Only items at least this item level (0 = any) for the other bases. */
  minItemLevel: number;
  /** Rarities shown for the other bases of the same kind. */
  similarRarities: ("Normal" | "Magic" | "Rare")[];
  styles: Record<RuleKind, FilterStyle>;
}

export const DEFAULT_STYLES: Record<RuleKind, FilterStyle> = {
  unique: { text: [175, 96, 37], border: [175, 96, 37], background: [255, 255, 255], size: 45, sound: 6, beam: "Brown", icon: "Brown", shape: "Star" },
  exact: { text: [255, 255, 255], border: [0, 210, 255], background: [20, 60, 90], size: 42, sound: 2, beam: "Cyan", icon: "Cyan", shape: "Diamond" },
  similar: { text: [200, 230, 255], border: [0, 150, 200], background: [15, 35, 50], size: 36, sound: 0, beam: "", icon: "Cyan", shape: "Circle" },
};

export const defaultOptions = (buildName = ""): FilterOptions => ({
  buildName,
  skipSlots: [],
  uniques: true,
  exact: true,
  similar: true,
  similarTop: 4,
  minItemLevel: 0,
  similarRarities: ["Magic", "Rare"],
  styles: structuredClone(DEFAULT_STYLES),
});

export const HEADER = "# Made by Exile Atlas";
/** The header filters had before the app was renamed: still ours. */
const OLD_HEADERS = ["# Made by PoE2 Build Planner"];
/** True when the filter text was written by this app (any of its names). */
export const isOurs = (text: string) => [HEADER, ...OLD_HEADERS].some((h) => text.replace(/^\ufeff/, "").startsWith(h));
const BASE_MARK = "#==== Base filter:";

export interface FilterBlock {
  kind: RuleKind;
  comment: string;
  conditions: string[];
  style: FilterStyle;
  /** Minimap icon size, 0 (largest) to 2; by kind when left out. */
  iconSize?: number;
}

const quote = (s: string) => `"${s.replace(/"/g, "")}"`;
const rgb = (c: Rgb, alpha?: number) => [...c.map((v) => Math.max(0, Math.min(255, Math.round(v)))), ...(alpha === undefined ? [] : [alpha])].join(" ");
/** "Helmet: Evasion/Energy Shield" -> "Evasion/Energy Shield Helmets"-ish label for comments. */
export const kindLabel = (kind?: string) => {
  if (!kind) return "";
  const [type, sub] = kind.split(": ");
  if (type === "Staff" && sub === "Warstaff") return "Quarterstaves";
  return sub ? `${type} (${sub})` : type;
};

/** The rules the build adds, in the order they go into the file. */
export function buildBlocks(gear: FilterGear[], o: FilterOptions): FilterBlock[] {
  const used = gear.filter((g) => !o.skipSlots.includes(g.slot) && g.base);
  const blocks: FilterBlock[] = [];

  const uniques = used.filter((g) => g.rarity === "UNIQUE");
  if (o.uniques && uniques.length) {
    const bases = [...new Set(uniques.map((g) => g.base))];
    blocks.push({
      kind: "unique",
      comment: `Your uniques: ${[...new Set(uniques.map((g) => g.name))].join(", ")}`,
      conditions: ["Rarity Unique", `BaseType == ${bases.map(quote).join(" ")}`],
      style: o.styles.unique,
    });
  }

  const own = [...new Set(used.filter((g) => g.rarity !== "UNIQUE").map((g) => g.base))];
  if (o.exact && own.length) {
    blocks.push({
      kind: "exact",
      comment: "Your gear's bases",
      conditions: ["Rarity Normal Magic Rare", `BaseType == ${own.map(quote).join(" ")}`],
      style: o.styles.exact,
    });
  }

  if (o.similar && o.similarRarities.length) {
    const taken = new Set(o.exact ? own : []);
    const seenKinds = new Set<string>();
    for (const g of used) {
      // A unique is the item itself; other bases of its kind are no upgrade.
      if (g.rarity === "UNIQUE" || !g.kind || !g.similar?.length || seenKinds.has(g.kind)) continue;
      seenKinds.add(g.kind);
      const list = o.similarTop > 0 ? g.similar.slice(0, o.similarTop) : g.similar;
      const names = list.map((s) => s.name).filter((n) => !taken.has(n));
      if (!names.length) continue;
      names.forEach((n) => taken.add(n));
      const conditions = [`Rarity ${o.similarRarities.join(" ")}`];
      if (o.minItemLevel > 0) conditions.push(`ItemLevel >= ${Math.round(o.minItemLevel)}`);
      conditions.push(`BaseType == ${names.map(quote).join(" ")}`);
      blocks.push({ kind: "similar", comment: `Other ${kindLabel(g.kind)} bases`, conditions, style: o.styles.similar });
    }
  }
  return blocks;
}

export function blockText(b: FilterBlock): string {
  const s = b.style;
  const lines = [`Show # ${b.comment.replace(/[\r\n]+/g, " ")}`, ...b.conditions];
  lines.push(`SetFontSize ${Math.max(1, Math.min(45, Math.round(s.size)))}`);
  lines.push(`SetTextColor ${rgb(s.text)}`);
  lines.push(`SetBorderColor ${rgb(s.border)}`);
  lines.push(`SetBackgroundColor ${rgb(s.background, 240)}`);
  if (s.sound >= 1 && s.sound <= 16) lines.push(`PlayAlertSound ${Math.round(s.sound)} 300`);
  if (s.beam) lines.push(`PlayEffect ${s.beam}`);
  if (s.icon) lines.push(`MinimapIcon ${b.iconSize ?? (b.kind === "similar" ? 2 : b.kind === "exact" ? 1 : 0)} ${s.icon} ${s.shape}`);
  return lines.map((l, i) => (i === 0 ? l : `\t${l}`)).join("\n");
}

/** A filter this app made: the base filter it was put on, without our rules. */
export function stripOurs(text: string): string {
  const t = text.replace(/^\ufeff/, "");
  if (!isOurs(t)) return t;
  const at = t.indexOf(BASE_MARK);
  if (at < 0) return "";
  const nl = t.indexOf("\n", at);
  return nl < 0 ? "" : t.slice(nl + 1);
}

/** The whole file: header, the build's rules, then the base filter as it is. */
export function composeFilter(blocks: FilterBlock[], o: FilterOptions, base?: { label: string; text: string }, made = new Date()): string {
  const head = [
    HEADER,
    `# Build: ${o.buildName.replace(/[\r\n]+/g, " ") || "unnamed"} · made ${made.toISOString().slice(0, 10)}`,
    "# The game uses the first rule an item matches, so the build's rules below come",
    base ? `# first and the rest of the file is your filter "${base.label}" unchanged.` : "# first. No base filter was picked, so every other item shows as the game's default.",
    "# This product isn't affiliated with or endorsed by Grinding Gear Games in any way.",
  ];
  const parts = [head.join("\n"), ...blocks.map(blockText)];
  if (base) parts.push(`${BASE_MARK} ${base.label.replace(/[\r\n]+/g, " ")} ====\n${stripOurs(base.text)}`);
  return parts.join("\n\n") + "\n";
}

export const cssColour = (c: Rgb, a = 1) => `rgba(${c[0]}, ${c[1]}, ${c[2]}, ${a})`;
export const hexOf = (c: Rgb) => "#" + c.map((v) => Math.round(v).toString(16).padStart(2, "0")).join("");
export const rgbOf = (hex: string): Rgb => {
  const m = /^#?([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex.trim());
  return m ? [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)] : [255, 255, 255];
};
