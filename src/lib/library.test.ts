import { describe, expect, it } from "vitest";
import { compareVersions, describeSaved, formatGameVersion, isOlderGame } from "./library";

describe("saved build versions", () => {
  it("formats PoB tree versions as game versions", () => {
    expect(formatGameVersion("1_0")).toBe("1.0");
    expect(formatGameVersion("0_4")).toBe("0.4");
    expect(formatGameVersion(null)).toBe("unknown");
  });

  it("compares versions part by part", () => {
    expect(compareVersions("0_4", "1_0")).toBeLessThan(0);
    expect(compareVersions("1_0", "1_0")).toBe(0);
    expect(compareVersions("1_10", "1_9")).toBeGreaterThan(0);
    expect(compareVersions("1_0", "1_0_1")).toBeLessThan(0);
  });

  it("flags builds from an older game version only", () => {
    expect(isOlderGame({ game_version: "0_5" }, "1_0")).toBe(true);
    expect(isOlderGame({ game_version: "1_0" }, "1_0")).toBe(false);
    expect(isOlderGame({ game_version: null }, "1_0")).toBe(false);
    expect(isOlderGame({ game_version: "0_5" }, null)).toBe(false);
  });

  it("describes a build in one line", () => {
    const b = { id: "b1", name: "x", created_at: 0, updated_at: 0, class: "Witch", ascendancy: "Infernalist", level: 90, main_skill: "Fireball" };
    expect(describeSaved(b)).toBe("Infernalist · level 90 · Fireball");
  });
});
