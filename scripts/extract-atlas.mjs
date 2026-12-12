#!/usr/bin/env node
// Copies the Atlas passive tree data out of YOUR OWN Path of Exile 2 install,
// so the planner can show the Atlas tree. GGG publishes no Atlas export for
// PoE2 (https://www.pathofexile.com/developer/docs/data lists the passive
// tree only), so this is the only source.
//
// It only READS the game's files (Bundles2 folder), the same way Path of
// Building gets its data. It never changes the game, never touches the
// running client, and needs no network except to download the table layout
// (dat-schema) from GitHub.
//
// Usage (in VS Code's terminal, from the repo folder):
//   npm run extract-atlas -- "C:\Program Files (x86)\Steam\steamapps\common\Path of Exile 2"
//   npm run extract-atlas -- "C:\Program Files (x86)\Grinding Gear Games\Path of Exile 2"
//
// Output: atlas-export/ (raw tables as JSON, the tree layout files, icons and
// frame art as the game stores them). Zip that folder and send it over; the
// converter that turns it into the app's Atlas tree lives next to this file.
import { existsSync } from "node:fs";
import * as fs from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  FileLoader,
  decompressSliceInBundle,
  decompressedBundleSize,
  getDirContent,
  getRootDirs,
  readIndexBundle,
} from "pathofexile-dat/bundles.js";
import { getHeaderLength, readColumn, readDatFile } from "pathofexile-dat/dat.js";
import { parseSpriteIndex } from "pathofexile-dat/sprites.js";

const SCHEMA_URL = "https://github.com/poe-tool-dev/dat-schema/releases/download/latest/schema.min.json";
const POE2 = 2; // ValidFor.PoE2 in dat-schema
const TABLE_DIR = "Data/Balance"; // PoE2 English tables

const TABLES = [
  "PassiveSkillTrees",
  "PassiveSkills",
  "Stats",
  "AtlasPassiveSkillSubTrees",
  "AtlasPassiveGrantedSkillsFromSubTreePoints",
  "PassiveSkillTreeUIArt",
  "PassiveSkillTreeNodeFrameArt",
  "PassiveSkillTreeConnectionArt",
  "PassiveSkillMasteryGroups",
  "PassiveSkillTypes",
];

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const outDir = join(root, "atlas-export");

const gameDir = process.argv[2];
if (!gameDir) {
  console.error('Give the Path of Exile 2 folder, for example:\n  npm run extract-atlas -- "C:\\Program Files (x86)\\Grinding Gear Games\\Path of Exile 2"');
  process.exit(1);
}
const bundlesDir = join(gameDir, "Bundles2");
if (!existsSync(join(bundlesDir, "_.index.bin"))) {
  console.error(`No Bundles2/_.index.bin in "${gameDir}". Pick the folder that contains PathOfExile.exe and Bundles2.`);
  process.exit(1);
}

// --- Reading the game's bundles (read-only) ---------------------------------

const bundleCache = new Map();
const bundleLoader = {
  async fetchFile(name) {
    let bin = bundleCache.get(name);
    if (!bin) {
      bin = new Uint8Array(await fs.readFile(join(bundlesDir, name)));
      if (bundleCache.size > 20) bundleCache.clear();
      bundleCache.set(name, bin);
    }
    return bin;
  },
  clearBundleCache() {
    bundleCache.clear();
  },
};

console.log("Reading the game's file index...");
const loader = await FileLoader.create(bundleLoader);
const indexBin = await bundleLoader.fetchFile("_.index.bin");
const indexBundle = new Uint8Array(decompressedBundleSize(indexBin));
decompressSliceInBundle(indexBin, 0, indexBundle);
const index = readIndexBundle(indexBundle);
const pathReps = new Uint8Array(decompressedBundleSize(index.pathRepsBundle));
decompressSliceInBundle(index.pathRepsBundle, 0, pathReps);

function listDir(dir, recursive, match, out = []) {
  let content;
  try {
    content = getDirContent(dir, pathReps, index.dirsInfo);
  } catch {
    return out;
  }
  for (const f of content.files) if (match(f)) out.push(f);
  if (recursive) for (const d of content.dirs) listDir(d, true, match, out);
  return out;
}

const written = [];
async function save(gamePath, bytes) {
  const file = join(outDir, "files", ...gamePath.split("/"));
  await fs.mkdir(dirname(file), { recursive: true });
  await fs.writeFile(file, bytes);
  written.push(gamePath);
}

async function copyFile(gamePath) {
  if (!gamePath || written.includes(gamePath)) return true;
  const bytes = await loader.tryGetFileContents(gamePath);
  if (!bytes) return false;
  await save(gamePath, bytes);
  return true;
}

// --- Tables ---------------------------------------------------------------

console.log("Downloading the table layout (dat-schema) from GitHub...");
const schema = await (await fetch(SCHEMA_URL, { headers: { "User-Agent": "poe2-build-planner-extract-atlas" } })).json();

function headersFor(name, datFile) {
  const found = schema.tables.filter((t) => t.name === name);
  const sch = found.find((t) => t.validFor & POE2) ?? found[0];
  if (!sch) throw new Error(`dat-schema has no table "${name}"`);
  const headers = [];
  let offset = 0;
  for (const c of sch.columns) {
    const t = c.type;
    const header = {
      name: c.name || "",
      offset,
      type: {
        array: c.array,
        interval: c.interval,
        integer:
          t === "u16" ? { unsigned: true, size: 2 }
          : t === "u32" ? { unsigned: true, size: 4 }
          : t === "i16" ? { unsigned: false, size: 2 }
          : t === "i32" ? { unsigned: false, size: 4 }
          : t === "enumrow" ? { unsigned: false, size: 4 }
          : undefined,
        decimal: t === "f32" ? { size: 4 } : undefined,
        string: t === "string" ? {} : undefined,
        boolean: t === "bool" ? {} : undefined,
        key: t === "row" || t === "foreignrow" ? { foreign: t === "foreignrow" } : undefined,
      },
    };
    headers.push(header);
    offset += getHeaderLength(header, datFile);
  }
  return headers;
}

async function readTable(name) {
  const bytes = await loader.tryGetFileContents(`${TABLE_DIR}/${name}.datc64`);
  if (!bytes) return null;
  await save(`${TABLE_DIR}/${name}.datc64`, bytes);
  const datFile = readDatFile(".datc64", bytes);
  const headers = headersFor(name, datFile).filter((h) => h.name);
  const columns = [];
  for (const h of headers) {
    try {
      columns.push({ name: h.name, data: readColumn(h, datFile) });
    } catch {
      // A column the schema got wrong for this patch; skip it.
    }
  }
  return Array.from({ length: datFile.rowCount }, (_, i) =>
    Object.fromEntries([["_index", i], ...columns.map((c) => [c.name, c.data[i]])]),
  );
}

const tables = {};
for (const name of TABLES) {
  try {
    const rows = await readTable(name);
    if (rows) {
      tables[name] = rows;
      console.log(`  ${name}: ${rows.length} rows`);
    } else {
      console.log(`  ${name}: not in this game version`);
    }
  } catch (e) {
    console.log(`  ${name}: couldn't read (${e.message})`);
  }
}
await fs.mkdir(outDir, { recursive: true });
await fs.writeFile(join(outDir, "tables.json"), JSON.stringify(tables));

// --- Tree layouts (.psg) ----------------------------------------------------

// Layout of a .psg (from Path of Building's Export/Scripts/passivetree.lua).
function parsePsg(buf) {
  const v = new DataView(buf.buffer, buf.byteOffset, buf.byteLength);
  let p = 0;
  const u16 = () => ((p += 2), v.getUint16(p - 2, true));
  const i32 = () => ((p += 4), v.getInt32(p - 4, true));
  const f32 = () => ((p += 4), v.getFloat32(p - 4, true));
  const version = u16();
  p += 11;
  const roots = [];
  for (let n = i32(); n > 0; n--) {
    roots.push(Number(v.getBigUint64(p, true)));
    p += 8;
  }
  const groups = [];
  for (let n = i32(); n > 0; n--) {
    const g = { x: f32(), y: f32(), flags: i32(), unk1: i32(), unk2: v.getUint8(p++), passives: [] };
    for (let m = i32(); m > 0; m--) {
      const passive = { id: i32(), radius: i32(), position: i32(), connections: [] };
      for (let k = i32(); k > 0; k--) passive.connections.push({ id: i32(), radius: i32() });
      g.passives.push(passive);
    }
    groups.push(g);
  }
  return { version, roots, groups, bytesRead: p, size: buf.byteLength };
}

const psgPaths = new Set(listDir("Metadata", true, (f) => f.toLowerCase().endsWith(".psg")));
for (const t of tables.PassiveSkillTrees ?? []) {
  if (t.PassiveSkillGraph) psgPaths.add(`${t.PassiveSkillGraph}.psg`);
}
const graphIds = new Set();
const layouts = {};
for (const path of psgPaths) {
  const bytes = await loader.tryGetFileContents(path);
  if (!bytes) continue;
  await save(path, bytes);
  try {
    const psg = parsePsg(bytes);
    layouts[path] = { version: psg.version, groups: psg.groups.length, complete: psg.bytesRead === psg.size };
    const isDefault = /PassiveSkillGraph\.psg$/i.test(path) && !/atlas/i.test(path);
    if (!isDefault) for (const g of psg.groups) for (const ps of g.passives) graphIds.add(ps.id);
  } catch (e) {
    layouts[path] = { error: e.message };
  }
}
console.log(`Tree layouts: ${Object.keys(layouts).join(", ") || "none found"}`);

// --- Icons and frame art ------------------------------------------------------

const passives = tables.PassiveSkills ?? [];
const atlasPassives = passives.filter(
  (r) => graphIds.has(r.PassiveSkillGraphId) || r.AtlasSubTree != null || /atlas/i.test(r.Id ?? ""),
);
console.log(`Atlas passives: ${atlasPassives.length}`);

const missing = [];
for (const r of atlasPassives) {
  if (r.Icon_DDSFile && !(await copyFile(r.Icon_DDSFile))) missing.push(r.Icon_DDSFile);
}

// UI art (frames, group backgrounds, connection lines) lives in sprite sheets
// listed in Art/UIImages1.txt.
const uiNames = new Set();
const addUi = (s) => typeof s === "string" && s && uiNames.add(s);
for (const t of ["PassiveSkillTreeUIArt", "PassiveSkillTreeNodeFrameArt", "PassiveSkillTreeConnectionArt", "AtlasPassiveSkillSubTrees"]) {
  for (const row of tables[t] ?? []) for (const val of Object.values(row)) addUi(val);
}
const spriteList = await loader.tryGetFileContents("Art/UIImages1.txt");
const sprites = [];
if (spriteList) {
  await save("Art/UIImages1.txt", spriteList);
  for (const img of parseSpriteIndex(spriteList)) {
    if (uiNames.has(img.name) || /PassiveTree|Atlas/i.test(img.name)) sprites.push(img);
  }
  for (const sheet of new Set(sprites.map((s) => s.spritePath))) {
    if (!(await copyFile(sheet))) missing.push(sheet);
  }
}
for (const name of uiNames) {
  if (/\.(dds|png)$/i.test(name) && !(await copyFile(name))) missing.push(name);
}

// Stat texts for Atlas passives: the game's stat description files.
// Searched across the whole index, since PoE2 moved these around.
const statFiles = [];
for (const dir of getRootDirs(pathReps, index.dirsInfo)) listDir(dir, true, (f) => /stat_?desc|\.csd$/i.test(f), statFiles);
for (const f of statFiles) {
  if (/atlas|map|endgame|passive|\/stat_descriptions\.(csd|txt)$/i.test(f)) await copyFile(f);
}
console.log(`Stat description files: ${statFiles.length} found`);

await fs.writeFile(
  join(outDir, "summary.json"),
  JSON.stringify({ gameDir: "(your install)", statFiles, layouts, atlasPassives: atlasPassives.length, sprites, missing, files: written }, null, 1),
);
console.log(`\nDone: ${written.length} files in ${outDir}`);
if (missing.length) console.log(`(${missing.length} referenced files weren't found; listed in summary.json)`);
console.log("Zip the atlas-export folder (right-click > Compress to ZIP file) and send it to the project chat.");
