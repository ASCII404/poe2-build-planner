// Helpers for the Build overview's inventory view.

// The inventory is drawn on the game's own inventory panel art (imported
// from the player's install into inventory-art/). Every position here is in
// px of the 4K panel picture (1310 × 1018), measured from the painted slots,
// and scaled to the size the panel gets on screen.
export const PANEL_W = 1310;
export const PANEL_H = 1018;
const S = PANEL_W / 970; // the measurements were taken on the standard-size panel

export interface Box { x: number; y: number; w: number; h: number }
const box = (x: number, y: number, w: number, h: number): Box => ({ x: x * S, y: y * S, w: w * S, h: h * S });

export interface PanelSlot extends Box {
  /** PoB's slot name (weapons: the first set's; see weaponSlot). */
  slot: string;
  label: string;
  /** Not painted on the panel: drawn with this frame when the build has the slot. */
  frame?: "ring-slot";
}

/** The painted slots of the panel, and Ritualist's third ring where the game leaves room for it. */
export const PANEL_SLOTS: PanelSlot[] = [
  { slot: "Weapon 1", label: "Weapon", ...box(100, 79, 156, 312) },
  { slot: "Weapon 2", label: "Off hand", ...box(712, 79, 156, 312) },
  { slot: "Helmet", label: "Helmet", ...box(408, 60, 155, 155) },
  { slot: "Amulet", label: "Amulet", ...box(600, 216, 76, 77) },
  { slot: "Ring 3", label: "Ring", frame: "ring-slot", ...box(292, 216, 78, 77) },
  { slot: "Ring 1", label: "Ring", ...box(292, 313, 78, 78) },
  { slot: "Ring 2", label: "Ring", ...box(600, 313, 76, 76) },
  { slot: "Body Armour", label: "Body armour", ...box(407, 235, 155, 233) },
  { slot: "Gloves", label: "Gloves", ...box(215, 410, 155, 155) },
  { slot: "Boots", label: "Boots", ...box(599, 410, 155, 155) },
  { slot: "Belt", label: "Belt", ...box(407, 488, 155, 77) },
];

/** The weapon set tabs (I, II, III) sit above the main hand weapon, like in the game. */
export const SET_TAB = { x: 100 * S, y: 79 * S - 58, w: 63, h: 54 };

/** A weapon slot of a weapon set: "Weapon 1" in set 2 is "Weapon 1 Swap", in set 3 "Weapon 1 Set 3". */
export const weaponSlot = (slot: string, set: number) =>
  slot.startsWith("Weapon ") ? slot + (set === 2 ? " Swap" : set === 3 ? " Set 3" : "") : slot;

/** The weapon set (1-3) a slot belongs to, or 0 for other slots. */
export const slotWeaponSet = (slot: string) =>
  !slot.startsWith("Weapon ") ? 0 : slot.endsWith(" Swap") ? 2 : slot.endsWith(" Set 3") ? 3 : 1;

// Under the panel: life flask, three charms, mana flask (each picture's own
// size, and where its slots are in it), with the extra slots either side.
export const FLASK = { w: 162, h: 224 };
export const CHARMS = { w: 332, h: 119 };
export const SQUARE = 105;
const BELT_GAP = 14;
export const BELT_H = FLASK.h;
export const BELT_TOP = PANEL_H + BELT_GAP;

export interface BeltSlot extends Box { slot: string; label: string; charm?: number }
/** Flasks and charms, centred under the panel. */
export const BELT_SLOTS: BeltSlot[] = (() => {
  const x0 = (PANEL_W - (FLASK.w * 2 + CHARMS.w + 2 * BELT_GAP)) / 2;
  const cx = x0 + FLASK.w + BELT_GAP;
  const cy = BELT_TOP + (FLASK.h - CHARMS.h) / 2;
  const cell = 322 / 3;
  return [
    { slot: "Flask 1", label: "Life Flask", x: x0 + 10, y: BELT_TOP + 9, w: 128, h: 213 },
    ...[0, 1, 2].map((i) => ({ slot: `Charm ${i + 1}`, label: "Charm", charm: i, x: cx + 5 + i * cell + 2, y: cy + 9, w: cell - 4, h: 104 })),
    { slot: "Flask 2", label: "Mana Flask", x: cx + CHARMS.w + BELT_GAP + 25, y: BELT_TOP + 9, w: 127, h: 213 },
  ];
})();
/** Where the flask and charm pictures go. */
export const BELT_ART = (() => {
  const x0 = (PANEL_W - (FLASK.w * 2 + CHARMS.w + 2 * BELT_GAP)) / 2;
  return {
    life: { x: x0, y: BELT_TOP, ...FLASK },
    charms: { x: x0 + FLASK.w + BELT_GAP, y: BELT_TOP + (FLASK.h - CHARMS.h) / 2, ...CHARMS },
    mana: { x: x0 + FLASK.w + CHARMS.w + 2 * BELT_GAP, y: BELT_TOP, ...FLASK },
  };
})();

/**
 * Slots only some builds have, in squares beside the flasks: Prospero's
 * Coins (Assassin) on the left, Transcendent Limbs on the right.
 */
export const SIDE_SLOTS: BeltSlot[] = (() => {
  const left = BELT_ART.life.x - BELT_GAP * 2;
  const right = BELT_ART.mana.x + FLASK.w + BELT_GAP * 2;
  const top = BELT_TOP + (FLASK.h - 2 * SQUARE - 6) / 2;
  const sq = (slot: string, label: string, x: number, y: number) => ({ slot, label, x, y, w: SQUARE, h: SQUARE });
  return [
    sq("Prospero's Coin 1", "Coin", left - 2 * SQUARE - 6, top + SQUARE / 2),
    sq("Prospero's Coin 2", "Coin", left - SQUARE, top + SQUARE / 2),
    sq("Arm 1", "Arm", right, top),
    sq("Arm 2", "Arm", right + SQUARE + 6, top),
    sq("Leg 1", "Leg", right, top + SQUARE + 6),
    sq("Leg 2", "Leg", right + SQUARE + 6, top + SQUARE + 6),
  ];
})();

/** The whole inventory (panel and the flask row) in panel px. */
export const INVENTORY_H = BELT_TOP + BELT_H;

/**
 * On-screen px per panel px, so the inventory fills the space it has
 * (width × height) and keeps the game's proportions; clamped so it stays
 * usable in small windows and isn't blown up past the 4K art.
 */
export function inventoryScale(width: number, height: number, min = 0.3, max = 1): number {
  if (!(width > 0)) return min;
  const byW = width / PANEL_W;
  const byH = height > 0 ? height / INVENTORY_H : Infinity;
  return Math.max(min, Math.min(max, byW, byH));
}

/**
 * Whether to show a slot: the usual ones always; a slot only some builds get
 * when the build has it or something is in it (Transcendent Limbs only when
 * equipped, as every build "has" them).
 */
export function slotShown(entry: { slot: string; item?: unknown; locked?: boolean } | undefined, always: boolean): boolean {
  if (!entry) return false;
  if (always || entry.item) return true;
  if (/^(Arm|Leg) /.test(entry.slot)) return false;
  return !entry.locked;
}

/** The weapon sets the build has: I and II always, III with Master at Arms (or when something is in it). */
export function weaponSets(entry: (slot: string) => { slot: string; item?: unknown; locked?: boolean } | undefined): number[] {
  return [1, 2, 3].filter((n) => n < 3 || slotShown(entry("Weapon 1 Set 3"), false) || slotShown(entry("Weapon 2 Set 3"), false));
}

const LABELS: Record<string, string> = {
  CombinedDPS: "DPS", TotalDPS: "DPS", Life: "Life", EnergyShield: "Energy Shield", Mana: "Mana",
  Spirit: "Spirit", Armour: "Armour", Evasion: "Evasion", TotalEHP: "Effective HP",
  FireResist: "Fire Res", ColdResist: "Cold Res", LightningResist: "Lightning Res", ChaosResist: "Chaos Res",
  Str: "Strength", Dex: "Dexterity", Int: "Intelligence", MovementSpeedMod: "Move speed",
  BlockChance: "Block", Ward: "Ward",
};

// Shown on the slot, most telling first.
const HEADLINE_ORDER = [
  "CombinedDPS", "TotalDPS", "Life", "EnergyShield", "Spirit", "TotalEHP", "Armour", "Evasion",
  "FireResist", "ColdResist", "LightningResist", "ChaosResist", "Mana", "Str", "Dex", "Int",
];

export interface Impact {
  key: string;
  label: string;
  text: string;
  good: boolean;
}

const fmt = (n: number) => {
  const a = Math.abs(n);
  return a >= 1e6 ? `${(a / 1e6).toFixed(2)}M` : a >= 1e4 ? `${(a / 1e3).toFixed(1)}k` : a >= 10 ? Math.round(a).toLocaleString("en-US") : a.toFixed(1).replace(/\.0$/, "");
};

/**
 * Readable stat changes an item makes, in display order. DPS is shown as a
 * percentage of the build's DPS without the item, which reads better than raw
 * numbers; resistances get a % sign.
 */
export function impactList(deltas: Record<string, number>, stats: Record<string, number>): Impact[] {
  const out: Impact[] = [];
  const dpsKey = deltas.CombinedDPS !== undefined && (stats.CombinedDPS ?? 0) > 0 ? "CombinedDPS" : "TotalDPS";
  for (const key of Object.keys(LABELS)) {
    if ((key === "CombinedDPS" || key === "TotalDPS") && key !== dpsKey) continue;
    const d = deltas[key];
    if (d === undefined || !Number.isFinite(d) || Math.abs(d) < 0.05) continue;
    const sign = d > 0 ? "+" : "−";
    let text: string;
    if (key === dpsKey) {
      const without = (stats[key] ?? 0) - d;
      text = without > 0 ? `${sign}${fmt((d / without) * 100)}%` : `${sign}${fmt(d)}`;
    } else if (key.endsWith("Resist") || key === "BlockChance" || key === "MovementSpeedMod") {
      text = `${sign}${fmt(d)}%`;
    } else {
      text = `${sign}${fmt(d)}`;
    }
    out.push({ key, label: LABELS[key], text, good: d > 0 });
  }
  out.sort((a, b) => rank(a.key) - rank(b.key));
  return out;
}

const rank = (k: string) => {
  const i = HEADLINE_ORDER.indexOf(k);
  return i < 0 ? HEADLINE_ORDER.length : i;
};

/**
 * A slot's name as the player knows it: PoB's "Flask 1" is the Life Flask,
 * "Weapon 1 Swap" the main hand of weapon set II, and so on.
 */
export function slotLabel(slot: string): string {
  const named: Record<string, string> = {
    "Flask 1": "Life Flask", "Flask 2": "Mana Flask", "Weapon 1": "Main hand", "Weapon 2": "Off hand",
  };
  const set = slotWeaponSet(slot);
  const base = slot.replace(/ (Swap|Set 3)$/, "");
  const name = named[base] ?? base;
  return set > 1 ? `${name} (weapon set ${"I".repeat(set)})` : name;
}

/**
 * A plain base type drawn faded in an empty slot, so every slot shows what
 * goes there (like the game's empty inventory outlines).
 */
const PLACEHOLDERS: Record<string, string> = {
  "Weapon 1": "Broadsword", "Weapon 2": "Wooden Buckler", Helmet: "Rusted Greathelm", "Body Armour": "Leather Vest",
  Gloves: "Stocky Mitts", Boots: "Rawhide Boots", Amulet: "Crimson Amulet", "Ring 1": "Iron Ring", "Ring 2": "Iron Ring",
  "Ring 3": "Iron Ring", Belt: "Rawhide Belt", "Flask 1": "Lesser Life Flask", "Flask 2": "Lesser Mana Flask",
  "Charm 1": "Ruby Charm", "Charm 2": "Ruby Charm", "Charm 3": "Ruby Charm",
  "Prospero's Coin 1": "Prospero's Coin", "Prospero's Coin 2": "Prospero's Coin",
  "Arm 1": "Guarding Arm", "Arm 2": "Guarding Arm", "Leg 1": "Evasive Leg", "Leg 2": "Evasive Leg",
};
/** The drawn outline for an empty slot with no imported picture of its item. */
export const placeholderIcon = (slot: string): "coin" | "arm" | "leg" | undefined =>
  slot.startsWith("Prospero's Coin") ? "coin" : slot.startsWith("Arm ") ? "arm" : slot.startsWith("Leg ") ? "leg" : undefined;
export const placeholderBase = (slot: string): string | undefined => PLACEHOLDERS[slot.replace(/ (Swap|Set 3)$/, "")];

/** Transcendent Limbs have no modifiers in PoB's data, so there's nothing to craft on them. */
export const hasMods = (slot: string) => !/^(Arm|Leg) \d/.test(slot);

/** The Items tab's groups of slots, in the order the game's inventory reads. */
export const SLOT_GROUPS: { title: string; slots: string[] }[] = [
  { title: "Weapons", slots: ["Weapon 1", "Weapon 2"] },
  { title: "Armour", slots: ["Helmet", "Body Armour", "Gloves", "Boots"] },
  { title: "Jewellery", slots: ["Amulet", "Ring 1", "Ring 2", "Ring 3", "Belt"] },
  { title: "Flasks and charms", slots: ["Flask 1", "Flask 2", "Charm 1", "Charm 2", "Charm 3"] },
  { title: "Other slots", slots: ["Prospero's Coin 1", "Prospero's Coin 2", "Arm 1", "Arm 2", "Leg 1", "Leg 2"] },
];

/** CSS class for an item rarity, matching the game's name colours. */
export const rarityClass = (r?: string) => (r ? r.toLowerCase() : "normal");
