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

// ---------------------------------------------------------------------------
// Build editor (engine/lua/bridge_editor.lua)
// ---------------------------------------------------------------------------

export interface TreeNode {
  id: number;
  x: number;
  y: number;
  name?: string;
  type: "Normal" | "Notable" | "Keystone" | "Socket" | "ClassStart" | "AscendClassStart" | string;
  stats: string[];
  ascendancy?: string;
  group?: number;
  orbit?: number;
  attribute?: boolean;
  /** Game art path of the node's icon, e.g. "Art/2DArt/SkillIcons/passives/Harrier.png". */
  icon?: string;
  options?: string[];
  links: number[];
}

export interface TreeClass {
  id: number;
  name: string;
  start_node: number;
  /** Sprite name of the class artwork drawn in the tree's centre, e.g. "classWitch:Class0". */
  art?: string;
  ascendancies: { id: number; name: string; start_node?: number; art?: string; art_x?: number; art_y?: number }[];
}

export interface TreeData {
  tree_version: string;
  nodes: TreeNode[];
  groups: Record<string, { x: number; y: number }>;
  orbit_radii: number[];
  classes: TreeClass[];
}

export interface Gem {
  name: string;
  level: number;
  quality: number;
  enabled: boolean;
  support?: boolean;
  /** 1 strength (red), 2 dexterity (green), 3 intelligence (blue). */
  color?: number;
  icon?: string;
  error?: string;
}

export interface SkillGroup {
  index?: number;
  label?: string;
  enabled: boolean;
  source?: boolean;
  display?: string;
  gems: Gem[];
}

export interface ItemInfo {
  id: number;
  name: string;
  base: string;
  rarity: string;
  lines: { text: string; kind: string }[];
  raw: string;
}

export interface EditorState {
  level: number;
  tree: {
    class_id: number;
    class: string;
    ascendancy_id?: number;
    ascendancy?: string;
    allocated: number[];
    attributes: Record<string, string> | [];
    points: { used: number; max?: number; ascendancy_used: number; ascendancy_max: number };
  };
  skills: { groups: SkillGroup[]; main_group: number };
  items: { slots: { slot: string; item?: ItemInfo }[] };
}

export interface EditorResult extends CalcResult {
  editor: EditorState;
}

export interface NodePreview {
  id: number;
  name?: string;
  type: string;
  stats: string[];
  allocated: boolean;
  reachable: boolean;
  path: number[];
  changes: string[];
}

export interface GemInfo {
  id: string;
  name: string;
  support: boolean;
  tags?: string;
  type?: string;
  max_level?: number;
  color?: number;
  icon?: string;
  level_req?: number;
  description?: string;
}

/** What one equipped item does for the build (Build overview). */
export interface ItemImpact {
  slot: string;
  name: string;
  defences?: { armour?: number; evasion?: number; energy_shield?: number; ward?: number };
  /** PoB's comparison lines: the build with the item against without it. */
  changes: string[];
  /** Raw stat changes the item makes (with minus without). */
  deltas: Record<string, number>;
  /** Allocated passives that boost this item. */
  tree: { id: number; name: string; type: string; lines: string[] }[];
}

/** One entry of the full item list: a unique or a plain base type. */
export interface EquipArgs {
  text?: string;
  unique?: string;
  base_id?: string;
  slot?: string;
}

export interface ItemChoice {
  kind: "unique" | "base";
  name: string;
  base?: string;
  type?: string;
  level?: number;
  /** Uniques: the name to equip by. */
  unique?: string;
  /** Base types: the id to equip by. */
  base_id?: string;
  implicit?: string;
}

export interface UniqueInfo {
  name: string;
  base: string;
  type?: string;
  slot?: string;
}

export interface BuildPlan {
  name: string;
  author?: string;
  link?: string;
  description?: string;
  level: number;
  steps_taken: number;
  stages: { from: number; to: number }[];
  steps: { step: number; node: number; name: string; note?: string }[];
  items: { slot?: string; unique?: string; note?: string }[];
  unresolved: string[];
}

export interface ImportResult extends EditorResult {
  plan: BuildPlan;
}

export interface SavedBuildFile {
  path: string;
  file_name: string;
}

/** Writes the current build into Documents/My Games/Path of Exile 2/BuildPlanner. */
export const saveBuildFile = (name?: string) => invoke<SavedBuildFile>("save_build_file", { name });

const call = <T>(cmd: string, args: Record<string, unknown> = {}) => invoke<T>("engine_call", { cmd, args });

export const editor = {
  getTree: () => call<TreeData>("get_tree"),
  getState: () => call<EditorResult>("get_state"),
  newBuild: () => call<EditorResult>("new_build"),
  setLevel: (level: number) => call<EditorResult>("set_level", { level }),
  setClass: (class_id: number) => call<EditorResult>("set_class", { class_id }),
  setAscendancy: (ascendancy_id: number) => call<EditorResult>("set_ascendancy", { ascendancy_id }),
  toggleNode: (node: number) => call<EditorResult>("toggle_node", { node }),
  setAttribute: (node: number, index: number) => call<EditorResult>("set_attribute", { node, index }),
  resetTree: () => call<EditorResult>("reset_tree"),
  previewNode: (node: number) => call<NodePreview>("preview_node", { node }),
  listGems: () => call<{ gems: GemInfo[] }>("list_gems"),
  supportFit: (group: number) => call<{ names: string[] }>("support_fit", { group }),
  itemImpact: () => call<{ items: ItemImpact[] }>("item_impact"),
  setSkills: (groups: SkillGroup[], main_group: number) => call<EditorResult>("set_skills", { groups, main_group }),
  equipItem: (args: EquipArgs) => call<EditorResult>("equip_item", { ...args }),
  searchItems: (query: string, slot?: string, kind?: "unique" | "base") =>
    call<{ items: ItemChoice[]; total: number }>("search_items", { query, slot, kind, limit: 300 }),
  unequipItem: (slot: string) => call<EditorResult>("unequip_item", { slot }),
  importBuildFile: (json: string, level?: number, steps?: number) =>
    call<ImportResult>("import_build_file", { json, level, steps }),
  searchUniques: (query: string, slot?: string) =>
    call<{ items: UniqueInfo[] }>("search_uniques", { query, slot, limit: 40 }),
};
