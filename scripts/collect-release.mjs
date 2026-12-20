#!/usr/bin/env node
// After `tauri build --config src-tauri/tauri.release.conf.json`: copies the
// installers to release-out/ with plain file names, and packs a portable
// archive (app + engine host + engine folder) next to them.
//   Windows: Exile-Atlas_<v>_x64-setup.exe, Exile-Atlas_<v>_windows-x64-portable.zip
//   Linux:   Exile-Atlas_<v>_amd64.AppImage, Exile-Atlas_<v>_amd64.deb,
//            Exile-Atlas_<v>_linux-x64-portable.tar.gz
// The app was called PoE2 Build Planner up to v0.1.2. Those versions' Update
// button looks for the app under its old file name in the portable archive,
// so the archive also carries it under that name (a copy on Windows, a link
// on Linux) and the old Update button still works.
import { execFileSync } from "node:child_process";
import { chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const version = JSON.parse(readFileSync(join(root, "src-tauri", "tauri.conf.json"), "utf8")).version;
const win = process.platform === "win32";
const exe = win ? ".exe" : "";
const name = "Exile-Atlas";
const release = join(root, "target", "release");
const bundle = join(release, "bundle");
const out = join(root, "release-out");
rmSync(out, { recursive: true, force: true });
mkdirSync(out, { recursive: true });

// Installers
const found = [];
for (const [dir, ext, label] of [
  ["nsis", "-setup.exe", `${name}_${version}_x64-setup.exe`],
  ["msi", ".msi", `${name}_${version}_x64.msi`],
  ["deb", ".deb", `${name}_${version}_amd64.deb`],
  ["appimage", ".AppImage", `${name}_${version}_amd64.AppImage`],
]) {
  const d = join(bundle, dir);
  if (!existsSync(d)) continue;
  const f = readdirSync(d).find((x) => x.endsWith(ext));
  if (f) {
    copyFileSync(join(d, f), join(out, label));
    found.push(label);
  }
}

// Portable
const portableName = `${name}_${version}_${win ? "windows" : "linux"}-x64-portable`;
const p = join(out, portableName);
mkdirSync(p, { recursive: true });
const appExe = win ? "Exile Atlas.exe" : "exile-atlas";
const oldExe = win ? "PoE2 Build Planner.exe" : "poe2-build-planner";
copyFileSync(join(release, `poe2-build-planner${exe}`), join(p, appExe));
copyFileSync(join(release, `pob-engine-host${exe}`), join(p, `pob-engine-host${exe}`));
if (win) {
  copyFileSync(join(p, appExe), join(p, oldExe));
} else {
  chmodSync(join(p, appExe), 0o755);
  chmodSync(join(p, "pob-engine-host"), 0o755);
  symlinkSync(appExe, join(p, oldExe));
}
cpSync(join(root, "src-tauri", "release", "engine"), join(p, "engine"), { recursive: true });
copyFileSync(join(root, "src-tauri", "release", "THIRD-PARTY-NOTICES.md"), join(p, "THIRD-PARTY-NOTICES.md"));
copyFileSync(join(root, "LICENSE"), join(p, "LICENSE.txt"));
writeFileSync(
  join(p, "README.txt"),
  [
    `Exile Atlas ${version} (portable)`,
    "",
    win
      ? `Start "${appExe}". Keep pob-engine-host.exe and the engine folder next to it.`
      : "Start ./exile-atlas. Keep pob-engine-host and the engine folder next to it.",
    `"${oldExe}" is the same app under its name before the rename to Exile Atlas, kept so older versions can update.`,
    win
      ? "Needs the Microsoft Edge WebView2 runtime, which Windows 10 and 11 already have."
      : "Needs WebKitGTK 4.1 (Ubuntu/Debian: sudo apt install libwebkit2gtk-4.1-0). Or use the AppImage.",
    "Your builds and settings are kept in your user profile, not in this folder.",
    "",
    "This product isn't affiliated with or endorsed by Grinding Gear Games in any way.",
    "Calculations by Path of Building Community (PoE2), MIT licence: see engine/pob2/LICENSE.md.",
    "",
  ].join(win ? "\r\n" : "\n"),
);
if (win) {
  execFileSync("7z", ["a", "-tzip", "-mx=9", `${portableName}.zip`, portableName], { cwd: out, stdio: "inherit" });
  found.push(`${portableName}.zip`);
} else {
  execFileSync("tar", ["-czf", `${portableName}.tar.gz`, portableName], { cwd: out, stdio: "inherit" });
  found.push(`${portableName}.tar.gz`);
}
rmSync(p, { recursive: true, force: true });
console.log(`release-out/:\n  ${found.join("\n  ")}`);
