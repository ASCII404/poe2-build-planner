import { describe, expect, it } from "vitest";
import { classArtSprite } from "./treeArt";

describe("classArtSprite", () => {
  it("keeps sprite frame names as they are", () => {
    expect(classArtSprite("classWitch:Class1")).toBe("classWitch:Class1");
  });
  it("maps the newer engine's texture names to sprite frames", () => {
    expect(classArtSprite("ClassesRanger")).toBe("classRanger:Class0");
    expect(classArtSprite("ClassesDeadeye")).toBe("classRanger:Class1");
    expect(classArtSprite("ClassesPathfinder")).toBe("classRanger:Class3");
    expect(classArtSprite("ClassesAbyssal Lich")).toBe("classWitch:Class4");
    expect(classArtSprite("ClassesSmith of Kitava")).toBe("classWarrior:Class3");
  });
});
