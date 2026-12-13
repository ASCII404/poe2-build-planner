// "Your builds": builds saved in the app (src-tauri/src/library.rs). Each one
// records the game version (Path of Building's passive tree version, "1_0" =
// PoE2 1.0) and the planner version it was saved with.
import { invoke } from "@tauri-apps/api/core";

export interface SavedBuildInfo {
  id: string;
  name: string;
  game_version?: string | null;
  planner_version?: string | null;
  pob_version?: string | null;
  class?: string | null;
  ascendancy?: string | null;
  level?: number | null;
  main_skill?: string | null;
  created_at: number;
  updated_at: number;
}

export interface SavedBuild extends SavedBuildInfo {
  pob_code: string;
  plan_json?: string | null;
  atlas?: number[] | null;
}

export interface SaveRequest {
  id?: string | null;
  name: string;
  pob_code: string;
  plan_json?: string | null;
  atlas?: number[] | null;
  game_version?: string | null;
  pob_version?: string | null;
  class?: string | null;
  ascendancy?: string | null;
  level?: number | null;
  main_skill?: string | null;
}

export const listSavedBuilds = () => invoke<SavedBuildInfo[]>("list_saved_builds");
export const saveToLibrary = (build: SaveRequest) => invoke<SavedBuildInfo>("save_to_library", { build });
export const loadSavedBuild = (id: string) => invoke<SavedBuild>("load_saved_build", { id });
export const renameSavedBuild = (id: string, name: string) => invoke<SavedBuildInfo>("rename_saved_build", { id, name });
export const deleteSavedBuild = (id: string) => invoke<void>("delete_saved_build", { id });

/** "1_0" -> "1.0" (PoB writes tree versions with underscores). */
export function formatGameVersion(v?: string | null): string {
  return v ? v.replace(/_/g, ".") : "unknown";
}

function parts(v: string): number[] {
  return v.split(/[._]/).map((p) => parseInt(p, 10) || 0);
}

/** Negative when a is older than b, 0 when the same, positive when newer. */
export function compareVersions(a: string, b: string): number {
  const x = parts(a);
  const y = parts(b);
  for (let i = 0; i < Math.max(x.length, y.length); i++) {
    const d = (x[i] ?? 0) - (y[i] ?? 0);
    if (d) return d;
  }
  return 0;
}

/** Whether a build was made for an older game version than the current one. */
export function isOlderGame(build: Pick<SavedBuildInfo, "game_version">, current?: string | null): boolean {
  if (!build.game_version || !current) return false;
  return compareVersions(build.game_version, current) < 0;
}

/** Short "Witch · Infernalist · level 90" line. */
export function describeSaved(b: SavedBuildInfo): string {
  return [b.ascendancy ?? b.class, b.level ? `level ${b.level}` : null, b.main_skill].filter(Boolean).join(" · ");
}
