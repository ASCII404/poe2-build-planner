import { describe, expect, it } from "vitest";
import { flaskFrames } from "./itemArt.svelte";

describe("flaskFrames", () => {
  it("spots a flask's three-frame strip, not other art", () => {
    expect(flaskFrames("Art/2DItems/Flasks/Basetypes/FlaskLife06.dds", 133, 89)).toBe(true);
    expect(flaskFrames("Art/2DItems/Flasks/Uniques/OlrothsResolve.dds", 133, 89)).toBe(true);
    expect(flaskFrames("Art/2DItems/Amulets/Amulet1.dds", 45, 45)).toBe(false);
    expect(flaskFrames("Art/2DItems/Flasks/Charms/RubyCharm.dds", 45, 45)).toBe(false);
  });
});
