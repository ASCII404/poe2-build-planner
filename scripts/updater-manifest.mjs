#!/usr/bin/env node
// Writes latest.json for the app's Update button (Tauri updater format) from
// the signed downloads in a folder. Only the Windows installer and the
// AppImage update through it; the portable archives have their own .sig
// files, which the app checks itself. No .sig files: no manifest.
//   node scripts/updater-manifest.mjs <folder> <tag> <owner/repo>
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [dir, tag, repo] = process.argv.slice(2);
if (!dir || !tag || !repo) {
  console.error("usage: updater-manifest.mjs <folder> <tag> <owner/repo>");
  process.exit(2);
}
const files = readdirSync(dir);
const platforms = {};
for (const [keys, suffix] of [
  [["windows-x86_64", "windows-x86_64-nsis"], "_x64-setup.exe"],
  [["linux-x86_64", "linux-x86_64-appimage"], "_amd64.AppImage"],
]) {
  const file = files.find((f) => f.endsWith(suffix));
  if (!file || !existsSync(join(dir, `${file}.sig`))) continue;
  const entry = {
    url: `https://github.com/${repo}/releases/download/${tag}/${encodeURIComponent(file)}`,
    signature: readFileSync(join(dir, `${file}.sig`), "utf8").trim(),
  };
  for (const k of keys) platforms[k] = entry;
}
if (!Object.keys(platforms).length) {
  console.log("No signed installers: no latest.json (the Update button will offer the download page).");
  process.exit(0);
}
const notesFile = join("docs", "release-notes", `${tag}.md`);
const manifest = {
  version: tag.replace(/^v/, ""),
  // Build number (release workflow run): the app also offers a republished
  // patch of the version it has when this is higher than its own.
  build: Number(process.env.POE2BP_BUILD || 0),
  notes: existsSync(notesFile) ? readFileSync(notesFile, "utf8") : "",
  pub_date: new Date().toISOString(),
  platforms,
};
writeFileSync(join(dir, "latest.json"), JSON.stringify(manifest, null, 2) + "\n");
console.log(`latest.json: ${Object.keys(platforms).join(", ")}`);
