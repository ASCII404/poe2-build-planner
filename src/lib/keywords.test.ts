import { describe, expect, it } from "vitest";
import { makeGlossary, splitKeywords } from "./keywords";

const g = makeGlossary({ Hit: "A hit.", "Critical Hit": "A big hit.", Ignite: "Burns.", Chain: "Jumps." });

describe("splitKeywords", () => {
  it("prefers the longest term and keeps the text intact", () => {
    const parts = splitKeywords("Critical Hits Ignite enemies", g);
    expect(parts.map((p) => p.text).join("")).toBe("Critical Hits Ignite enemies");
    expect(parts.filter((p) => p.term).map((p) => p.term)).toEqual(["Critical Hit", "Ignite"]);
  });
  it("matches word forms", () => {
    const terms = splitKeywords("Chains to Ignited enemies", g).filter((p) => p.term).map((p) => p.term);
    expect(terms).toEqual(["Chain", "Ignite"]);
  });
  it("leaves text alone without a glossary or inside words", () => {
    expect(splitKeywords("Hitting", null)).toEqual([{ text: "Hitting" }]);
    expect(splitKeywords("Whitehall", g)).toEqual([{ text: "Whitehall" }]);
  });
});
