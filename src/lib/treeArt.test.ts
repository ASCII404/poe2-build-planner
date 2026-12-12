import { describe, expect, it } from "vitest";
import type { TreeNode } from "./engine";
import { frameName, iconNames } from "./treeArt";

const node = (over: Partial<TreeNode>): TreeNode => ({ id: 1, x: 0, y: 0, type: "Normal", stats: [], links: [], ...over });

describe("tree art names", () => {
  it("picks the game's frame for each node kind and state", () => {
    expect(frameName(node({}), "normal")).toBe("frame:PSSkillFrame");
    expect(frameName(node({}), "alloc")).toBe("frame:PSSkillFrameActive");
    expect(frameName(node({ type: "Notable" }), "path")).toBe("frame:NotableFrameCanAllocate");
    expect(frameName(node({ type: "Keystone" }), "alloc")).toBe("frame:KeystoneFrameAllocated");
    expect(frameName(node({ type: "Socket" }), "normal")).toBe("frame:JewelFrameUnallocated");
    expect(frameName(node({ type: "Notable", ascendancy: "Titan" }), "alloc")).toBe("frame:AscendancyFrameNotableAllocated");
    expect(frameName(node({ ascendancy: "Titan" }), "normal")).toBe("frame:AscendancyFrameNormalUnallocated");
    expect(frameName(node({ type: "ClassStart" }), "alloc")).toBeUndefined();
  });

  it("uses the coloured icon when allocated and the grey one otherwise", () => {
    const n = node({ type: "Notable", icon: "Art/2DArt/SkillIcons/passives/Harrier.dds" });
    expect(iconNames(n, true)).toEqual(["notableActive:Art/2DArt/SkillIcons/passives/Harrier.png"]);
    expect(iconNames(n, false)[0]).toBe("notableInactive:Art/2DArt/SkillIcons/passives/Harrier.png");
    expect(iconNames(node({ type: "Socket", icon: "x.png" }), true)).toEqual([]);
  });
});
