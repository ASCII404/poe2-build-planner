// Typed wrappers around the desktop app's commands (src-tauri/src/lib.rs).
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type EngineStatus =
  | { state: "starting" }
  | { state: "ready"; pob_version: string }
  | { state: "failed"; error: string };

export interface BuildSummary {
  name?: string | null;
  class?: string | null;
  ascendancy?: string | null;
  level?: number | null;
  tree_version?: string | null;
  main_skill?: string | null;
}

export interface SidebarLine {
  label?: string;
  value?: string;
  separator?: boolean;
}

export interface CalcResult {
  build: BuildSummary;
  stats: Record<string, number>;
  sidebar: SidebarLine[];
}

export const engineStatus = () => invoke<EngineStatus>("engine_status");
export const restartEngine = () => invoke<void>("restart_engine");
export const loadPobCode = (code: string) => invoke<CalcResult>("load_pob_code", { code });
export const exportPobCode = () => invoke<string>("export_pob_code");

export const onEngineStatus = (cb: (s: EngineStatus) => void): Promise<UnlistenFn> =>
  listen<EngineStatus>("engine-status", (e) => cb(e.payload));
