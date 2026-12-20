import { describe, expect, it } from "vitest";
import { actLabel, noteLines, stageTitle, slotName, stageFor, stageLabel, stageLevel, stageSteps, stepBreakdown, passiveHighlights } from "./plan";

const stages = [
  { from: 0, to: 15 },
  { from: 16, to: 25 },
  { from: 26, to: 100 },
];

describe("plan helpers", () => {
  it("labels stages the way guides do", () => {
    expect(stages.map(stageLabel)).toEqual(["Levels 1–15", "Levels 16–25", "Level 26+"]);
  });

  it("finds the stage for a level and the level to load it at", () => {
    expect(stageFor(stages, 20)).toBe(stages[1]);
    expect(stageFor(stages, 90)).toBe(stages[2]);
    expect(stageLevel(stages[0])).toBe(1);
  });

  it("keeps the useful part of a step note", () => {
    expect(noteLines("Allocation Step #1\n- Next node: Attack Damage")).toEqual(["- Next node: Attack Damage"]);
    expect(noteLines(undefined)).toEqual([]);
  });

  it("names gear slots", () => {
    expect(slotName("Helm1")).toBe("Helmet");
    expect(slotName("Mystery9")).toBe("Mystery9");
  });
});

describe("stepBreakdown", () => {
  it("separates passives, weapon set, ascendancy and quest steps", () => {
    const steps = [
      { step: 1, name: "a" },
      { step: 2, name: "b", weapon_set: 1 },
      { step: 3, name: "c", weapon_set: 2 },
      { step: 4, name: "d", ascendancy: true },
      { step: 5, name: "Passive point from a quest reward", quest: true },
    ];
    expect(stepBreakdown(steps)).toBe("1 passive, 2 weapon set passives, 1 ascendancy passive, 1 quest reward");
  });
});

describe("stageSteps", () => {
  it("keeps the steps of the loaded stage", () => {
    const steps = [
      { step: 1, name: "a" },
      { step: 2, name: "b", other_stage: true },
      { step: 3, name: "c" },
    ];
    expect(stageSteps(steps).map((s) => s.step)).toEqual([1, 3]);
  });
});

describe("act labels", () => {
  const acts = [
    { name: "Act 1", from: 1, to: 15 },
    { name: "Act 2", from: 16, to: 30 },
    { name: "Act 3", from: 31, to: 44 },
    { name: "Act 4", from: 45, to: 52 },
    { name: "Interludes", from: 53, to: 64 },
    { name: "Endgame", from: 65, to: 100 },
  ];
  it("names the acts a stage covers", () => {
    expect(actLabel({ from: 0, to: 15 }, acts)).toBe("Act 1");
    expect(actLabel({ from: 16, to: 44 }, acts)).toBe("Act 2–3");
    expect(actLabel({ from: 31, to: 100 }, acts)).toBe("Act 3+");
    expect(actLabel({ from: 45, to: 64 }, acts)).toBe("Act 4 – Interludes");
    expect(actLabel({ from: 70, to: 100 }, acts)).toBe("Endgame");
    expect(actLabel({ from: 1, to: 15 }, undefined)).toBeUndefined();
  });
  it("puts the act before the levels", () => {
    expect(stageTitle({ from: 16, to: 30 }, acts)).toBe("Act 2 · Levels 16–30");
    expect(stageTitle({ from: 16, to: 30 }, [])).toBe("Levels 16–30");
  });
});

describe("passiveHighlights", () => {
  it("groups a snapshot's keystones, notables and ascendancy notables by name, once each", () => {
    const steps = [
      { step: 1, name: "Unwavering Stance", keystone: true },
      { step: 2, name: "Killer Instinct", notable: true },
      { step: 3, name: "Anger Management", notable: true },
      { step: 4, name: "Killer Instinct", notable: true, weapon_set: 2 },
      { step: 5, name: "The Unseen Path", notable: true, ascendancy: true },
      { step: 6, name: "Attribute" },
      { step: 7, name: "Quest reward", quest: true, notable: true },
    ];
    expect(passiveHighlights(steps)).toEqual({
      keystones: ["Unwavering Stance"],
      notables: ["Anger Management", "Killer Instinct"],
      ascendancy: ["The Unseen Path"],
    });
  });
});
