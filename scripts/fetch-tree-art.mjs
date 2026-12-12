#!/usr/bin/env node
// Downloads GGG's official PoE2 passive tree art (node icons, frames, class
// artwork, connection lines) into public/tree-art, where the app loads it.
// Source: https://github.com/grindinggear/poe2-skilltree-export, which GGG
// publishes for tools like this one (see their developer docs). The art is
// GGG's; it isn't committed to this repository.
import { execFileSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const REPO = "https://github.com/grindinggear/poe2-skilltree-export.git";
const TAG = "1.0.0";
const COMMIT = "73854d1d3484e99dac5a4f82f3b6e0ab9ee45c18";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const cache = join(root, "engine", "tree-art-src");
const dest = join(root, "public", "tree-art");
const stamp = join(dest, ".pinned");

if (existsSync(stamp) && readFileSync(stamp, "utf8").includes(COMMIT) && !process.argv.includes("--force")) {
  console.log(`GGG tree art ${TAG} is already in public/tree-art.`);
  process.exit(0);
}

const git = (args) => execFileSync("git", args, { cwd: cache, stdio: ["ignore", "pipe", "inherit"] }).toString().trim();
if (!existsSync(join(cache, ".git"))) {
  rmSync(cache, { recursive: true, force: true });
  mkdirSync(cache, { recursive: true });
  git(["init", "-q"]);
  git(["remote", "add", "origin", REPO]);
}
console.log(`Fetching GGG's passive tree art ${TAG} (about 20 MB, one time)...`);
execFileSync("git", ["fetch", "--depth", "1", "origin", COMMIT], { cwd: cache, stdio: "inherit" });
git(["-c", "advice.detachedHead=false", "checkout", "-q", "--force", "FETCH_HEAD"]);
if (git(["rev-parse", "HEAD"]) !== COMMIT) {
  console.error("Got a different commit than pinned.");
  process.exit(1);
}

rmSync(dest, { recursive: true, force: true });
mkdirSync(dest, { recursive: true });
for (const f of readdirSync(join(cache, "assets"))) {
  if (/\.(webp|json)$/.test(f)) cpSync(join(cache, "assets", f), join(dest, f));
}
writeFileSync(stamp, `${TAG} ${COMMIT}\n`);
console.log("Done: public/tree-art has GGG's passive tree art.");
