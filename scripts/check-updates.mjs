#!/usr/bin/env node
// Patch-day check: is there anything newer than what the app runs on?
//
//   npm run check-updates
//
// 1. Path of Building 2 (the engine that does every calculation): compares
//    the Stable and Beta pins in engine/pob2.json with PoB2's newest release
//    tag and its dev branch (git ls-remote, GitHub only).
// 2. poe2db.tw: reads its front page once and prints the newest PoE2
//    version pages it links, so you can see whether the game moved on.
//    poe2db is a reference for people (patch notes, exact mod values); the
//    app never downloads or bundles its data. Its content is CC BY-NC-SA and
//    the game data in it belongs to Grinding Gear Games, and it has no API.
//    Pass --no-poe2db to skip it.
//
// When PoB2 has moved: update the pin(s) in engine/pob2.json, then
//   npm run fetch-pob2 && python scripts/make-tree-string-ids.py
//   npm run test:engine && POB2_CHANNEL=stable npm run test:engine
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const pins = JSON.parse(readFileSync(join(root, "engine", "pob2.json"), "utf8"));
const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
const skipPoe2db = process.argv.includes("--no-poe2db");

function lsRemote(...refs) {
  const out = execFileSync("git", ["ls-remote", pins.repo, ...refs], { stdio: ["ignore", "pipe", "inherit"] }).toString();
  return out
    .trim()
    .split("\n")
    .filter(Boolean)
    .map((l) => {
      const [sha, ref] = l.split("\t");
      return { sha, ref };
    });
}

// v0.26.0 > v0.25.0; PoE2 PoB tags are v0.x (v2.x/v3.x there are PoE 1 history).
function newestRelease(refs) {
  const tags = refs
    .map((r) => ({ ...r, m: r.ref.match(/^refs\/tags\/v0\.(\d+)\.(\d+)(\^\{\})?$/) }))
    .filter((r) => r.m);
  const peeled = new Map();
  for (const t of tags) {
    const name = `v0.${t.m[1]}.${t.m[2]}`;
    if (t.m[3] || !peeled.has(name)) peeled.set(name, { name, sha: t.sha, minor: +t.m[1], patch: +t.m[2] });
  }
  return [...peeled.values()].sort((a, b) => b.minor - a.minor || b.patch - a.patch)[0];
}

console.log("Path of Building 2 (calculations)");
const release = newestRelease(lsRemote("refs/tags/v0.*"));
const dev = lsRemote("refs/heads/dev")[0];
const { stable, beta } = pins.channels;
const short = (s) => s.slice(0, 7);
let behind = false;
if (release.sha === stable.commit) {
  console.log(`  Stable: up to date (${stable.tag}).`);
} else {
  behind = true;
  console.log(`  Stable: ${stable.tag} -> newer release ${release.name} (${short(release.sha)}).`);
}
if (dev.sha === beta.commit) {
  console.log(`  Beta:   up to date (dev ${short(beta.commit)}).`);
} else {
  behind = true;
  console.log(`  Beta:   dev ${short(beta.commit)} -> dev is now ${short(dev.sha)}.`);
  console.log(`          ${pins.repo.replace(/\.git$/, "")}/compare/${short(beta.commit)}...${short(dev.sha)}`);
}

if (!skipPoe2db) {
  console.log("\npoe2db.tw (game patches, for reference)");
  try {
    const res = await fetch("https://poe2db.tw/us/", {
      headers: { "User-Agent": `poe2-build-planner-update-check/${pkg.version} (developer tool)` },
    });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const html = await res.text();
    const versions = [...new Set([...html.matchAll(/Version_(\d[0-9A-Za-z.]*)/g)].map((m) => m[1]))];
    if (versions.length) {
      console.log(`  Newest version pages: ${versions.slice(0, 4).join(", ")}`);
      console.log(`  Hotfixes are listed on https://poe2db.tw/us/Version_${versions[0]}`);
    } else {
      console.log("  Couldn't find version links on the front page; check https://poe2db.tw/us/ by hand.");
    }
  } catch (e) {
    console.log(`  Couldn't reach poe2db.tw (${e.message}); check https://poe2db.tw/us/ by hand.`);
  }
}

console.log(
  behind
    ? "\nTo move a pin: edit engine/pob2.json, then npm run fetch-pob2, python scripts/make-tree-string-ids.py and the engine tests (both channels)."
    : "\nThe engine pins are current.",
);
