import { describe, expect, it } from "vitest";
import { clampZoom, MAX_ZOOM } from "./zoom";

describe("clampZoom", () => {
  it("stops zooming out a little past the whole tree", () => {
    expect(clampZoom(0.001, 0.05)).toBeCloseTo(0.04);
  });
  it("stops zooming in at the game's closest zoom", () => {
    expect(clampZoom(5, 0.05)).toBe(MAX_ZOOM);
  });
  it("leaves scales in range alone", () => {
    expect(clampZoom(0.2, 0.05)).toBe(0.2);
  });
  it("never forbids the fitted view of a small tree", () => {
    expect(clampZoom(1, 0.9)).toBe(0.9);
  });
});
