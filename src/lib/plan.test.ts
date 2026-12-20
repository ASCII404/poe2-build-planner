import { describe, expect, it } from "vitest";
import { noteLines, slotName, stageFor, stageLabel, stageLevel, stageSteps, stepBreakdown } from "./plan";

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
