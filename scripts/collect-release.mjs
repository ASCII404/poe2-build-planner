#!/usr/bin/env node
// After `tauri build --config src-tauri/tauri.release.conf.json`: copies the
// installers to release-out/ with plain file names, and packs a portable
// archive (app + engine host + engine folder) next to them.
//   Windows: PoE2-Build-Planner_<v>_x64-setup.exe, PoE2-Build-Planner_<v>_windows-x64-portable.zip
//   Linux:   PoE2-Build-Planner_<v>_amd64.AppImage, PoE2-Build-Planner_<v>_amd64.deb,
//            PoE2-Build-Planner_<v>_linux-x64-portable.tar.gz
import { execFileSync } from "node:child_process";
import { chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const version = JSON.parse(readFileSync(join(root, "src-tauri", "tauri.conf.json"), "utf8")).version;
const win = process.platform === "win32";
const exe = win ? ".exe" : "";
const name = "PoE2-Build-Planner";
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
const appExe = `PoE2 Build Planner${exe}`;
copyFileSync(join(release, `poe2-build-planner${exe}`), join(p, win ? appExe : "poe2-build-planner"));
copyFileSync(join(release, `pob-engine-host${exe}`), join(p, `pob-engine-host${exe}`));
if (!win) {
  chmodSync(join(p, "poe2-build-planner"), 0o755);
  chmodSync(join(p, "pob-engine-host"), 0o755);
}
cpSync(join(root, "src-tauri", "release", "engine"), join(p, "engine"), { recursive: true });
copyFileSync(join(root, "src-tauri", "release", "THIRD-PARTY-NOTICES.md"), join(p, "THIRD-PARTY-NOTICES.md"));
copyFileSync(join(root, "LICENSE"), join(p, "LICENSE.txt"));
writeFileSync(
  join(p, "README.txt"),
  [
    `PoE2 Build Planner ${version} (portable)`,
    "",
    win
      ? `Start "${appExe}". Keep pob-engine-host.exe and the engine folder next to it.`
      : "Start ./poe2-build-planner. Keep pob-engine-host and the engine folder next to it.",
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
