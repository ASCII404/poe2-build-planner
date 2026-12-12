import { gameDataUrl } from "./gameData";

// Item pictures from public/item-art (made by scripts/convert-item-art.py
// from the player's own game files). Uniques are found by name, everything
// else by base type.

interface Sheet {
  url: string;
  w: number;
  h: number;
  icons: Record<string, [number, number, number, number]>;
  bases: Record<string, string>;
  uniques: Record<string, string>;
}

const state = $state<{ sheet: Sheet | null }>({ sheet: null });
let loading: Promise<void> | null = null;

export function loadItemArt(): Promise<void> {
  loading ??= (async () => {
    try {
      const res = await fetch(gameDataUrl("item-art/items.json"));
      if (!res.ok) return;
      const data = await res.json();
      const img = new Image();
      img.src = gameDataUrl("item-art/items.webp");
      await img.decode();
      state.sheet = { url: img.src, w: img.naturalWidth, h: img.naturalHeight, icons: data.icons, bases: data.bases ?? {}, uniques: data.uniques ?? {} };
    } catch {
      // No item art: items show as text only.
    }
  })();
  return loading;
}

export interface ItemPicture {
  style: string;
  width: number;
  height: number;
}

/** CSS for the item's picture, scaled to fit inside maxW x maxH, or null. */
export function itemPicture(
  item: { name?: string; base?: string; rarity?: string } | undefined,
  maxW: number,
  maxH: number,
): ItemPicture | null {
  const sheet = state.sheet;
  if (!sheet || !item) return null;
  const unique = item.rarity === "UNIQUE" || item.rarity === "RELIC";
  const path = (unique && item.name && sheet.uniques[item.name]) || (item.base && sheet.bases[item.base]);
  const box = path ? sheet.icons[path] : undefined;
  if (!box) return null;
  const [x, y, w, h] = box;
  const k = Math.min(maxW / w, maxH / h, 1.6);
  return {
    width: Math.round(w * k),
    height: Math.round(h * k),
    style: `background-image:url("${sheet.url}");background-size:${sheet.w * k}px ${sheet.h * k}px;background-position:${-x * k}px ${-y * k}px`,
  };
}
