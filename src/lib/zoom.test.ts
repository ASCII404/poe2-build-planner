import { describe, expect, it } from "vitest";
import { MAX_ZOOM, clampPan, clampZoom } from "./zoom";

describe("clampZoom", () => {
  it("stops zooming out at the fitted scale", () => {
    expect(clampZoom(0.01, 0.05)).toBe(0.05);
    expect(clampZoom(0.1, 0.05)).toBe(0.1);
    expect(clampZoom(5, 0.05)).toBe(MAX_ZOOM);
  });
});

describe("clampPan", () => {
  const tree = { minX: -1000, minY: -1000, maxX: 1000, maxY: 1000 };
  const view = { width: 800, height: 600 };
  it("centres a tree smaller than the view", () => {
    expect(clampPan({ x: 0, y: 0 }, 0.2, tree, view)).toEqual({ x: 400, y: 300 });
  });
  it("keeps a bigger tree's edges at the view's edges", () => {
    // Scale 1: the tree spans -1000..1000 on screen, offset by pos.
    expect(clampPan({ x: 5000, y: -5000 }, 1, tree, view)).toEqual({ x: 1000, y: 600 - 1000 });
    expect(clampPan({ x: 100, y: 50 }, 1, tree, view)).toEqual({ x: 100, y: 50 });
  });
});
