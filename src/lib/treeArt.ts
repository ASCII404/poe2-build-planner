// GGG's passive tree art (public/tree-art, from `npm run fetch-tree-art`):
// sprite sheets with JSON frame lists. Sheets are stored at half size
// (meta.scale 0.5), so one sheet pixel is two tree units.
import { ImageSource, Rectangle, Texture } from "pixi.js";
import type { TreeNode } from "./engine";
import { gameDataUrl } from "./gameData";

export interface Sprite {
  texture: Texture;
  /** Size in tree units. */
  w: number;
  h: number;
}

interface SheetJson {
  frames: Record<string, { frame: { x: number; y: number; w: number; h: number } }>;
  meta: { image: string; scale?: string | number };
}

const BASE = "/tree-art/";
// Small sheets, loaded up front. Class artwork is large, so it's loaded per class.
export const PASSIVE_SHEETS = ["skills", "skills-disabled", "frame", "line", "jewel", "group-background", "background"].map(
  (s) => BASE + s,
);

export class TreeArt {
  private sprites = new Map<string, Sprite>();
  private loading = new Map<string, Promise<boolean>>();

  /** `sheets`: URLs of sprite sheets without ".json" (each has a .json frame list and an image). */
  constructor(private sheets = PASSIVE_SHEETS) {}

  /** Loads the always-needed sheets. False when the art isn't there. */
  async init(): Promise<boolean> {
    const results = await Promise.all(this.sheets.map((s) => this.loadSheet(s)));
    return results.some(Boolean);
  }

  get(name: string): Sprite | undefined {
    return this.sprites.get(name);
  }

  /** Loads the sheet holding a class or ascendancy picture ("classWitch:Class1"). */
  async loadClassArt(art: string): Promise<Sprite | undefined> {
    const name = classArtSprite(art);
    const m = /^class(\w+):/.exec(name);
    if (!m) return undefined;
    await this.loadSheet(`${BASE}background-${m[1].toLowerCase()}`);
    return this.get(name);
  }

  private loadSheet(sheet: string): Promise<boolean> {
    let p = this.loading.get(sheet);
    if (!p) {
      p = this.fetchSheet(sheet).catch(() => false);
      this.loading.set(sheet, p);
    }
    return p;
  }

  private async fetchSheet(sheet: string): Promise<boolean> {
    const res = await fetch(`${sheet}.json`);
    if (!res.ok) return false;
    const json = (await res.json()) as SheetJson;
    const dir = sheet.slice(0, sheet.lastIndexOf("/") + 1);
    // Decoded here rather than with PixiJS's Assets.load, whose URL handling
    // turns the installed app's tauri://localhost/... into tauri://... on Linux.
    const imgRes = await fetch(`${dir}${json.meta.image}`);
    if (!imgRes.ok) return false;
    const bitmap = await createImageBitmap(await imgRes.blob());
    const image = { source: new ImageSource({ resource: bitmap }) };
    const unit = 1 / (Number(json.meta.scale) || 1);
    for (const [name, { frame }] of Object.entries(json.frames)) {
      const texture = new Texture({ source: image.source, frame: new Rectangle(frame.x, frame.y, frame.w, frame.h) });
      this.sprites.set(name, { texture, w: frame.w * unit, h: frame.h * unit });
    }
    return true;
  }
}

// PoB2 v0.26.0 names class pictures after GGG's sprite frames ("classRanger:Class1");
// its newer development trees use GGG's texture names instead ("ClassesDeadeye").
// The sheets in public/tree-art only know the frame names, so map the new ones.
const CLASS_ART: Record<string, string> = {
  Infernalist: "classWitch:Class1",
  "Blood Mage": "classWitch:Class2",
  Lich: "classWitch:Class3",
  "Abyssal Lich": "classWitch:Class4",
  Deadeye: "classRanger:Class1",
  Pathfinder: "classRanger:Class3",
  "Master at Arms": "classDuelist:Class1",
  Knight: "classDuelist:Class2",
  Assassin: "classShadow:Class1",
  Infiltrator: "classShadow:Class2",
  Titan: "classWarrior:Class1",
  Warbringer: "classWarrior:Class2",
  "Smith of Kitava": "classWarrior:Class3",
  Stormweaver: "classSorceress:Class1",
  Chronomancer: "classSorceress:Class2",
  "Disciple of Varashta": "classSorceress:Class3",
  Amazon: "classHuntress:Class1",
  "Spirit Walker": "classHuntress:Class2",
  Ritualist: "classHuntress:Class3",
  Tactician: "classMercenary:Class1",
  Witchhunter: "classMercenary:Class2",
  "Gemling Legionnaire": "classMercenary:Class3",
  "Martial Artist": "classMonk:Class1",
  Invoker: "classMonk:Class2",
  "Acolyte of Chayula": "classMonk:Class3",
  Oracle: "classDruid:Class1",
  Shaman: "classDruid:Class2",
};
const BASE_CLASSES = ["Witch", "Ranger", "Duelist", "Shadow", "Warrior", "Sorceress", "Huntress", "Mercenary", "Monk", "Druid"];

/** The sprite frame of a class or ascendancy picture, whichever way the engine names it. */
export function classArtSprite(art: string): string {
  const m = /^Classes(.+)$/.exec(art);
  if (!m) return art;
  const name = m[1];
  if (BASE_CLASSES.includes(name)) return `class${name}:Class0`;
  return CLASS_ART[name] ?? art;
}

export type NodeState = "normal" | "path" | "alloc";

/** The frame drawn around a node, as named in frame.json. */
export function frameName(n: TreeNode, state: NodeState): string | undefined {
  const pick = (normal: string, path: string, alloc: string) =>
    `frame:${state === "alloc" ? alloc : state === "path" ? path : normal}`;
  if (n.type === "ClassStart") return undefined;
  if (n.type === "AscendClassStart") return "frame:AscendancyStartNode";
  if (n.ascendancy) {
    return n.type === "Notable"
      ? pick("AscendancyFrameNotableUnallocated", "AscendancyFrameNotableCanAllocate", "AscendancyFrameNotableAllocated")
      : pick("AscendancyFrameNormalUnallocated", "AscendancyFrameNormalCanAllocate", "AscendancyFrameNormalAllocated");
  }
  switch (n.type) {
    case "Keystone":
      return pick("KeystoneFrameUnallocated", "KeystoneFrameCanAllocate", "KeystoneFrameAllocated");
    case "Notable":
      return pick("NotableFrameUnallocated", "NotableFrameCanAllocate", "NotableFrameAllocated");
    case "Socket":
      return pick("JewelFrameUnallocated", "JewelFrameCanAllocate", "JewelFrameAllocated");
    default:
      return pick("PSSkillFrame", "PSSkillFrameHighlighted", "PSSkillFrameActive");
  }
}

/**
 * The node's icon in skills.json (allocated) or skills-disabled.json (not
 * allocated). Returns candidates in order; the first one the art has wins.
 */
export function iconNames(n: TreeNode, active: boolean): string[] {
  if (!n.icon || n.type === "ClassStart" || n.type === "AscendClassStart" || n.type === "Socket") return [];
  const kind = n.type === "Keystone" ? "keystone" : n.type === "Notable" ? "notable" : "normal";
  const icon = n.icon.replace(/\.dds$/i, ".png");
  const on = `${kind}Active:${icon}`;
  const off = `${kind}Inactive:${icon}`;
  return active ? [on] : [off, on];
}

/** Frames and icons of the Atlas tree (public/atlas, from scripts/convert-atlas.py). */
export function atlasFrameName(n: TreeNode, state: NodeState): string | undefined {
  return `atlasFrame:${n.type}:${n.type === "AtlasStart" ? "normal" : state}`;
}

export function atlasIconNames(n: TreeNode, active: boolean): string[] {
  if (!n.icon || n.type === "AtlasStart") return [];
  return active ? [`atlasActive:${n.icon}`] : [`atlasInactive:${n.icon}`, `atlasActive:${n.icon}`];
}

export const atlasSheets = () => [
  gameDataUrl("atlas/atlas-skills"),
  gameDataUrl("atlas/atlas-skills-disabled"),
  gameDataUrl("atlas/atlas-frame"),
  BASE + "background",
];
