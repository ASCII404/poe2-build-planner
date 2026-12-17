// Item check: what the engine's check_item says about a copied item, turned
// into a verdict and the few numbers worth a glance while playing.
import { invoke } from "@tauri-apps/api/core";
import type { ItemLine } from "./engine";

export interface CheckSlot {
  slot: string;
  /** What the slot holds now. */
  current?: string;
  /** Path of Building's comparison lines. */
  changes: string[];
  deltas: Record<string, number>;
}

export interface CheckedItem {
  name: string;
  base: string;
  rarity?: string;
  lines: ItemLine[];
  level_req?: number;
  /** The build's stats now. */
  stats: Record<string, number>;
  slots: CheckSlot[];
}

export interface CheckResult {
  result?: CheckedItem | null;
  error?: string | null;
  at: number;
}

export interface ItemCheckSettings {
  hotkey: string | null;
  default_hotkey: string;
  error?: string | null;
}

export const itemCheckSettings = () => invoke<ItemCheckSettings>("item_check_settings");
/** "" or null turns the hotkey off. */
export const setItemCheckHotkey = (hotkey: string | null) => invoke<ItemCheckSettings>("set_item_check_hotkey", { hotkey });
export const lastItemCheck = () => invoke<CheckResult>("last_item_check");
export const runItemCheck = () => invoke<void>("run_item_check");
export const hideItemCheck = () => invoke<void>("hide_item_check");

export interface KeyStat {
  key: string;
  label: string;
  delta: number;
  /** Change against the build's value now, when it isn't zero. */
  pct?: number;
  /** Shown with % (resistances). */
  percent?: boolean;
}

const KEY_STATS: { keys: string[]; label: string; percent?: boolean }[] = [
  { keys: ["FullDPS", "CombinedDPS", "TotalDPS"], label: "Damage" },
  { keys: ["TotalEHP"], label: "Effective HP" },
  { keys: ["Life"], label: "Life" },
  { keys: ["EnergyShield"], label: "Energy Shield" },
  { keys: ["Mana"], label: "Mana" },
  { keys: ["Spirit"], label: "Spirit" },
  { keys: ["FireResist"], label: "Fire Res", percent: true },
  { keys: ["ColdResist"], label: "Cold Res", percent: true },
  { keys: ["LightningResist"], label: "Lightning Res", percent: true },
  { keys: ["ChaosResist"], label: "Chaos Res", percent: true },
  { keys: ["Armour"], label: "Armour" },
  { keys: ["Evasion"], label: "Evasion" },
  { keys: ["MovementSpeedMod"], label: "Move speed" },
];

/** The stats that change, in a fixed order. Damage uses the first total the build has. */
export function keyStats(slot: CheckSlot, stats: Record<string, number>): KeyStat[] {
  const out: KeyStat[] = [];
  for (const k of KEY_STATS) {
    const key = k.keys.find((x) => slot.deltas[x] !== undefined && slot.deltas[x] !== 0) ?? k.keys.find((x) => stats[x]) ?? k.keys[0];
    const delta = slot.deltas[key];
    if (!delta || Math.abs(delta) < 1e-6) continue;
    if (key === "MovementSpeedMod") {
      out.push({ key, label: k.label, delta: delta * 100, percent: true });
      continue;
    }
    const before = stats[key];
    const pct = before ? (delta / Math.abs(before)) * 100 : undefined;
    out.push({ key, label: k.label, delta, pct, percent: k.percent });
  }
  return out;
}

export type Verdict = "upgrade" | "downgrade" | "trade-off" | "same";

/**
 * Upgrade when nothing that matters goes down; downgrade when nothing goes
 * up. Changes under half a percent (or half a resistance point) don't count.
 */
export function verdict(stats: KeyStat[]): Verdict {
  const matters = (s: KeyStat) => (s.percent ? Math.abs(s.delta) >= 0.5 : s.pct === undefined ? Math.abs(s.delta) >= 1 : Math.abs(s.pct) >= 0.5);
  const counted = stats.filter((s) => s.key !== "Mana" && s.key !== "Armour" && s.key !== "Evasion" && matters(s));
  const up = counted.some((s) => s.delta > 0);
  const down = counted.some((s) => s.delta < 0);
  return up && down ? "trade-off" : up ? "upgrade" : down ? "downgrade" : "same";
}

export const VERDICT_TEXT: Record<Verdict, string> = {
  upgrade: "Upgrade",
  downgrade: "Downgrade",
  "trade-off": "Trade-off",
  same: "No real change",
};

const fmt = (n: number, digits: number) =>
  Math.abs(n) >= 10000 ? `${(n / 1000).toFixed(1)}k` : n.toFixed(Math.abs(n) >= 100 ? 0 : digits).replace(/\.0+$/, "");

/** "+12.5%" or "+40 (+8%)". */
export function formatDelta(s: KeyStat): string {
  const sign = s.delta > 0 ? "+" : "";
  if (s.percent) return `${sign}${fmt(s.delta, 1)}%`;
  const main = `${sign}${fmt(s.delta, 1)}`;
  return s.pct === undefined || !isFinite(s.pct) ? main : `${main} (${s.pct > 0 ? "+" : ""}${fmt(s.pct, 1)}%)`;
}

/** Ring 1 and Ring 2 (or flask slots) say the same when both are empty; keep one. */
export function distinctSlots(slots: CheckSlot[]): CheckSlot[] {
  const seen = new Set<string>();
  return slots.filter((s) => {
    const sig = `${s.current ?? ""}|${JSON.stringify(s.deltas)}`;
    if (seen.has(sig)) return false;
    seen.add(sig);
    return true;
  });
}

/** A key event as a hotkey ("Ctrl+Shift+D"), or null while only modifiers are held. */
export function hotkeyFromEvent(e: Pick<KeyboardEvent, "key" | "code" | "ctrlKey" | "shiftKey" | "altKey" | "metaKey">): string | null {
  if (["Control", "Shift", "Alt", "Meta", "AltGraph"].includes(e.key)) return null;
  let key: string | null = null;
  if (/^Key[A-Z]$/.test(e.code)) key = e.code.slice(3);
  else if (/^Digit[0-9]$/.test(e.code)) key = e.code.slice(5);
  else if (/^F([1-9]|1[0-9]|2[0-4])$/.test(e.code)) key = e.code;
  else if (/^Numpad[0-9]$/.test(e.code)) key = e.code;
  else if (["Backquote", "Minus", "Equal", "BracketLeft", "BracketRight", "Backslash", "Semicolon", "Quote", "Comma", "Period", "Slash", "Insert", "Home", "End", "PageUp", "PageDown", "Pause"].includes(e.code)) key = e.code;
  if (!key) return null;
  const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(Boolean) as string[];
  // A plain letter or number would fire while typing in the game's chat.
  if (!mods.length && !/^F\d+$/.test(key) && !["Insert", "Home", "End", "PageUp", "PageDown", "Pause"].includes(key)) return null;
  return [...mods, key].join("+");
}
