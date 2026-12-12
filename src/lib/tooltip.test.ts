import { describe, expect, it } from "vitest";
import { placeTip } from "./tooltip.svelte";

const win = { width: 1000, height: 800 };

describe("placeTip", () => {
  it("goes below the word when there's room", () => {
    expect(placeTip({ left: 100, top: 100, bottom: 120, right: 150 }, 300, 200, win)).toEqual({ left: 100, top: 126 });
  });
  it("flips above near the bottom and shifts left near the right edge", () => {
    expect(placeTip({ left: 900, top: 700, bottom: 720, right: 950 }, 300, 200, win)).toEqual({ left: 692, top: 494 });
  });
});
