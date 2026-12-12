// One floating tooltip for the whole app, drawn above everything (so panels
// and scroll areas can't clip or cover it) and kept inside the window.

export interface Tip {
  title: string;
  text: string;
  /** The hovered element's box, in window coordinates. */
  anchor: { left: number; top: number; bottom: number; right: number };
}

export const tooltip = $state<{ tip: Tip | null }>({ tip: null });

export function showTip(el: HTMLElement, title: string, text: string) {
  const r = el.getBoundingClientRect();
  tooltip.tip = { title, text, anchor: { left: r.left, top: r.top, bottom: r.bottom, right: r.right } };
}

export function hideTip() {
  tooltip.tip = null;
}

/** Where to put a box of size w x h next to the anchor, inside the window. */
export function placeTip(
  anchor: Tip["anchor"],
  w: number,
  h: number,
  win: { width: number; height: number },
  gap = 6,
): { left: number; top: number } {
  const margin = 8;
  let left = Math.min(anchor.left, win.width - w - margin);
  left = Math.max(margin, left);
  const below = anchor.bottom + gap;
  const above = anchor.top - gap - h;
  let top = below + h <= win.height - margin ? below : above >= margin ? above : Math.max(margin, win.height - h - margin);
  return { left, top };
}
