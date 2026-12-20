import type { CraftSpec } from "./engine";

// What the Build overview and Items tab share about the gear: the weapon set
// on show (the game's I / II / III tabs), and the item dialog that's open,
// so both tabs pick, paste and craft items the same way, in place.
export const gearView = $state<{
  weaponSet: number;
  /** Choosing from every item that fits the slot, or pasting an item's text. */
  editing: { slot: string; mode: "pick" | "paste" } | null;
  /** The crafter, open on a base type (new item) or an item made there before. */
  crafting: { slot: string; baseId: string; initial?: CraftSpec } | null;
}>({ weaponSet: 1, editing: null, crafting: null });

export const chooseItem = (slot: string) => (gearView.editing = { slot, mode: "pick" });
export const pasteItem = (slot: string) => (gearView.editing = { slot, mode: "paste" });
export const editMods = (slot: string, craft: CraftSpec) => (gearView.crafting = { slot, baseId: craft.base_id, initial: craft });
