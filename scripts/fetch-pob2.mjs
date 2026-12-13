#!/usr/bin/env node
// Downloads both pinned Path of Building 2 versions the app can switch between:
//   Stable -> engine/pob2-stable (the latest PoB2 release)
//   Beta   -> engine/pob2        (a newer PoB2 development commit)
// The pins live in engine/pob2.json. To update one: change its tag + commit
// (and version) there, run `npm run fetch-pob2`, then `npm run test:engine`
// (POB2_CHANNEL=stable npm run test:engine for Stable).
//
//   npm run fetch-pob2                 both
//   npm run fetch-pob2 -- stable       just one
//   npm run fetch-pob2 -- --force      download again
//
// Uses git (a shallow fetch of one commit), so nothing but GitHub is contacted.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, rmSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const pins = JSON.parse(readFileSync(join(root, "engine", "pob2.json"), "utf8"));
const force = process.argv.includes("--force");
const asked = process.argv.slice(2).filter((a) => !a.startsWith("--"));
for (const a of asked) {
  if (!pins.channels[a]) {
    console.error(`Unknown channel "${a}". Use: ${Object.keys(pins.channels).join(", ")}.`);
    process.exit(1);
  }
}
const channels = asked.length ? asked : Object.keys(pins.channels);

for (const channel of channels) fetchOne(channel, pins.channels[channel]);

function fetchOne(channel, pin) {
  const folder = `engine/${pin.folder}`;
  const dest = join(root, "engine", pin.folder);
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
      console.log(`${pin.label}: PoB2 ${pin.tag} (${pin.commit.slice(0, 10)}) is already in ${folder}.`);
      return;
    }
    console.log(`${folder} is at ${head.slice(0, 10) || "an unknown commit"}, switching to ${pin.tag}...`);
  } else {
    if (existsSync(dest)) rmSync(dest, { recursive: true, force: true });
    mkdirSync(dest, { recursive: true });
    git(["init", "-q"]);
    git(["remote", "add", "origin", pins.repo]);
  }

  console.log(`${pin.label}: fetching PoB2 ${pin.tag} from ${pins.repo} (about 300 MB, one time)...`);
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
  console.log(`Done: ${folder} is PoB2 ${pin.tag} (${head.slice(0, 10)}).`);
}
