import { describe, expect, it } from "vitest";
import { distinctSlots, formatDelta, hotkeyFromEvent, keyStats, verdict, type CheckSlot } from "./itemCheck";

const stats = { FullDPS: 1000, TotalEHP: 5000, Life: 500, FireResist: 75, ColdResist: 40 };
const slot = (deltas: Record<string, number>, current?: string): CheckSlot => ({ slot: "Ring 1", current, changes: [], deltas });

describe("item check", () => {
  it("picks the stats that change, with percentages", () => {
    const ks = keyStats(slot({ FullDPS: 100, Life: 40, ColdResist: 25, Armour: 3 }), stats);
    expect(ks.map((s) => s.label)).toEqual(["Damage", "Life", "Cold Res", "Armour"]);
    expect(formatDelta(ks[0])).toBe("+100 (+10%)");
    expect(formatDelta(ks[1])).toBe("+40 (+8%)");
    expect(formatDelta(ks[2])).toBe("+25%");
  });

  it("gives a verdict", () => {
    expect(verdict(keyStats(slot({ FullDPS: 100, Life: 40 }), stats))).toBe("upgrade");
    expect(verdict(keyStats(slot({ FullDPS: -100 }), stats))).toBe("downgrade");
    expect(verdict(keyStats(slot({ FullDPS: 100, ColdResist: -20 }), stats))).toBe("trade-off");
    // Tiny changes and armour alone don't count.
    expect(verdict(keyStats(slot({ FullDPS: 1, Armour: 50 }), stats))).toBe("same");
    expect(verdict([])).toBe("same");
  });

  it("shows two empty ring slots once", () => {
    const a = slot({ Life: 40 });
    const b = { ...slot({ Life: 40 }), slot: "Ring 2" };
    expect(distinctSlots([a, b])).toHaveLength(1);
    expect(distinctSlots([a, { ...b, current: "Ruby Ring" }])).toHaveLength(2);
  });

  it("reads hotkeys", () => {
    const ev = (code: string, key: string, m: Partial<KeyboardEvent> = {}) => ({ code, key, ctrlKey: false, shiftKey: false, altKey: false, metaKey: false, ...m });
    expect(hotkeyFromEvent(ev("KeyD", "D", { ctrlKey: true, shiftKey: true }))).toBe("Ctrl+Shift+D");
    expect(hotkeyFromEvent(ev("F2", "F2"))).toBe("F2");
    expect(hotkeyFromEvent(ev("KeyD", "d"))).toBeNull();
    expect(hotkeyFromEvent(ev("ShiftLeft", "Shift", { shiftKey: true }))).toBeNull();
  });
});
