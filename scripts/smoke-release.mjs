#!/usr/bin/env node
// Checks that an installed release finds its bundled engine: installs the
// freshly built package into a temporary folder (Windows: the NSIS installer,
// silently; Linux: the .deb unpacked, and the AppImage), starts the app, and
// waits for it to start pob-engine-host and keep it running (the engine host
// exits at once if PoB fails to load).
import { execFileSync, execSync, spawn } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(fileURLToPath(import.meta.url), "..", "..");
const bundle = join(root, "target", "release", "bundle");
const win = process.platform === "win32";
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function hostRunning() {
  try {
    if (win) return execSync('tasklist /FI "IMAGENAME eq pob-engine-host.exe" /NH').toString().includes("pob-engine-host");
    execFileSync("pgrep", ["-x", "pob-engine-host"], { stdio: "ignore" });
    return true;
  } catch {
    return false;
  }
}

function killAll(app) {
  try {
    if (win) {
      execSync("taskkill /F /T /IM pob-engine-host.exe", { stdio: "ignore" });
    } else {
      execFileSync("pkill", ["-x", "pob-engine-host"], { stdio: "ignore" });
    }
  } catch {}
  try {
    if (win) execSync(`taskkill /F /T /PID ${app.pid}`, { stdio: "ignore" });
    else process.kill(-app.pid, "SIGKILL");
  } catch {}
}

async function check(label, cmd, args, env = {}) {
  console.log(`\n[${label}] ${cmd} ${args.join(" ")}`);
  const app = spawn(cmd, args, { stdio: "inherit", cwd: tmpdir(), env: { ...process.env, ...env }, detached: !win });
  let exited = null;
  app.on("exit", (code) => (exited = code));
  let seen = false;
  for (let i = 0; i < 60 && exited === null; i++) {
    await sleep(1000);
    if (hostRunning()) {
      seen = true;
      break;
    }
  }
  // Still alive a while later means PoB loaded (a load failure exits the host).
  if (seen) await sleep(15000);
  const ok = seen && hostRunning() && exited === null;
  killAll(app);
  await sleep(2000);
  if (!ok) {
    console.error(`[${label}] FAILED: engine host ${seen ? "exited early" : "never started"}${exited !== null ? `, app exited with ${exited}` : ""}`);
    process.exit(1);
  }
  console.log(`[${label}] OK: the app started its bundled engine.`);
}

const tmp = mkdtempSync(join(tmpdir(), "poe2bp-smoke-"));
if (win) {
  const nsis = join(bundle, "nsis");
  const setup = readdirSync(nsis).find((f) => f.endsWith("-setup.exe"));
  const dir = join(tmp, "install");
  execFileSync(join(nsis, setup), ["/S", `/D=${dir}`], { stdio: "inherit" });
  for (let i = 0; i < 30 && !existsSync(dir); i++) await sleep(1000);
  await sleep(3000);
  const exe = readdirSync(dir).find((f) => f.endsWith(".exe") && !/^(uninstall|pob-engine-host)/i.test(f));
  console.log(`Installed to ${dir}: ${readdirSync(dir).join(", ")}`);
  // The installer's post-install hook runs the game data import (no game on
  // the build machine, so it only logs that it found none).
  const importLog = join(process.env.LOCALAPPDATA ?? "", "dev.poe2buildplanner.desktop", "game-data-import.log");
  if (!existsSync(importLog)) {
    console.error(`FAILED: the installer didn't run the game data import (no ${importLog}).`);
    process.exit(1);
  }
  console.log(`Installer import log: ${readFileSync(importLog, "utf8").trim()}`);
  await check("NSIS install", join(dir, exe), []);
} else {
  const deb = readdirSync(join(bundle, "deb")).find((f) => f.endsWith(".deb"));
  execFileSync("dpkg-deb", ["-x", join(bundle, "deb", deb), tmp]);
  // The app's binary, whatever Tauri named it from the product name.
  const bin = readdirSync(join(tmp, "usr", "bin")).find((f) => f !== "pob-engine-host");
  await check("deb", "xvfb-run", ["-a", join(tmp, "usr", "bin", bin)]);
  const appimage = readdirSync(join(bundle, "appimage")).find((f) => f.endsWith(".AppImage"));
  await check("AppImage", "xvfb-run", ["-a", join(bundle, "appimage", appimage)], { APPIMAGE_EXTRACT_AND_RUN: "1" });
}
console.log("\nSmoke test passed.");
