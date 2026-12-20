import { gameDataUrl } from "./gameData";

// The game's inventory panel pictures (inventory-art/, from the player's own
// install). Without them the Build overview draws its own slots instead.

const state = $state<{ files: Record<string, { w: number; h: number }> | null }>({ files: null });
let loading: Promise<void> | null = null;

export function loadInventoryArt(): Promise<void> {
  loading ??= (async () => {
    try {
      const res = await fetch(gameDataUrl("inventory-art/inventory.json"));
      // Packaged builds answer unknown paths with index.html, so check the body.
      const text = res.ok ? await res.text() : "";
      if (!text.trimStart().startsWith("{")) return;
      const files = JSON.parse(text);
      if (files.panel) state.files = files;
    } catch {
      // No inventory art.
    }
  })();
  return loading;
}

/** URL of an inventory picture ("panel", "flask-life"...), or null when it wasn't imported. */
export function inventoryPicture(name: string): string | null {
  return state.files?.[name] ? gameDataUrl(`inventory-art/${name}.webp`) : null;
}

export const hasInventoryArt = () => state.files !== null;
