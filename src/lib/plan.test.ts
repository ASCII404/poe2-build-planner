import { describe, expect, it } from "vitest";
import { noteLines, slotName, stageFor, stageLabel, stageLevel } from "./plan";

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
