# PoE2 Live Build Planner

A Path of Exile 2 build planner that runs beside the game, notices changes to your character, recalculates stats with Path of Building 2's engine, and shows the remaining plan in the game's own Build Planner (via `.build` files).

> This product isn't affiliated with or endorsed by Grinding Gear Games in any way.

## Status

The desktop app is a build editor with live stats, calculated locally by the real Path of Building 2 engine:

- **Passive tree** (WebGL): click to allocate or remove passives (the shortest path is taken, like PoB), hover to see the path and what it would change, search, and a separate view for your ascendancy. Right-click "+5 to any Attribute" nodes to pick Strength, Dexterity or Intelligence.
- **Class, ascendancy and level** in the top bar, with passive and ascendancy points used.
- **Skills**: add skill gems and supports (with name suggestions), set level and quality, pick the main skill.
- **Items**: paste an item's text (in game: hover it and press Ctrl+C) into a slot, or pick a unique.
- **Stats** always on the right, with the change from your last edit next to each headline number.
- **Import / export** PoB codes.
- **Game art**: the passive tree uses GGG's official tree art (node icons, frames, the class or ascendancy picture in the centre), downloaded by `npm run setup` from [poe2-skilltree-export](https://github.com/grindinggear/poe2-skilltree-export). Without it the tree falls back to plain circles.
- **Atlas tree**: plan your Atlas passives (core tree plus the Breach, Ritual, Delirium, Abyss, Expedition and Atziri's Temple trees), with points counted per tree. Kept between sessions.
- **Build overview**: placeholder for showcasing the finished build.
- **Build Planner files (`.build`)**: **Open .build** loads a guide in the game's Build Planner format (build sites offer these) and shows a **Guide** tab: switch between its level stages to load that stage's skills, click a step to take the passives up to it, and see its gear (uniques equipped by name, other slots as "Guide Recommended" crafts from the gear notes). **Save to game** saves your build as a `.build` file in `Documents/My Games/Path of Exile 2/BuildPlanner`, which the game watches, so the in-game Build Planner picks it up on its own; **Open folder** shows the file. Nothing is written there unless you press it.
- **Reset** (after a confirmation) returns the planner to how it starts: empty build, no guide, no Atlas passives, default configuration.

The full design is in [docs/SPEC.md](docs/SPEC.md).

## Run it on Windows (VS Code)

### 1. Install the prerequisites (once)

| What | Why | How |
|---|---|---|
| **Git** | Clone this repo and download PoB2 | https://git-scm.com/download/win |
| **Node.js 22 LTS or newer** | UI tooling | https://nodejs.org (or `winget install OpenJS.NodeJS.LTS`) |
| **Microsoft C++ Build Tools** | Compiles Rust code and LuaJIT | https://visualstudio.microsoft.com/visual-cpp-build-tools/ and tick **"Desktop development with C++"** in the installer |
| **Rust (MSVC toolchain)** | The desktop app and engine host | https://www.rust-lang.org/tools/install (or `winget install Rustlang.Rustup`), then `rustup default stable-msvc` |
| **WebView2** | Renders the app window | Already part of Windows 10 (1803+) and Windows 11. Otherwise get the "Evergreen Bootstrapper" from https://developer.microsoft.com/en-us/microsoft-edge/webview2/ |
| **VS Code** | Editor | https://code.visualstudio.com. Accept the recommended extensions when it asks |

You **don't** need to install LuaJIT. PoB2 needs a very recent LuaJIT (2026 syntax additions) that has no official Windows download, so the engine host compiles it from source automatically during the build. Restart your terminal (or PC) after installing Rust so `cargo` is on your PATH.

These steps follow Tauri's prerequisites page: https://v2.tauri.app/start/prerequisites/

### 2. Set up the repo (once)

In VS Code: **File › Open Folder…** and pick this repo, then open a terminal (**Terminal › New Terminal**) and run:

```powershell
npm run setup
```

That installs the npm packages, downloads the pinned Path of Building 2 source into `engine/pob2` (about 800 MB, one time), and builds the engine host. The first build compiles LuaJIT and Tauri and takes a few minutes; later builds are quick.

### 3. Run the app

```powershell
npm run dev
```

Or in VS Code: **Terminal › Run Task… › Run app (npm run dev)**.

The window opens and the header shows "Engine ready" after a few seconds, with an empty build. Pick a class and start clicking passives, or press **Import code** and paste a build code from Path of Building 2 (**Import/Export Build › Generate**). To try an import without PoB, paste the contents of `engine/tests/fixtures/fireball-sorceress.pob`.

Changes to the UI (`src/`) reload instantly. Changes to Rust code rebuild and restart the app automatically.

### 4. Debug with breakpoints

Open the **Run and Debug** panel and start **Debug app (Windows)**. It starts the UI dev server, builds everything and launches the app under the debugger, so breakpoints in `src-tauri/src/*.rs` and `crates/engine/src/*.rs` work. Needs the C/C++ extension (`ms-vscode.cpptools`), which is in the recommended list.

### 5. Run the tests

```powershell
npm test
```

Or **Terminal › Run Task… › Test everything**. `npm run test:engine` starts the real PoB2 engine and checks the stats it returns, including a full edit session (class, passives, ascendancy, gems, items); `npm run test:ui` runs the UI unit tests.

### Atlas tree data (one time, from your game install)

GGG publishes the PoE2 passive tree but not the Atlas tree, so the Atlas data is copied from your own game install. With the game closed or open (it doesn't matter, nothing in the game is touched), run:

```powershell
npm run extract-atlas -- "C:\Program Files (x86)\Grinding Gear Games\Path of Exile 2"
```

Use your own install folder (the one with `Bundles2` in it; on Steam it's `...\steamapps\common\Path of Exile 2`). The script only reads the game's files and writes them to `atlas-export/` (git-ignored). It needs internet once to download the table layout from [dat-schema](https://github.com/poe-tool-dev/dat-schema). Then turn it into the app's files (needs Python with Pillow) and commit `public/atlas`:

```powershell
python scripts/convert-atlas.py atlas-export
```

Only needed again when a patch changes the Atlas tree.

### Troubleshooting

- **"Path of Building 2 isn't downloaded yet"**: run `npm run fetch-pob2`.
- **"The engine host isn't built yet"**: run `npm run build:engine`.
- **`link.exe` not found / `cl.exe` not found while building**: the C++ Build Tools are missing the "Desktop development with C++" workload. Re-run the Visual Studio Installer and add it.
- **The header says "Engine failed"**: the box below it shows PoB's own error output. Press **Retry** after fixing the cause.

## How it fits together

```
src/                Svelte + TypeScript UI (components/: tree, skills, items, stats)
src-tauri/          Tauri 2 desktop app (Rust); owns the engine process
crates/engine/      pob-engine: client library + the pob-engine-host executable
engine/bridge.lua   Runs PoB2 headless; JSON lines over stdin/stdout
engine/lua/         Build-editor commands, and small stand-ins for PoB's native modules
engine/pob2.json    The pinned PoB2 version (engine/pob2 is downloaded, not committed)
engine/tests/       Test fixture and the script that generates it
```

The app starts `pob-engine-host` as a child process. The host embeds LuaJIT, loads `engine/bridge.lua`, and the bridge loads PoB2 from `engine/pob2` exactly as PoB's own headless test wrapper does. The app sends requests such as `{"cmd":"load_build","pob_code":"..."}` and gets the stats back. If the engine crashes or hangs, the next request restarts it and reloads the build. Details: [engine/README.md](engine/README.md).

### Updating Path of Building 2

Change `tag`, `commit` and `version` (what PoB reports in its manifest) in `engine/pob2.json`, run `npm run fetch-pob2`, then `npm run test:engine`. If PoB's numbers for the test build changed on purpose, regenerate the fixture with `npm run engine:fixture` and update the expected values in `crates/engine/tests/bridge.rs`.

## Planned parts

- **Desktop app (Tauri 2, Windows first):** the main app. Runs the Path of Building 2 engine locally (headless LuaJIT behind a JSON bridge), does all calculations, writes `.build` files, plus overlay and hotkeys.
- **Sync server:** a thin relay for accounts, QR-code device pairing, build storage and live sync. No calculations.
- **Phone app (later):** edits plans and shows stats computed by the PC.

## Ground rules

This project follows GGG's developer policy (https://www.pathofexile.com/developer/docs): no game memory access, no client modification, no undocumented endpoints or scraping, no macros or game input, and clipboard or screen reads only on a manual key press. See section 2 of the spec. The engine process makes no network requests at all: PoB's HTTP and updater modules are stubbed out in the bridge.

## Credits

Calculations by [Path of Building Community (PoE2)](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2), MIT licence. It is downloaded at setup, not bundled in this repo; see its `LICENSE.md` for its third-party notices.
