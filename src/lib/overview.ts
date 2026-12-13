// Helpers for the Build overview's inventory view.

/** Where each gear slot sits in the inventory grid (CSS grid-area names) and its size in grid units. */
export const DOLL_SLOTS: { slot: string; area: string; label: string; w: number; h: number }[] = [
  { slot: "Weapon 1", area: "w1", label: "Weapon", w: 2, h: 4 },
  { slot: "Helmet", area: "helm", label: "Helmet", w: 2, h: 2 },
  { slot: "Weapon 2", area: "w2", label: "Off hand", w: 2, h: 4 },
  { slot: "Amulet", area: "amu", label: "Amulet", w: 0.9, h: 1 },
  { slot: "Ring 1", area: "r1", label: "Ring", w: 0.9, h: 1 },
  { slot: "Body Armour", area: "body", label: "Body armour", w: 2, h: 3 },
  { slot: "Ring 2", area: "r2", label: "Ring", w: 0.9, h: 1 },
  { slot: "Gloves", area: "glo", label: "Gloves", w: 2, h: 2 },
  { slot: "Belt", area: "belt", label: "Belt", w: 2, h: 1 },
  { slot: "Boots", area: "boo", label: "Boots", w: 2, h: 2 },
];

export const BELT_SLOTS = ["Flask 1", "Flask 2", "Charm 1", "Charm 2", "Charm 3"];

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

/** CSS class for an item rarity, matching the game's name colours. */
export const rarityClass = (r?: string) => (r ? r.toLowerCase() : "normal");

// The inventory doll's size in grid units: 6 full columns plus the two
// narrow ring/amulet columns, 6 rows. The flask/charm row under it is 1.2
// units tall. Spacing in px matches .doll/.gear in OverviewPanel.
export const DOLL_GAP = 6;
const DOLL_COLS = 6 + 2 * 0.9;
const DOLL_ROWS = 6;
const BELT_ROWS = 1.2;
const DOLL_CHROME = 2 * 16 + 2; // padding + border
const BELT_MARGIN = 8;

/**
 * The size of one inventory unit in px so the gear fills the space it has
 * (width × height available to the doll and the flask/charm row), keeping
 * the in-game proportions. Clamped so it stays usable on small windows and
 * doesn't get silly on very large ones.
 */
export function dollUnit(width: number, height: number, min = 40, max = 130): number {
  if (!(width > 0)) return min;
  const byW = (width - DOLL_CHROME - 7 * DOLL_GAP) / DOLL_COLS;
  const byH = height > 0
    ? (height - DOLL_CHROME - 5 * DOLL_GAP - BELT_MARGIN) / (DOLL_ROWS + BELT_ROWS)
    : Infinity;
  return Math.floor(Math.max(min, Math.min(max, byW, byH)));
}

/** What kind of item a slot holds, for its empty-slot outline. */
export function slotKind(slot: string): string {
  const s = slot.toLowerCase();
  if (s.startsWith("weapon")) return / 2( |$)/.test(s) ? "offhand" : "weapon";
  if (s.startsWith("body")) return "body";
  if (s.startsWith("ring")) return "ring";
  for (const k of ["helmet", "gloves", "boots", "amulet", "belt", "flask", "charm", "jewel"]) {
    if (s.startsWith(k)) return k;
  }
  return "";
}
