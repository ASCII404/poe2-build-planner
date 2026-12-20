// Game data imported from the player's own Path of Exile 2 install (item and
// support gem pictures, the Atlas tree, keyword explanations). The app keeps
// it in its data folder and serves it as gamedata://localhost/... (Windows:
// http://gamedata.localhost/...). Without an import, the same files come from
// the app's own folder when it has them (a source checkout).
import { invoke } from "@tauri-apps/api/core";

export interface GameDataSummary {
  gems: number;
  bases: number;
  uniques: number;
  keywords: number;
  atlas_nodes: number;
  /** Inventory panel pictures (missing in imports made before the app read them). */
  inventory?: number;
  problems: string[];
}

export interface GameDataStatus {
  imported: boolean;
  game_dir: string | null;
  summary: GameDataSummary | null;
  imported_at: number | null;
  /** The game was patched since the import: the app imports again by itself. */
  stale: boolean;
}

let base = "/";
let status: GameDataStatus | null = null;

/** URL of a game data file such as "item-art/items.json". */
export const gameDataUrl = (path: string) => base + path;

/** Asks the app once, before the UI loads any game data. */
export async function initGameData(): Promise<GameDataStatus | null> {
  try {
    status = await invoke<GameDataStatus>("game_data_status");
    if (status.imported) {
      base = navigator.userAgent.includes("Windows") ? "http://gamedata.localhost/" : "gamedata://localhost/";
    }
  } catch {
    status = null; // not running in the app (tests, plain browser)
  }
  return status;
}

export const gameDataStatus = () => status;
export const refreshGameDataStatus = () => invoke<GameDataStatus>("game_data_status");
export const importGameData = (gameDir: string) => invoke<GameDataSummary>("import_game_data", { gameDir });

/** Whether the app's own folder has game data (a source checkout does). */
export async function hasBundledGameData(): Promise<boolean> {
  try {
    // Packaged builds answer unknown paths with index.html (status 200, and a
    // content type taken from the path), so look at the body of a tiny file.
    const res = await fetch("/atlas/atlas-frame.json");
    return res.ok && (await res.text()).trimStart().startsWith("{");
  } catch {
    return false;
  }
}
