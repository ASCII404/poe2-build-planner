// Helpers for guides imported from in-game .build files.
import type { BuildPlan } from "./engine";

export type Stage = BuildPlan["stages"][number];

/** "Levels 16–25", "Level 26+", "Levels 1–15" (level 0 shown as 1). */
export function stageLabel(stage: Stage): string {
  const from = Math.max(1, stage.from);
  if (stage.to >= 100) return `Level ${from}+`;
  return `Levels ${from}–${stage.to}`;
}

/** The stage a character level falls in, or undefined. */
export function stageFor(stages: Stage[], level: number): Stage | undefined {
  return stages.find((s) => level >= s.from && level <= s.to);
}

/** The level to load a stage at: its first level (at least 1). */
export const stageLevel = (stage: Stage) => Math.max(1, stage.from);

/** The guide's steps for the stage that's loaded (all of them when it has no stages). */
export const stageSteps = (steps: BuildPlan["steps"]) => steps.filter((s) => !s.other_stage);

/** Splits a step note into lines and drops the repeated "Allocation Step #N" header. */
export function noteLines(note: string | undefined): string[] {
  if (!note) return [];
  return note
    .split("\n")
    .map((l) => l.trim())
    .filter((l) => l && !/^Allocation Step #\d+$/i.test(l));
}

const SLOT_NAMES: Record<string, string> = {
  Weapon1: "Weapon",
  Offhand1: "Off hand",
  Weapon2: "Weapon swap",
  Offhand2: "Off hand swap",
  Helm1: "Helmet",
  BodyArmour1: "Body armour",
  Gloves1: "Gloves",
  Boots1: "Boots",
  Amulet1: "Amulet",
  Ring1: "Left ring",
  Ring2: "Right ring",
  Belt1: "Belt",
  Flask1: "Flask",
  Trinket1: "Charm",
};

/** "Helm1" -> "Helmet"; unknown ids are shown as they are. */
export const slotName = (id: string | undefined) => (id ? (SLOT_NAMES[id] ?? id) : "Item");

/**
 * What a guide's steps are made of. A step isn't always a passive point:
 * quest rewards are listed as steps, ascendancy passives use their own
 * points, and a weapon set passive is listed once per set it's taken in.
 */
export function stepBreakdown(steps: BuildPlan["steps"]): string {
  let passives = 0;
  let weaponSet = 0;
  let ascendancy = 0;
  let quest = 0;
  for (const s of steps) {
    if (s.quest) quest++;
    else if (s.ascendancy) ascendancy++;
    else if (s.weapon_set) weaponSet++;
    else passives++;
  }
  const parts = [`${passives} passive${passives === 1 ? "" : "s"}`];
  if (weaponSet) parts.push(`${weaponSet} weapon set passive${weaponSet === 1 ? "" : "s"}`);
  if (ascendancy) parts.push(`${ascendancy} ascendancy passive${ascendancy === 1 ? "" : "s"}`);
  if (quest) parts.push(`${quest} quest reward${quest === 1 ? "" : "s"}`);
  return parts.join(", ");
}
