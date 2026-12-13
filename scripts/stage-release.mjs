#!/usr/bin/env node
// Gets everything a release build bundles into src-tauri/release and
// src-tauri/binaries (both git-ignored), for `tauri build --config
// src-tauri/tauri.release.conf.json`:
//   - the engine host (target/release/pob-engine-host), as a Tauri sidecar
//   - engine/bridge.lua and engine/lua
//   - trimmed copies of both pinned Path of Building 2 versions (MIT), Stable
//     and Beta (engine/pob2.json): Lua source, data and licence, without git
//     history, tests, Windows runtime DLLs or the pictures the headless engine
//     never opens (about 55 MB each instead of 800)
//   - THIRD-PARTY-NOTICES.md
//
// Run after `npm run fetch-pob2` and
// `cargo build --release -p pob-engine --features host --bin pob-engine-host`.
import { execFileSync } from "node:child_process";
import { appendFileSync, chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { dirname, join, relative, extname } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const tauriDir = join(root, "src-tauri");
const out = join(tauriDir, "release");
const engineOut = join(out, "engine");
const pins = JSON.parse(readFileSync(join(root, "engine", "pob2.json"), "utf8"));
for (const pin of Object.values(pins.channels)) {
  if (!existsSync(join(root, "engine", pin.folder, "src", "Launch.lua"))) {
    console.error(`engine/${pin.folder} (${pin.label}) is missing. Run \`npm run fetch-pob2\` first.`);
    process.exit(1);
  }
}

// 1. Engine host as a sidecar: binaries/pob-engine-host-<target triple>[.exe]
const triple = execFileSync("rustc", ["-vV"]).toString().match(/^host: (.+)$/m)[1].trim();
const exe = process.platform === "win32" ? ".exe" : "";
const hostSrc = join(root, "target", "release", `pob-engine-host${exe}`);
if (!existsSync(hostSrc)) {
  console.error(`${relative(root, hostSrc)} is missing. Build it with:\n  cargo build --release -p pob-engine --features host --bin pob-engine-host`);
  process.exit(1);
}
mkdirSync(join(tauriDir, "binaries"), { recursive: true });
const hostDest = join(tauriDir, "binaries", `pob-engine-host-${triple}${exe}`);
copyFileSync(hostSrc, hostDest);
if (!exe) chmodSync(hostDest, 0o755);

// 2. Bridge and our Lua modules
rmSync(out, { recursive: true, force: true });
mkdirSync(engineOut, { recursive: true });
copyFileSync(join(root, "engine", "bridge.lua"), join(engineOut, "bridge.lua"));
copyFileSync(join(root, "engine", "pob2.json"), join(engineOut, "pob2.json"));
cpSync(join(root, "engine", "lua"), join(engineOut, "lua"), { recursive: true });

// 3. Trimmed PoB2s
const skipExt = new Set([".png", ".jpg", ".jpeg", ".webp", ".zst", ".dds", ".ico", ".ttf"]);
let files = 0;
let bytes = 0;
function copyTree(from, to) {
  for (const name of readdirSync(from)) {
    const src = join(from, name);
    const st = statSync(src);
    if (st.isDirectory()) {
      copyTree(src, join(to, name));
    } else if (!skipExt.has(extname(name).toLowerCase()) && name !== "first.run") {
      mkdirSync(to, { recursive: true });
      copyFileSync(src, join(to, name));
      files++;
      bytes += st.size;
    }
  }
}
for (const pin of Object.values(pins.channels)) {
  const pob = join(root, "engine", pin.folder);
  const pobOut = join(engineOut, pin.folder);
  copyTree(join(pob, "src"), join(pobOut, "src"));
  copyTree(join(pob, "runtime", "lua"), join(pobOut, "runtime", "lua"));
  for (const f of ["LICENSE.md", "manifest.xml", "changelog.txt", "help.txt"]) {
    if (existsSync(join(pob, f))) copyFileSync(join(pob, f), join(pobOut, f));
  }
}

// 4. Notices
copyFileSync(join(root, "THIRD-PARTY-NOTICES.md"), join(out, "THIRD-PARTY-NOTICES.md"));

console.log(`Staged the engine in ${relative(root, out)} (PoB2 Stable + Beta: ${files} files, ${(bytes / 1048576).toFixed(0)} MB)`);
console.log(`Engine host sidecar: ${relative(root, hostDest)}`);

// 5. Append the licences of every Rust crate and npm package that ends up in the app.
const meta = JSON.parse(
  execFileSync("cargo", ["metadata", "--format-version", "1", "--locked", "--filter-platform", triple], {
    cwd: root,
    maxBuffer: 256 * 1024 * 1024,
    stdio: ["ignore", "pipe", "inherit"],
  }).toString(),
);
const ours = new Set(meta.workspace_members);
const used = new Set(meta.resolve.nodes.map((n) => n.id));
const crates = meta.packages
  .filter((p) => used.has(p.id) && !ours.has(p.id))
  .map((p) => `| ${p.name} | ${p.version} | ${p.license ?? "see crate"} |`)
  .sort();
const lock = JSON.parse(readFileSync(join(root, "package-lock.json"), "utf8"));
const npm = Object.entries(lock.packages)
  .filter(([k, v]) => k.startsWith("node_modules/") && !v.dev)
  .map(([k, v]) => `| ${k.replace(/^.*node_modules\//, "")} | ${v.version} | ${v.license ?? "see package"} |`)
  .sort();
appendFileSync(
  join(out, "THIRD-PARTY-NOTICES.md"),
  `\n## Generated: Rust crates\n\n| Crate | Version | Licence |\n|---|---|---|\n${[...new Set(crates)].join("\n")}\n` +
    `\n## Generated: npm packages in the UI\n\n| Package | Version | Licence |\n|---|---|---|\n${npm.join("\n")}\n`,
);
console.log(`Notices: ${crates.length} crates, ${npm.length} npm packages.`);
