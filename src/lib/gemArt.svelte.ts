// Gem and skill icons. Sheets live in public/gem-art:
//   skill-icons: skill icons from Path of Building 2's packed art (always there)
//   gem-items:   gem item art from the player's own game files (optional,
//                made by scripts/convert-item-art.py from npm run extract-art)
// Each sheet is a .webp with a .json of { cell, icons: { "<game path>": [x, y] } }.

interface Sheet {
  url: string;
  cell: number;
  w: number;
  h: number;
}

import { gameDataUrl } from "./gameData";

// skill-icons ships with the app; gem-items is game data.
const sheets = () => ["/gem-art/skill-icons", gameDataUrl("gem-art/gem-items")];

const state = $state<{ ready: boolean; byPath: Map<string, { sheet: Sheet; x: number; y: number }>; byName: Map<string, string> }>({
  ready: false,
  byPath: new Map(),
  byName: new Map(),
});
let loading: Promise<void> | null = null;

async function loadSheet(base: string) {
  try {
    const res = await fetch(`${base}.json`);
    if (!res.ok) return;
    const data = (await res.json()) as { cell: number; icons: Record<string, [number, number]>; names?: Record<string, string> };
    const img = new Image();
    img.src = `${base}.webp`;
    await img.decode();
    const sheet: Sheet = { url: img.src, cell: data.cell, w: img.naturalWidth, h: img.naturalHeight };
    for (const [path, [x, y]] of Object.entries(data.icons)) state.byPath.set(path.toLowerCase(), { sheet, x, y });
    // Gem item art is keyed by gem name too, for gems PoB has no icon for.
    for (const [name, path] of Object.entries(data.names ?? {})) state.byName.set(name.toLowerCase(), path.toLowerCase());
  } catch {
    // Missing or broken sheet: icons fall back to coloured gems.
  }
}

/** Loads the sheets once; safe to call from every component. */
export function loadGemArt(): Promise<void> {
  loading ??= Promise.all(sheets().map(loadSheet)).then(() => {
    state.ready = true;
  });
  return loading;
}

/** CSS for a `size`-px icon, or null when there's no art for this gem. */
export function gemIconStyle(icon: string | undefined, name: string | undefined, size: number): string | null {
  if (!state.ready) return null;
  const path = icon?.toLowerCase();
  const hit = (path && state.byPath.get(path)) || (name && state.byPath.get(state.byName.get(name.toLowerCase()) ?? ""));
  if (!hit) return null;
  const k = size / hit.sheet.cell;
  return `background-image:url("${hit.sheet.url}");background-size:${hit.sheet.w * k}px ${hit.sheet.h * k}px;background-position:${-hit.x * k}px ${-hit.y * k}px`;
}
