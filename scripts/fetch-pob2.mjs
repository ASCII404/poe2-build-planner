#!/usr/bin/env node
// Downloads the pinned Path of Building 2 source into engine/pob2.
// The pin lives in engine/pob2.json. To update PoB2: change tag + commit there,
// run `npm run fetch-pob2`, then `npm run test:engine`.
//
// Uses git (a shallow fetch of one commit), so nothing but GitHub is contacted.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, rmSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const pin = JSON.parse(readFileSync(join(root, "engine", "pob2.json"), "utf8"));
const dest = join(root, "engine", "pob2");
const force = process.argv.includes("--force");

const git = (args, opts = {}) =>
  execFileSync("git", args, { cwd: dest, stdio: ["ignore", "pipe", "inherit"], ...opts })
    .toString()
    .trim();

if (existsSync(join(dest, ".git")) && !force) {
  let head = "";
  try {
    head = git(["rev-parse", "HEAD"]);
  } catch {}
  if (head === pin.commit) {
    console.log(`PoB2 ${pin.tag} (${pin.commit.slice(0, 10)}) is already in engine/pob2.`);
    process.exit(0);
  }
  console.log(`engine/pob2 is at ${head.slice(0, 10) || "an unknown commit"}, switching to ${pin.tag}...`);
} else {
  if (existsSync(dest)) rmSync(dest, { recursive: true, force: true });
  mkdirSync(dest, { recursive: true });
  git(["init", "-q"]);
  git(["remote", "add", "origin", pin.repo]);
}

console.log(`Fetching PoB2 ${pin.tag} from ${pin.repo} (about 300 MB, one time)...`);
execFileSync("git", ["fetch", "--depth", "1", "origin", pin.commit], { cwd: dest, stdio: "inherit" });
git(["-c", "advice.detachedHead=false", "checkout", "-q", "--force", "FETCH_HEAD"]);
const head = git(["rev-parse", "HEAD"]);
if (head !== pin.commit) {
  console.error(`Expected commit ${pin.commit} but got ${head}.`);
  process.exit(1);
}
// A first.run file would make PoB try to self-update on start; never allow it.
rmSync(join(dest, "src", "first.run"), { force: true });
writeFileSync(join(dest, ".pinned"), `${pin.tag} ${pin.commit}\n`);
console.log(`Done: engine/pob2 is PoB2 ${pin.tag} (${head.slice(0, 10)}).`);
