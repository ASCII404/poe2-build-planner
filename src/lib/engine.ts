// Typed wrappers around the desktop app's commands (src-tauri/src/lib.rs).
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

/** Which Path of Building 2 the engine runs (engine/pob2.json). */
export type EngineChannel = "stable" | "beta";

export type EngineStatus =
  | { state: "starting" }
  | { state: "ready"; pob_version: string; game_version?: string | null; channel?: EngineChannel; note?: string }
  | { state: "failed"; error: string; channel?: EngineChannel };

export interface ChannelInfo {
  id: EngineChannel;
  label: string;
  tag: string;
  version: string;
  note: string;
  /** Its PoB2 is on disk (bundled, or downloaded by `npm run fetch-pob2`). */
  available: boolean;
  active: boolean;
}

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
  /** Set when PoB can explain the line: pass it to statBreakdown. */
  line?: number;
  /** PoB's breakdown key for the line (usually its output name, e.g. "Life"). */
  stat?: string;
}

/** One block of PoB's explanation of a stat: calculation lines or a table of modifiers. */
export type BreakdownSection =
  | { kind: "text"; title?: string; lines: string[] }
  | { kind: "table"; title?: string; label?: string; footer?: string; columns: string[]; rows: string[][] };

export interface StatBreakdown {
  label?: string;
  sections: BreakdownSection[];
}

export interface CalcResult {
  build: BuildSummary;
  stats: Record<string, number>;
  sidebar: SidebarLine[];
}

export const engineStatus = () => invoke<EngineStatus>("engine_status");
export const restartEngine = () => invoke<void>("restart_engine");
export const engineChannels = () => invoke<ChannelInfo[]>("engine_channels");
/** Restarts the engine on the other PoB2; the build is carried over. */
export const setEngineChannel = (channel: EngineChannel) => invoke<void>("set_engine_channel", { channel });
export const loadPobCode = (code: string) => invoke<CalcResult>("load_pob_code", { code });
export const exportPobCode = () => invoke<string>("export_pob_code");

export const onEngineStatus = (cb: (s: EngineStatus) => void): Promise<UnlistenFn> =>
  listen<EngineStatus>("engine-status", (e) => cb(e.payload));

// ---------------------------------------------------------------------------
// Build editor (engine/lua/bridge_editor.lua)
// ---------------------------------------------------------------------------

/** How a line of text counts in the stats (see engine/lua/pob_extensions.lua):
 * "unsupported" PoB leaves it out, "extension" our own rules count it,
 * "info" it changes nothing that is calculated. */
export type LineStatus = "unsupported" | "extension" | "info";

/** A line of an item's text. */
export interface ItemLine {
  text: string;
  kind: string;
  /** PoB couldn't read it, so it isn't in the stats. */
  unsupported?: boolean;
  /** Read by our own rules instead of PoB. */
  extension?: "extension" | "info";
}

export interface TreeNode {
  id: number;
  x: number;
  y: number;
  name?: string;
  type: "Normal" | "Notable" | "Keystone" | "Socket" | "ClassStart" | "AscendClassStart" | string;
  stats: string[];
  /** Per line of stats, when any line isn't plainly read by PoB; false = read by PoB. */
  stat_status?: (LineStatus | false)[];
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
  /** PoB's gem id; picks the gem where several share a name (Parry, Shred). */
  id?: string;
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
  /** Counted in the build's combined damage (PoB's "Include in Full DPS"). */
  full_dps?: boolean;
  gems: Gem[];
}

export interface ItemInfo {
  id: number;
  name: string;
  base: string;
  rarity: string;
  lines: ItemLine[];
  raw: string;
  /** Set for items made in the crafter, so they can be edited again. */
  craft?: CraftSpec;
}

/** PoB's gem tooltip for one gem, and what it changes in the build. */
export interface GemDetails {
  name: string;
  type?: string;
  tags?: string;
  support: boolean;
  level: number;
  max_level?: number;
  /** kind: description, info, stat, title, muted, unsupported, warning, separator. */
  lines: { text?: string; kind: string }[];
  /** Gems in the build: the build with the gem compared to without it. */
  changes?: string[];
  deltas?: Record<string, number>;
  enabled?: boolean;
}

/** One mod tier from PoB's mod pool (tier 1 is the best). */
export interface ModTier {
  mod_id: string;
  tier: number;
  affix: string;
  level: number;
  lines: string[];
}

/** A family of mods with the same stats, as one crafting choice. */
export interface ModSeries {
  key: string;
  label: string;
  group?: string;
  tags?: string[];
  tiers: ModTier[];
}

export interface CraftOptions {
  base: string;
  base_id: string;
  type: string;
  implicit?: string;
  /** Flasks and charms: magic only (one prefix, one suffix). */
  magic_only?: boolean;
  max_prefixes: number;
  max_suffixes: number;
  prefixes: ModSeries[];
  suffixes: ModSeries[];
}

export interface CraftAffix {
  mod_id: string;
  /** Where the roll sits in the tier's range, 0 (lowest) to 1 (highest). */
  range: number;
}

export interface CraftSpec {
  base_id: string;
  rarity: "MAGIC" | "RARE";
  title?: string;
  item_level?: number;
  quality?: number;
  prefixes: CraftAffix[];
  suffixes: CraftAffix[];
}

export interface CraftPreview {
  name: string;
  text: string;
  lines: ItemLine[];
  level_req?: number;
  invalid?: string;
  /** The crafted item compared to what the slot holds now. */
  changes?: string[];
  deltas?: Record<string, number>;
  /** What each mod adds on its own (the item with it against without it). */
  mods: { kind: "prefixes" | "suffixes"; index: number; mod_id: string; changes?: string[]; deltas?: Record<string, number> }[];
}

/** One of PoB's config options (the Quest Rewards section for now). */
export interface ConfigOption {
  var: string;
  label: string;
  type: string;
  tooltip?: string;
  value: boolean | string | number;
  list?: { label: string; value: string }[];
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
  items: {
    /** locked: a slot only some builds get (third weapon set, third ring, Prospero's Coins) that this build hasn't unlocked. */
    slots: { slot: string; item?: ItemInfo; locked?: boolean }[];
    /** How many charm slots the build has (0-3, from the belt). */
    charm_slots?: number;
  };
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

/** One gear slot of a .build file: its note, and what the import equipped. */
export interface PlanItem {
  slot?: string;
  unique?: string;
  note?: string;
  /** "unique": the named unique; "recommended": a craft from the note's base and stat priorities. */
  kind?: "unique" | "recommended";
  /** The planner slot it went into. */
  equipped?: string;
  base?: string;
  /** Stat priorities added as mods, and ones the base can't roll (or trade filters). */
  matched?: string[];
  missed?: string[];
  problem?: string;
}

export interface BuildPlan {
  name: string;
  author?: string;
  link?: string;
  description?: string;
  level: number;
  steps_taken: number;
  stages: { from: number; to: number }[];
  /** The campaign's level ranges (Act 1, ..., Interludes, Endgame), from PoB's quest data. */
  acts?: { name: string; from: number; to: number }[];
  /** quest: a quest reward that gives a passive point (no tree node). */
  /** ascendancy: an ascendancy passive; weapon_set: taken for that weapon set only. */
  /** other_stage: the guide takes this passive at other levels only, so it isn't allocated now. */
  steps: {
    step: number;
    node?: number;
    name: string;
    note?: string;
    quest?: boolean;
    keystone?: boolean;
    notable?: boolean;
    ascendancy?: boolean;
    weapon_set?: number;
    other_stage?: boolean;
    /** A snapshot's passive that couldn't be allocated on PoB's tree. */
    unreached?: boolean;
  }[];
  /** The character level the loaded passives work out to. */
  character_level?: number;
  items: PlanItem[];
  unresolved: string[];
  /**
   * The file is a picture of one character (poe.ninja exports these): every
   * passive, in no particular order, with no level ranges or step notes.
   */
  snapshot?: boolean;
}

export interface ImportResult extends EditorResult {
  plan: BuildPlan;
}

export interface SavedBuildFile {
  path: string;
  file_name: string;
  /** The game's BuildPlanner folder. */
  folder: string;
  /** A file with that name was already there and was replaced. */
  replaced: boolean;
}

/** Writes the current build into Documents/My Games/Path of Exile 2/BuildPlanner. */
export const saveBuildFile = (name?: string) => invoke<SavedBuildFile>("save_build_file", { name });
/** Where Build Planner files are saved, and whether the game's folder was found. */
export interface BuildFolderInfo {
  path?: string;
  source?: "custom" | "documents" | "steam";
  found: boolean;
  looked_in: string[];
}
export const buildFolderInfo = () => invoke<BuildFolderInfo>("build_folder_info");
/** Remembers a picked folder (the game's folder or its BuildPlanner folder); no path finds it again. */
export const setBuildFolder = (path: string | null) => invoke<BuildFolderInfo>("set_build_folder", { path });
/** Opens the game's BuildPlanner folder in the file manager. */
export const openBuildFolder = () => invoke<void>("open_build_folder");

/** A filter in the game's folder, or one followed on the website (OnlineFilters/…). */
export interface FilterFile {
  name: string;
  label: string;
  online: boolean;
  size: number;
  modified: number;
  /** Made by this app. */
  ours: boolean;
}
export interface FilterFolder {
  folder?: string;
  found: boolean;
  files: FilterFile[];
  error?: string;
}
export interface WrittenFilter {
  name: string;
  path: string;
  folder: string;
  replaced: boolean;
}
/** The game's item filter folder and the filters in it. */
export const filterFolder = () => invoke<FilterFolder>("filter_folder");
export const readFilter = (name: string) => invoke<string>("read_filter", { name });
/** Writes a filter into the game's folder (never over a file this app didn't make). */
export const saveFilter = (name: string, text: string) => invoke<WrittenFilter>("save_filter", { name, text });
export const openFilterFolder = () => invoke<void>("open_filter_folder");

const call = <T>(cmd: string, args: Record<string, unknown> = {}) => invoke<T>("engine_call", { cmd, args });

/** One skill group calculated as the main skill, with the rest of the build as it is. */
export interface SkillDamage {
  group: number;
  name: string;
  icon?: string;
  color?: number;
  /** The skill part PoB calculated, for skills with several (e.g. "Explosion"). */
  part?: string;
  main?: boolean;
  full_dps?: boolean;
  kind?: "attack" | "spell";
  /** PoB output: TotalDPS, AverageHit, Speed, CritChance, TotalDot, ManaCost, … */
  stats: Record<string, number>;
  /** For minion skills: the minion's name and its own output. */
  minion?: string;
  minion_stats?: Record<string, number>;
}

export interface SkillDamageResult {
  skills: SkillDamage[];
  /** PoB's Full DPS: the groups marked for it added together (0 if none are). */
  full_dps: number;
  full_dps_skills: { name: string; dps: number; count: number; part?: string }[];
}

export const editor = {
  getTree: () => call<TreeData>("get_tree"),
  getState: () => call<EditorResult>("get_state"),
  newBuild: () => call<EditorResult>("new_build"),
  setClass: (class_id: number) => call<EditorResult>("set_class", { class_id }),
  setAscendancy: (ascendancy_id: number) => call<EditorResult>("set_ascendancy", { ascendancy_id }),
  toggleNode: (node: number) => call<EditorResult>("toggle_node", { node }),
  setAttribute: (node: number, index: number) => call<EditorResult>("set_attribute", { node, index }),
  resetTree: () => call<EditorResult>("reset_tree"),
  previewNode: (node: number) => call<NodePreview>("preview_node", { node }),
  listGems: () => call<{ gems: GemInfo[] }>("list_gems"),
  supportFit: (group: number) => call<{ names: string[] }>("support_fit", { group }),
  itemImpact: () => call<{ items: ItemImpact[] }>("item_impact"),
  /** The build's gear bases and every base of the same kind, for the item filter. */
  filterInfo: () => call<{ items: import("./itemFilter").FilterGear[] }>("filter_info"),
  /** Where a stat comes from: a sidebar line, a stat key ("Life"), or "dps" for the main skill's damage. */
  statBreakdown: (q: { line?: number; stat?: string; key?: string }) => call<StatBreakdown>("stat_breakdown", q),
  skillDamage: () => call<SkillDamageResult>("skill_damage"),
  setFullDps: (group: number, on: boolean) => call<EditorResult>("set_full_dps", { group, on }),
  setSkills: (groups: SkillGroup[], main_group: number) => call<EditorResult>("set_skills", { groups, main_group }),
  equipItem: (args: EquipArgs) => call<EditorResult>("equip_item", { ...args }),
  searchItems: (query: string, slot?: string, kind?: "unique" | "base") =>
    call<{ items: ItemChoice[]; total: number }>("search_items", { query, slot, kind, limit: 300 }),
  gemDetails: (args: { group: number; gem: number } | { name: string; level?: number }) =>
    call<GemDetails>("gem_details", { ...args }),
  craftOptions: (base_id: string) => call<CraftOptions>("craft_options", { base_id }),
  craftPreview: (craft: CraftSpec, slot?: string) => call<CraftPreview>("craft_preview", { craft, slot }),
  configOptions: (section?: string) =>
    call<{ section: string; options: ConfigOption[]; quest_passives?: boolean }>("config_options", { section }),
  setConfig: (values: Record<string, boolean | string | number>) => call<EditorResult>("set_config", { values }),
  unequipItem: (slot: string) => call<EditorResult>("unequip_item", { slot }),
  importBuildFile: (json: string, level?: number, steps?: number) =>
    call<ImportResult>("import_build_file", { json, level, steps }),
  searchUniques: (query: string, slot?: string) =>
    call<{ items: UniqueInfo[] }>("search_uniques", { query, slot, limit: 40 }),
};
