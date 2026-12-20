#!/usr/bin/env node
// Copies gem and item art out of YOUR OWN Path of Exile 2 install, so the
// planner can show real gem icons (support gems included) and item pictures.
// Path of Building 2 ships the active skill icons, which the app already
// uses; support gem and item art only exists in the game files.
//
// Like extract-atlas, it only READS the game's files (Bundles2 folder). It
// never changes the game, never touches the running client, and needs no
// network except to download the table layout (dat-schema) from GitHub.
//
// Usage (in VS Code's terminal, from the repo folder):
//   npm run extract-art -- "S:\SteamLibrary\steamapps\common\Path of Exile 2"
//
// Add --tables-only to skip the textures (fast: only the tables, for the
// keyword glossary).
//
// Output: art-export/ (the item tables as JSON and the gem and item textures
// as the game stores them). Zip that folder and send it over.
import { existsSync } from "node:fs";
import * as fs from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import {
  FileLoader,
  decompressSliceInBundle,
  decompressedBundleSize,
  readIndexBundle,
} from "pathofexile-dat/bundles.js";
import { getHeaderLength, readColumn, readDatFile } from "pathofexile-dat/dat.js";

const SCHEMA_URL = "https://github.com/poe-tool-dev/dat-schema/releases/download/latest/schema.min.json";
const POE2 = 2; // ValidFor.PoE2 in dat-schema
const TABLE_DIR = "Data/Balance"; // PoE2 English tables

const TABLES = [
  "BaseItemTypes",
  "ItemClasses",
  "ItemVisualIdentity",
  "SkillGems",
  "GemEffects",
  "UniqueStashLayout",
  "Words",
  // Keyword explanations the game shows on hover (Ignite, Critical Hit...).
  "KeywordPopups",
];

// Item classes the planner shows: gear, flasks, charms, jewels and gems.
const EXTRA_BASE = /\/Incursion\/(Arm|Leg)\d|\/AssassinCoins\//i;
const WANTED_CLASS = /amulet|ring|belt|glove|boot|body|armour|helmet|shield|buckler|quiver|bow|wand|staff|mace|sword|axe|dagger|claw|spear|flail|sceptre|focus|talisman|flask|charm|jewel|gem|trap/i;

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const outDir = join(root, "art-export");

const tablesOnly = process.argv.includes("--tables-only");
const gameDir = process.argv.slice(2).find((a) => !a.startsWith("--"));
if (!gameDir) {
  console.error('Give the Path of Exile 2 folder, for example:\n  npm run extract-art -- "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Path of Exile 2"');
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

const written = [];
const writtenSet = new Set();
async function save(gamePath, bytes) {
  const file = join(outDir, "files", ...gamePath.split("/"));
  await fs.mkdir(dirname(file), { recursive: true });
  await fs.writeFile(file, bytes);
  written.push(gamePath);
  writtenSet.add(gamePath);
}

async function copyFile(gamePath) {
  if (!gamePath || writtenSet.has(gamePath)) return true;
  const bytes = await loader.tryGetFileContents(gamePath);
  if (!bytes) return false;
  await save(gamePath, bytes);
  return true;
}

// --- Tables ---------------------------------------------------------------

console.log("Downloading the table layout (dat-schema) from GitHub...");
const schema = await (await fetch(SCHEMA_URL, { headers: { "User-Agent": "poe2-build-planner-extract-art" } })).json();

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

// --- Textures -----------------------------------------------------------------

if (tablesOnly) {
  console.log(`\nDone: tables only, in ${outDir}`);
  console.log("Zip the art-export folder (right-click > Compress to ZIP file) and send it to the project chat.");
  process.exit(0);
}

const visuals = tables.ItemVisualIdentity ?? [];
const classes = tables.ItemClasses ?? [];
const ddsOf = (visual) => (typeof visual === "number" ? visuals[visual]?.DDSFile : undefined);
const wanted = new Set();
const gemBases = new Set((tables.SkillGems ?? []).map((g) => g.BaseItemType).filter((b) => typeof b === "number"));
for (const [i, base] of (tables.BaseItemTypes ?? []).entries()) {
  const cls = classes[base.ItemClass];
  const clsName = `${cls?.Id ?? ""} ${cls?.Name ?? ""}`;
  // Transcendent Limbs and Prospero's Coins have classes of their own: match them by base id.
  if (!gemBases.has(i) && !WANTED_CLASS.test(clsName) && !EXTRA_BASE.test(base.Id ?? "")) continue;
  const dds = ddsOf(base.ItemVisualIdentity);
  if (dds) wanted.add(dds);
}
for (const u of tables.UniqueStashLayout ?? []) {
  if (u.IsAlternateArt) continue;
  const dds = ddsOf(u.ItemVisualIdentityKey);
  if (dds) wanted.add(dds);
}
for (const g of tables.SkillGems ?? []) {
  if (typeof g.UI_Image === "string" && /\.dds$/i.test(g.UI_Image)) wanted.add(g.UI_Image);
}

console.log(`Copying ${wanted.size} gem and item textures...`);
const missing = [];
let done = 0;
for (const path of wanted) {
  if (!(await copyFile(path))) missing.push(path);
  if (++done % 250 === 0) console.log(`  ${done} / ${wanted.size}`);
}

await fs.writeFile(join(outDir, "summary.json"), JSON.stringify({ textures: wanted.size, missing, files: written }, null, 1));
console.log(`\nDone: ${written.length} files in ${outDir}`);
if (missing.length) console.log(`(${missing.length} textures weren't found; listed in summary.json)`);
console.log("Zip the art-export folder (right-click > Compress to ZIP file) and send it to the project chat.");
