// A whole loot filter, like the ones followed on the game's website: item
// categories in order (currency tiers, uniques, waystones, gems, gear...),
// each shown with its own look or hidden depending on the strictness, and
// each one can be forced to show or hide and restyled. The game uses the
// first rule an item matches; anything no rule matches shows as normal.
// Item class and base names come from the game's own tables
// (src/lib/filterData.json, checked in the tests).
import { HEADER, blockText, type FilterBlock, type FilterStyle, type Rgb } from "./itemFilter";

export const STRICTNESS = ["Soft", "Regular", "Semi-strict", "Strict", "Very strict"] as const;
export const STRICTNESS_HINT = [
  "Shows everything, with the good items highlighted. For the campaign.",
  "Hides normal gear in maps and the smallest currency late on.",
  "Also hides magic gear and low flasks once you're in maps.",
  "Also hides low rares, scrolls and small gold in maps.",
  "Only valuable items, high rares and your build's gear.",
];

/** One block of a category: its conditions, and the strictness that hides it (none = never). */
export interface CategoryRule {
  conditions: string[];
  hideAt?: number;
  /** Shown next to the rule in the editor. */
  note?: string;
}

export interface Category {
  id: string;
  group: string;
  title: string;
  /** Shown on the label preview. */
  example: string;
  rules: CategoryRule[];
  style: FilterStyle;
}

export type Visibility = "auto" | "show" | "hide";

export interface CategorySetting {
  visibility: Visibility;
  style?: FilterStyle;
}

export interface LootFilterOptions {
  strictness: number;
  settings: Record<string, CategorySetting>;
}

const q = (names: string[]) => names.map((n) => `"${n.replace(/"/g, "")}"`).join(" ");
const baseIs = (...names: string[]) => `BaseType == ${q(names)}`;
const classIs = (...names: string[]) => `Class == ${q(names)}`;

const style = (text: Rgb, border: Rgb, background: Rgb, size: number, extra: Partial<FilterStyle> = {}): FilterStyle => ({
  text,
  border,
  background,
  size,
  sound: 0,
  beam: "",
  icon: "",
  shape: "Circle",
  ...extra,
});

export const GEAR_CLASSES = [
  "Amulets", "Rings", "Belts", "Claws", "Daggers", "Wands", "One Hand Swords", "One Hand Axes", "One Hand Maces",
  "Sceptres", "Spears", "Flails", "Bows", "Crossbows", "Staves", "Quarterstaves", "Two Hand Swords", "Two Hand Axes",
  "Two Hand Maces", "Talismans", "Traps", "Quivers", "Foci", "Bucklers", "Targes", "Crest Shields", "Tower Shields",
  "Gloves", "Boots", "Body Armours", "Helmets",
];
export const JEWELLERY = ["Amulets", "Rings", "Belts"];

// Currency tiers, by how much players value them.
export const TOP_CURRENCY = [
  "Mirror of Kalandra", "Divine Orb", "Perfect Jeweller's Orb", "Hinekora's Lock", "Fracturing Orb",
  "Perfect Exalted Orb", "Perfect Chaos Orb", "Perfect Regal Orb", "Mirror Shard",
];
export const GOOD_CURRENCY = [
  "Exalted Orb", "Greater Exalted Orb", "Greater Chaos Orb", "Greater Regal Orb", "Orb of Annulment",
  "Greater Jeweller's Orb", "Perfect Orb of Augmentation", "Perfect Orb of Transmutation", "Orb of Chance",
];
export const COMMON_CURRENCY = [
  "Chaos Orb", "Regal Orb", "Orb of Alchemy", "Vaal Orb", "Gemcutter's Prism", "Glassblower's Bauble",
  "Lesser Jeweller's Orb", "Artificer's Orb", "Greater Orb of Augmentation", "Greater Orb of Transmutation",
];
export const BASIC_CURRENCY = ["Orb of Transmutation", "Orb of Augmentation", "Arcanist's Etcher"];
export const SMALL_CURRENCY = [
  "Scroll of Wisdom", "Blacksmith's Whetstone", "Armourer's Scrap", "Transmutation Shard", "Regal Shard",
  "Artificer's Shard", "Chance Shard",
];
export const SPLINTERS = ["Breach Splinter", "Simulacrum Splinter"];
const uncut = (kind: string, from: number, to: number) =>
  Array.from({ length: to - from + 1 }, (_, i) => `Uncut ${kind} Gem (Level ${from + i})`);
export const TOP_UNCUT = [...uncut("Skill", 19, 20), ...uncut("Spirit", 19, 20), "Uncut Support Gem (Level 5)"];
export const GOOD_UNCUT = [...uncut("Skill", 14, 18), ...uncut("Spirit", 14, 18), "Uncut Support Gem (Level 4)"];
export const LOW_UNCUT = [...uncut("Skill", 1, 7)];
export const TOP_FLASKS = ["Ultimate Life Flask", "Ultimate Mana Flask", "Transcendent Life Flask", "Transcendent Mana Flask"];

const WHITE: Rgb = [255, 255, 255];
const BLACK: Rgb = [0, 0, 0];
const DARK: Rgb = [20, 20, 20];

/** Every category, in the order its rules go into the file. */
export const CATEGORIES: Category[] = [
  {
    id: "currency-top", group: "Currency", title: "Top currency", example: "Divine Orb",
    rules: [{ conditions: [baseIs(...TOP_CURRENCY)] }],
    style: style([255, 0, 0], [255, 0, 0], WHITE, 45, { sound: 6, beam: "Red", icon: "Red", shape: "Star" }),
  },
  {
    id: "currency-good", group: "Currency", title: "Valuable currency", example: "Exalted Orb",
    rules: [{ conditions: [baseIs(...GOOD_CURRENCY)] }],
    style: style(BLACK, BLACK, [240, 200, 80], 44, { sound: 1, beam: "Yellow", icon: "Yellow", shape: "Circle" }),
  },
  {
    id: "currency-common", group: "Currency", title: "Common currency", example: "Chaos Orb",
    rules: [{ conditions: [baseIs(...COMMON_CURRENCY)] }],
    style: style([255, 210, 120], [255, 210, 120], [60, 40, 10], 40, { sound: 2, icon: "White", shape: "Circle" }),
  },
  {
    id: "currency-basic", group: "Currency", title: "Basic currency", example: "Orb of Augmentation",
    rules: [{ conditions: [baseIs(...BASIC_CURRENCY)], hideAt: 4 }],
    style: style([220, 190, 140], [120, 100, 70], DARK, 36),
  },
  {
    id: "currency-small", group: "Currency", title: "Scrolls, quality currency and shards", example: "Scroll of Wisdom",
    rules: [{ conditions: [baseIs(...SMALL_CURRENCY)], hideAt: 3 }],
    style: style([200, 180, 150], [0, 0, 0], DARK, 32),
  },
  {
    id: "gold", group: "Currency", title: "Gold", example: "Gold",
    rules: [
      { conditions: ['BaseType == "Gold"', "StackSize >= 1000"], note: "1000 or more" },
      { conditions: ['BaseType == "Gold"'], hideAt: 3, note: "smaller piles" },
    ],
    style: style([230, 190, 80], [0, 0, 0], DARK, 34),
  },
  {
    id: "essences", group: "Crafting", title: "Essences", example: "Greater Essence of Flames",
    rules: [
      { conditions: ['Class == "Stackable Currency"', 'BaseType "Perfect Essence" "Essence of the Abyss" "Essence of Hysteria" "Essence of Delirium" "Essence of Horror" "Essence of Insanity"'], note: "perfect and corrupted" },
      { conditions: ['Class == "Stackable Currency"', 'BaseType "Lesser Essence"'], hideAt: 3, note: "lesser" },
      { conditions: ['Class == "Stackable Currency"', 'BaseType "Essence"'] },
    ],
    style: style([20, 220, 200], [20, 220, 200], [10, 40, 40], 40, { sound: 3, icon: "Cyan", shape: "Triangle" }),
  },
  {
    id: "omens", group: "Crafting", title: "Omens", example: "Omen of Whittling",
    rules: [{ conditions: [classIs("Omen")] }],
    style: style([255, 140, 255], [255, 140, 255], [50, 10, 50], 42, { sound: 4, beam: "Pink", icon: "Pink", shape: "Moon" }),
  },
  {
    id: "runes", group: "Crafting", title: "Runes, soul cores and idols", example: "Greater Iron Rune",
    rules: [
      { conditions: [classIs("Augment"), 'BaseType "Lesser"'], hideAt: 3, note: "lesser runes" },
      { conditions: [classIs("Augment")] },
    ],
    style: style([255, 170, 90], [255, 170, 90], [40, 25, 10], 38, { icon: "Orange", shape: "Hexagon" }),
  },
  {
    id: "catalysts", group: "Crafting", title: "Catalysts and liquid emotions", example: "Flesh Catalyst",
    rules: [
      { conditions: ['Class == "Stackable Currency"', 'BaseType "Catalyst" "Concentrated Liquid" "Potent Liquid"'] },
      { conditions: ['Class == "Stackable Currency"', 'BaseType "Diluted Liquid" "Liquid"'], hideAt: 4 },
    ],
    style: style([160, 220, 255], [160, 220, 255], [10, 30, 50], 38, { icon: "Blue", shape: "Kite" }),
  },
  {
    id: "splinters", group: "Endgame", title: "Splinters, fragments and keys", example: "Breach Splinter",
    rules: [
      { conditions: [classIs("Pinnacle Keys", "Breachstones", "Map Fragments", "Wombgifts", "Vault Keys", "Trial Coins")] },
      { conditions: [baseIs(...SPLINTERS)] },
    ],
    style: style([220, 120, 255], [220, 120, 255], [30, 10, 40], 38, { sound: 2, icon: "Purple", shape: "Raindrop" }),
  },
  {
    id: "tablets", group: "Endgame", title: "Tablets and relics", example: "Breach Tablet",
    rules: [{ conditions: [classIs("Tablet", "Relics")] }],
    style: style([255, 230, 160], [255, 230, 160], [40, 35, 15], 40, { sound: 2, icon: "Yellow", shape: "Square" }),
  },
  {
    id: "waystones-high", group: "Endgame", title: "Waystones, tier 11 to 16", example: "Waystone (Tier 15)",
    rules: [{ conditions: [classIs("Waystones"), "WaystoneTier >= 11"] }],
    style: style(BLACK, BLACK, [230, 230, 230], 44, { sound: 5, beam: "White", icon: "White", shape: "Square" }),
  },
  {
    id: "waystones-low", group: "Endgame", title: "Waystones, tier 1 to 10", example: "Waystone (Tier 6)",
    rules: [
      { conditions: [classIs("Waystones"), "WaystoneTier >= 6"], hideAt: 4 },
      { conditions: [classIs("Waystones")], hideAt: 3 },
    ],
    style: style(WHITE, [200, 200, 200], [40, 40, 40], 38, { icon: "White", shape: "Square" }),
  },
  {
    id: "uniques", group: "Items", title: "Uniques", example: "Andvarius",
    rules: [{ conditions: ["Rarity Unique"] }],
    style: style([175, 96, 37], [175, 96, 37], [30, 20, 10], 42, { sound: 6, beam: "Brown", icon: "Brown", shape: "Star" }),
  },
  {
    id: "uncut-top", group: "Gems", title: "Uncut gems, highest levels", example: "Uncut Skill Gem (Level 20)",
    rules: [{ conditions: [baseIs(...TOP_UNCUT)] }],
    style: style([20, 240, 240], [20, 240, 240], [10, 50, 50], 44, { sound: 3, beam: "Cyan", icon: "Cyan", shape: "Triangle" }),
  },
  {
    id: "uncut", group: "Gems", title: "Uncut gems", example: "Uncut Skill Gem (Level 10)",
    rules: [
      { conditions: [baseIs(...GOOD_UNCUT)] },
      { conditions: [baseIs(...LOW_UNCUT)], hideAt: 4, note: "levels 1 to 7" },
      { conditions: [classIs("Uncut Skill Gems", "Uncut Support Gems", "Uncut Spirit Gems")] },
    ],
    style: style([20, 200, 200], [20, 160, 160], DARK, 38, { icon: "Cyan", shape: "Triangle" }),
  },
  {
    id: "jewels", group: "Items", title: "Jewels", example: "Sapphire",
    rules: [{ conditions: [classIs("Jewels")] }],
    style: style([120, 220, 120], [120, 220, 120], [10, 30, 10], 40, { sound: 2, icon: "Green", shape: "Diamond" }),
  },
  {
    id: "rare-jewellery", group: "Gear", title: "Rare amulets, rings and belts", example: "Gale Loop",
    rules: [{ conditions: ["Rarity Rare", classIs(...JEWELLERY)] }],
    style: style([255, 255, 119], [255, 255, 119], [30, 30, 10], 40, { icon: "Yellow", shape: "Circle" }),
  },
  {
    id: "rare-high", group: "Gear", title: "Rare gear, item level 80 and up", example: "Storm Pole",
    rules: [{ conditions: ["Rarity Rare", classIs(...GEAR_CLASSES), "ItemLevel >= 80"] }],
    style: style([255, 255, 119], [255, 255, 119], DARK, 38, { icon: "Yellow", shape: "Pentagon" }),
  },
  {
    id: "rare", group: "Gear", title: "Other rare gear", example: "Grim Wrap",
    rules: [
      { conditions: ["Rarity Rare", classIs(...GEAR_CLASSES), "AreaLevel < 65"], hideAt: 4, note: "in the campaign" },
      { conditions: ["Rarity Rare", classIs(...GEAR_CLASSES)], hideAt: 3, note: "in maps" },
    ],
    style: style([255, 255, 119], [80, 80, 40], DARK, 34),
  },
  {
    id: "flasks", group: "Gear", title: "Flasks and charms", example: "Ultimate Life Flask",
    rules: [
      { conditions: [baseIs(...TOP_FLASKS), "Rarity Normal Magic"], hideAt: 4 },
      { conditions: [classIs("Life Flasks", "Mana Flasks"), "AreaLevel < 65"], hideAt: 3, note: "in the campaign" },
      { conditions: [classIs("Life Flasks", "Mana Flasks")], hideAt: 2, note: "low flasks in maps" },
      { conditions: [classIs("Charms")], hideAt: 3 },
    ],
    style: style([200, 200, 255], [100, 100, 160], DARK, 34),
  },
  {
    id: "magic", group: "Gear", title: "Magic gear", example: "Hunter Hood of the Fox",
    rules: [
      { conditions: ["Rarity Magic", classIs(...GEAR_CLASSES), "AreaLevel < 65"], hideAt: 3, note: "in the campaign" },
      { conditions: ["Rarity Magic", classIs(...GEAR_CLASSES)], hideAt: 2, note: "in maps" },
    ],
    style: style([136, 136, 255], [0, 0, 0], DARK, 32),
  },
  {
    id: "normal", group: "Gear", title: "Normal gear", example: "Hunter Hood",
    rules: [
      { conditions: ["Rarity Normal", classIs(...GEAR_CLASSES), "AreaLevel < 65"], hideAt: 2, note: "in the campaign" },
      { conditions: ["Rarity Normal", classIs(...GEAR_CLASSES)], hideAt: 1, note: "in maps" },
    ],
    style: style([200, 200, 200], [0, 0, 0], DARK, 30),
  },
];

export const defaultLootOptions = (): LootFilterOptions => ({ strictness: 1, settings: {} });

export const styleOf = (c: Category, o: LootFilterOptions): FilterStyle => o.settings[c.id]?.style ?? c.style;

/** Whether a rule shows at this strictness with this category's setting. */
export function ruleShown(rule: CategoryRule, setting: CategorySetting | undefined, strictness: number): boolean {
  const v = setting?.visibility ?? "auto";
  if (v !== "auto") return v === "show";
  return rule.hideAt === undefined || strictness < rule.hideAt;
}

/** What the category does at this strictness: "shown", "hidden" or "partly hidden". */
export function categoryState(c: Category, o: LootFilterOptions): "shown" | "hidden" | "partly" {
  const shown = c.rules.map((r) => ruleShown(r, o.settings[c.id], o.strictness));
  return shown.every(Boolean) ? "shown" : shown.some(Boolean) ? "partly" : "hidden";
}

/** The file's rules: one Show or Hide block per category rule. */
export function lootBlocks(o: LootFilterOptions): string[] {
  const out: string[] = [];
  for (const c of CATEGORIES) {
    const st = styleOf(c, o);
    for (const r of c.rules) {
      const label = `${c.title}${r.note ? ` (${r.note})` : ""}`;
      if (ruleShown(r, o.settings[c.id], o.strictness)) {
        const iconSize = st.size >= 44 ? 0 : st.size >= 40 ? 1 : 2;
        const block: FilterBlock = { kind: "similar", comment: label, conditions: r.conditions, style: st, iconSize };
        out.push(blockText(block));
      } else {
        out.push([`Hide # ${label}`, ...r.conditions, "SetFontSize 18"].map((l, j) => (j ? `\t${l}` : l)).join("\n"));
      }
    }
  }
  return out;
}

/** Names the filter lists by BaseType ==, to check against the game's data. */
export function namedBases(): string[] {
  const names = new Set<string>();
  for (const c of CATEGORIES)
    for (const r of c.rules)
      for (const cond of r.conditions) {
        const m = /^BaseType == (.*)$/.exec(cond);
        if (m) for (const n of m[1].matchAll(/"([^"]+)"/g)) names.add(n[1]);
      }
  return [...names];
}

/** Class names the filter uses, to check against the game's data. */
export function namedClasses(): string[] {
  const names = new Set<string>();
  for (const c of CATEGORIES)
    for (const r of c.rules)
      for (const cond of r.conditions) {
        const m = /^Class == (.*)$/.exec(cond);
        if (m) for (const n of m[1].matchAll(/"([^"]+)"/g)) names.add(n[1]);
      }
  return [...names];
}

/**
 * The whole file: header, the build's rules (if any) first so they win, then
 * every category. Items no rule matches show as the game shows them.
 */
export function composeLootFilter(o: LootFilterOptions, buildRules: FilterBlock[], buildName: string, made = new Date()): string {
  const head = [
    HEADER,
    `# Loot filter, ${STRICTNESS[o.strictness] ?? "Regular"} · ${buildName.replace(/[\r\n]+/g, " ") ? `build: ${buildName.replace(/[\r\n]+/g, " ")} · ` : ""}made ${made.toISOString().slice(0, 10)}`,
    "# The game uses the first rule an item matches. Items no rule matches look as the game shows them.",
    "# This product isn't affiliated with or endorsed by Grinding Gear Games in any way.",
  ];
  return [head.join("\n"), ...buildRules.map(blockText), ...lootBlocks(o)].join("\n\n") + "\n";
}
