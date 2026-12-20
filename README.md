<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" height="96" alt="Exile Atlas logo">

# Exile Atlas

**A Path of Exile 2 build planner and game companion, with live stats from Path of Building 2's own engine running on your PC.**

[![Release](https://img.shields.io/badge/release-v0.1.4-c8a85b)](https://github.com/ASCII404/poe2-build-planner/releases/latest)
[![CI](https://github.com/ASCII404/poe2-build-planner/actions/workflows/ci.yml/badge.svg)](https://github.com/ASCII404/poe2-build-planner/actions/workflows/ci.yml)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux-4a6f8a)
![Engine](https://img.shields.io/badge/engine-Path%20of%20Building%202-6b4f2a)
![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202%20%2B%20Svelte%205-24c8db)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)

[Download](#download) · [Features](#features) · [Screenshots](#screenshots) · [Build from source](#build-from-source-windows-vs-code) · [Credits](#credits)

<img src="docs/screenshots/passive-tree.jpg" alt="The passive tree in the game's own art, with a Shadow Assassin's path allocated and live stats on the right" width="900">

</div>

> **This product isn't affiliated with or endorsed by Grinding Gear Games in any way.** Path of Exile is a trademark of Grinding Gear Games.

## Features

**Plan a build**

- **Live stats from the real engine.** Every click is recalculated by [Path of Building Community (PoE2)](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2), running locally and headless. Each headline number shows how much your last change moved it, and hovering a stat shows where it comes from: Path of Building's own breakdown, with every modifier and its source.
- **Passive tree in the game's own art**, from GGG's official export: click to allocate along the shortest path, hover to preview what a passive would change, search, **Reset passive tree**, and attribute choice on "+5 to any Attribute" nodes. Your level follows the passives you take, so life, mana and the rest use the right level.
- **Ascendancies side by side**: every ascendancy of your class with its own art. Taking a passive in one picks it and locks the others until **Reset ascendancy**.
- **Skills like Path of Building**: skill groups, a gem picker with icons and tags, supports that fit the skill (no level or quality on supports, as in PoE2), gem details with their effect on your build, and a star to make any skill the main skill.
- **Items**: pick any unique or base, paste an item from the game (Ctrl+C), or craft one with real mod tiers and rolls, and see what each mod adds before you equip it.
- **Build overview** on the game's own inventory panel, with weapon set tabs and class-only slots. Each item shows what it adds to the build, and you can pick an item right in its slot. Per-skill damage, with **Count in build damage** to add skills into one total and a build name such as "Blade of Night Assassin".
- **Configuration and quest rewards** as in Path of Building, an **Atlas tree** planner with search, and **keyword tooltips** for game terms.

**Follow and share builds**

- **Guides**: open a `.build` file from a build site (Maxroll, poe.ninja and others) and follow it. Stages named by act switch the passives, skills and gear to what the guide has at those levels, passive steps are listed in order, and gear notes become "Guide Recommended" crafts. A **Guide stage** picker sits on the passive tree too.
- **Save to game**: write your plan into Path of Exile 2's own Build Planner. The game watches its BuildPlanner folder, so the build appears without a restart. The folder is found automatically (Documents on Windows, OneDrive included, or Steam's Proton prefix on Linux and Steam Deck); **Change folder…** picks another one.
- **Your builds**: save builds inside the app, then open, rename or delete them. Each remembers the game and planner version it was made with, and older ones are flagged so you can check them.
- **Import from links and codes**: pobb.in, poe.ninja, Maxroll PoB links and plain Path of Building codes. Copy your build back out as a PoB code.

**While you play**

- **Loot filter**: build a whole filter with a strictness level and a look for each kind of item, with your build's gear bases highlighted on top, and preview the labels as they appear on the ground. Or add your build's rules to a filter you already use. **Save to game** writes it into the game's filter folder.
- **Item check hotkey**: copy an item in the game (Ctrl+C), press the hotkey (Ctrl+Shift+D by default), and a small window shows whether it's an upgrade for your build.

**Two engines**

- **Stable engine** runs Path of Building 2 exactly as its community released it. **Beta engine** runs PoB2's newest development version plus our own calculations for what it can't read yet, kept current with each game patch. Switch any time in the header; your build comes along.

## Screenshots

| | |
|---|---|
| <img src="docs/screenshots/guide.jpg" alt="A Maxroll leveling guide opened from a .build file: act stages, passive steps in order and gear notes" width="440"> | <img src="docs/screenshots/build-overview.jpg" alt="Build overview on the game's inventory panel, with what each item adds" width="440"> |
| Guides with stages by act | Build overview on the game's inventory panel |
| <img src="docs/screenshots/skills.jpg" alt="Skills tab with gem icons, supports and gem details" width="440"> | <img src="docs/screenshots/item-crafter.jpg" alt="Item crafter with mod tiers, rolls and what each mod adds" width="440"> |
| Skills, supports and gem details | Craft items with real mod tiers |
| <img src="docs/screenshots/ascendancies.jpg" alt="Assassin and Infiltrator ascendancies side by side" width="440"> | <img src="docs/screenshots/loot-filter.jpg" alt="Loot filter with strictness, category rules and a ground preview" width="440"> |
| Ascendancies side by side | Loot filter with a ground preview |
| <img src="docs/screenshots/your-builds.jpg" alt="Your builds: saved builds with game and planner versions" width="440"> | <img src="docs/screenshots/atlas-tree.jpg" alt="Atlas tree planner" width="440"> |
| Your builds | Atlas tree |

## Download

Get the latest version from **[Releases](https://github.com/ASCII404/poe2-build-planner/releases/latest)**:

| System | Installer | Portable (no install) |
|---|---|---|
| **Windows 10/11** (64-bit) | `Exile-Atlas_<version>_x64-setup.exe` | `Exile-Atlas_<version>_windows-x64-portable.zip`: unzip and run `Exile Atlas.exe` |
| **Linux** (x86-64) | `Exile-Atlas_<version>_amd64.deb` (Debian, Ubuntu, Mint...) | `Exile-Atlas_<version>_amd64.AppImage` (any distro: `chmod +x` and run), or `..._linux-x64-portable.tar.gz` |

Exile Atlas was called **PoE2 Build Planner** up to v0.1.2 (those downloads keep the old file names). Updating from it keeps your builds and settings: the Windows installer removes the old copy's shortcuts and Apps & features entry, and the portable download still contains `PoE2 Build Planner.exe` (the same app) so the old Update button can install it.

Everything is included: the app, the engine and Path of Building 2. The Windows installer asks nothing: it installs, finds Path of Exile 2, reads the item pictures, Atlas tree and keyword tooltips from your own game files (read-only), and starts the app. After a game patch the app reads them again by itself. Only if the game can't be found does it ask for the folder. Nothing else to install on Windows 10/11 (they already have WebView2). The `.deb` and the tarball use your system's WebKitGTK 4.1 (`sudo apt install libwebkit2gtk-4.1-0`); the AppImage brings what it needs.

Good to know:

- The downloads aren't code-signed yet, so Windows SmartScreen may say it "protected your PC". Choose **More info › Run anyway**. Check the file against `SHA256SUMS.txt` on the release page if you like.
- **Updates from inside the app**: when a new version is out, the app says so and **Update now** downloads, checks the signature, installs and restarts (Windows installer, AppImage and the portable versions; the .deb links to the download page).
- The **Atlas tree**, **support gem and item pictures** and **keyword tooltips** are made from the game's own files, so the downloads don't include them. They're **imported from your own Path of Exile 2 install** instead: the Windows installer finds the game (Steam on any drive or the standalone client) and imports them as its last step; the portable versions and the AppImage do the same on first start (Steam's folder on Linux too). If the game isn't found, the app asks for the folder. It takes under a minute. The app only reads the game's files, never changes them, and keeps the result in its own data folder. After a game patch the app imports again by itself; **Game data** in the toolbar runs it by hand.
- The app goes online for two things only: one check for a new version on GitHub when it starts, and importing a build from a link you paste.

## Ground rules

This project follows [GGG's developer policy](https://www.pathofexile.com/developer/docs): no game memory access, no client modification, no undocumented endpoints or scraping, no macros or game input, and clipboard or screen reads only on a manual key press (the item check reads the clipboard only when you press its hotkey). See section 2 of the [spec](docs/SPEC.md). The engine process makes no network requests at all: PoB's HTTP and updater modules are stubbed out in the bridge. **Save to game** only writes a `.build` file into the game's `BuildPlanner` folder, and the loot filter only writes its own `.filter` file into the game's folder (never over a filter it didn't make), each only when you press Save.

## Build from source (Windows, VS Code)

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

That installs the npm packages, downloads both pinned Path of Building 2 versions, Beta into `engine/pob2` and Stable into `engine/pob2-stable` (about 800 MB each, one time), and builds the engine host. The first build compiles LuaJIT and Tauri and takes a few minutes; later builds are quick.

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

Support gem and item pictures and the keyword glossary come from the game install the same way: `npm run extract-art -- "<your Path of Exile 2 folder>"`, then `python scripts/convert-item-art.py art-export` and `python scripts/convert-keywords.py art-export`.

The app's own **Game data** import (crates/gamedata, in Rust) produces the same files without Node or Python; from the command line: `cargo run --release -p poe2-gamedata -- "<your Path of Exile 2 folder>" <output folder>`, or `--find <output folder>` to locate the game first.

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
engine/pob2.json    The pinned PoB2 versions, Stable and Beta (downloaded into engine/pob2-stable and engine/pob2, not committed)
engine/tests/       Test fixture and the script that generates it
```

The app starts `pob-engine-host` as a child process. The host embeds LuaJIT, loads `engine/bridge.lua`, and the bridge loads PoB2 from `engine/pob2` exactly as PoB's own headless test wrapper does. The app sends requests such as `{"cmd":"load_build","pob_code":"..."}` and gets the stats back. If the engine crashes or hangs, the next request restarts it and reloads the build. Details: [engine/README.md](engine/README.md).

### Updating Path of Building 2

The app ships two PoB2s and has **Stable engine** and **Beta engine** buttons in the header to switch between them (the build comes along; the choice is kept in the app's settings). Stable is the latest PoB2 release, unchanged; Beta is a newer PoB2 development commit, with gems and fixes the release lacks, plus our own calculations. `npm run dev` and the engine tests use Beta unless `POB2_CHANNEL=stable` is set.

Change a channel's `tag`, `commit` and `version` (what PoB reports in its manifest) in `engine/pob2.json`, run `npm run fetch-pob2`, then `npm run test:engine` (and `POB2_CHANNEL=stable npm run test:engine` for Stable). Stable only ever moves to a newer Path of Building 2 release: it runs PoB2 exactly as its community built it, with none of our own rules. Beta is a newer PoB2 dev commit plus our own calculations (`engine/lua/ext_rules_*.lua`). If PoB's numbers for the test build changed on purpose, regenerate the fixture with `npm run engine:fixture` and update the expected values in `crates/engine/tests/bridge.rs`.

### Dev build and user build

The app comes in two flavours from the same code. The **user build** is what players download: it shows only what a player needs. The **dev build** also shows developer notes: which engine and commit ran, which lines the planner's own rules count ("counted by planner"), source-checkout commands, and anything else wrapped in `<DevNote>` or gated on `devInfo.show` (`src/lib/flavour.svelte.ts`). New notes meant for developers, including ones an AI assistant adds while working on the app, go behind that gate so players never see them.

- `npm run dev` is always the dev build.
- `npm run build:ui` / `npx tauri build --config src-tauri/tauri.release.conf.json` make the user build; `npm run build:ui:dev` / `npm run build:dev` make the dev build (Vite mode `devbuild`, `src-tauri/tauri.devbuild.conf.json`).
- The Release workflow builds the user build by default. A tag containing `-dev` (`v0.2.0-dev.1`), or flavour **dev** when run by hand, makes the dev build and publishes it as a pre-release, so the app's Update button never offers it to players.

### Making a release

**Update signing (once).** The app's **Update** button only installs downloads signed with the project's key. Make the key on your PC and keep the `.key` file safe (losing it means users must download the next version by hand):

```bash
npx tauri signer generate -w "$HOME/.tauri/poe2-build-planner.key"
```

Then in GitHub, **Settings › Environments › POE2** (the release job's environment), add the secrets `TAURI_SIGNING_PRIVATE_KEY` (the contents of the `.key` file), `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (the password you chose) and `TAURI_SIGNING_PUBLIC_KEY` (the contents of the `.key.pub` file). Without them, releases still build, and the Update button points to the download page instead.

Bump the version in `package.json`, `src-tauri/tauri.conf.json` and `Cargo.toml`, add `docs/release-notes/vX.Y.Z.md`, then push a tag:

```bash
git tag v0.2.0 && git push origin v0.2.0
```

The [Release workflow](.github/workflows/release.yml) builds on Windows and Ubuntu 22.04, bundles the engine host and trimmed copies of both pinned PoB2s, Stable and Beta (Lua source, data and licence; about 55 MB each instead of 800), leaves out anything extracted from game files, installs each package and checks that the app starts its engine, then publishes the installers, portable archives and `SHA256SUMS.txt`. To build the same locally: `npm run fetch-pob2`, `npm run fetch-tree-art`, `cargo build --release -p pob-engine --features host --bin pob-engine-host`, `node scripts/stage-release.mjs`, `npx tauri build --config src-tauri/tauri.release.conf.json`, `node scripts/collect-release.mjs`.

## Roadmap

- **Desktop app (Tauri 2):** the main app, above. Next: more of the game companion (a leveling overlay, a home dashboard), undo, jewels, rune and socket editing.
- **Sync server:** a thin relay for accounts, QR-code device pairing, build storage and live sync. No calculations.
- **Phone app (later):** edits plans and shows stats computed by the PC.

The full design is in [docs/SPEC.md](docs/SPEC.md).

## Credits

- **[Path of Building Community (PoE2)](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2)** does every calculation. MIT licence, Copyright (c) 2016 David Gowor. Release builds include a trimmed copy with its full licence and third-party notices (`engine/pob2/LICENSE.md`); source checkouts download it at setup.
- **Grinding Gear Games** for Path of Exile 2 and the [official passive tree export](https://github.com/grindinggear/poe2-skilltree-export), used for the tree's art.
- **[LuaJIT](https://luajit.org)** (MIT) runs the engine; **[Tauri](https://tauri.app)**, **[Svelte](https://svelte.dev)** and **[PixiJS](https://pixijs.com)** run the app.
- **[pathofexile-dat](https://github.com/SnosMe/poe-dat-viewer)** and **[dat-schema](https://github.com/poe-tool-dev/dat-schema)** power the extractor scripts; dat-schema's table layouts (MIT) and the **oozextract** and **texture2ddecoder** crates also power the in-app Game data import.

See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md); release builds also list every bundled Rust crate and npm package with its licence.

## License

[MIT](LICENSE). Game data and art belong to Grinding Gear Games and aren't covered by this licence.
