// The Build overview's radar chart: the build's profile on a few axes, each
// scored 0..1 against fixed reference points so builds can be compared.
// Damage and effective HP use a log scale (they grow by orders of magnitude
// over a character's life); the rest are linear between sensible bounds.
import { formatNumber } from "./skillDamage";

export interface RadarAxis {
  key: string;
  label: string;
  /** 0..1, where the axis's point sits. */
  score: number;
  /** The real number behind it, for the label. */
  text: string;
  /** What the axis measures and how it's scored. */
  hint: string;
}

const clamp01 = (n: number) => (Number.isFinite(n) ? Math.min(1, Math.max(0, n)) : 0);
const pct = (n: number) => `${formatNumber(n)}%`;
/** log10 score: `lo` → 0, `hi` → 1. */
const logScore = (v: number, lo: number, hi: number) =>
  v > 0 ? clamp01((Math.log10(v) - Math.log10(lo)) / (Math.log10(hi) - Math.log10(lo))) : 0;

/**
 * The build's profile from PoB's main output. `damage` is the DPS to show
 * (the combo total when there is one); without it the main skill's DPS is used.
 */
export function buildProfile(stats: Record<string, number>, damage?: number): RadarAxis[] {
  const s = (k: string) => (Number.isFinite(stats[k]) ? stats[k] : 0);
  const dps = damage && damage > 0 ? damage : Math.max(s("FullDPS"), s("CombinedDPS"), s("TotalDPS"));

  const evade = Math.max(s("EvadeChance"), s("MeleeEvadeChance"));
  // Chance a hit is avoided or reduced: armour's reduction, evasion, block.
  const mitigation = 1 - (1 - clamp01(s("PhysicalDamageReduction") / 100)) * (1 - clamp01(evade / 100)) * (1 - clamp01(s("BlockChance") / 100));

  // Elemental resistances count up to the 75% cap; chaos counts a quarter.
  const ele = ["FireResist", "ColdResist", "LightningResist"].map((k) => clamp01(s(k) / 75));
  const res = (ele[0] + ele[1] + ele[2]) / 3 * 0.75 + clamp01(s("ChaosResist") / 75) * 0.25;
  const resText = `${Math.round(s("FireResist"))}/${Math.round(s("ColdResist"))}/${Math.round(s("LightningResist"))}/${Math.round(s("ChaosResist"))}`;

  const pool = s("Life") + s("EnergyShield");
  const regen = s("LifeRegenRecovery") + s("EnergyShieldRegenRecovery");
  const regenPct = pool > 0 ? (regen / pool) * 100 : 0;

  const move = s("MovementSpeedMod") || 1;

  return [
    { key: "damage", label: "Damage", score: logScore(dps, 10, 1e7), text: `${formatNumber(dps)} DPS`,
      hint: "DPS on a log scale: 10 at the centre, 10 million at the edge." },
    { key: "speed", label: "Speed", score: clamp01(s("Speed") / 6), text: `${formatNumber(s("Speed"))}/s`,
      hint: "Main skill's casts or attacks per second; 6 per second reaches the edge." },
    { key: "ehp", label: "Effective HP", score: logScore(s("TotalEHP"), 300, 1e5), text: formatNumber(s("TotalEHP")),
      hint: "Path of Building's effective hit pool on a log scale: 300 at the centre, 100k at the edge." },
    { key: "mitigation", label: "Mitigation", score: mitigation, text: pct(mitigation * 100),
      hint: "Chance to avoid or reduce a physical hit, from armour, evasion and block together." },
    { key: "resists", label: "Resistances", score: clamp01(res), text: resText,
      hint: "Fire/cold/lightning up to the 75% cap, chaos counting a quarter." },
    { key: "recovery", label: "Recovery", score: clamp01(regenPct / 5), text: `${formatNumber(regenPct)}%/s`,
      hint: "Life and energy shield regenerated per second, as a share of the pool; 5% per second reaches the edge." },
    { key: "movement", label: "Movement", score: clamp01((move - 0.7) / 0.8), text: pct(Math.round((move - 1) * 100)),
      hint: "Movement speed: −30% at the centre, +50% at the edge." },
  ];
}

/** Points of a polygon for scores on a radar of radius r centred at (cx, cy), first axis straight up. */
export function radarPoints(scores: number[], cx: number, cy: number, r: number): [number, number][] {
  const n = scores.length;
  return scores.map((v, i) => {
    const a = -Math.PI / 2 + (i * 2 * Math.PI) / n;
    return [cx + Math.cos(a) * r * v, cy + Math.sin(a) * r * v];
  });
}
