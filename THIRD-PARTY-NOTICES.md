# Third-party notices

Exile Atlas is MIT licensed (see `LICENSE`). It builds on, bundles or
loads the following. Release builds append a generated list of every Rust crate
and npm package compiled into the app, with its licence, at the end of the copy
shipped with the app.

## Grinding Gear Games

Path of Exile and Path of Exile 2 are trademarks of Grinding Gear Games.
This product isn't affiliated with or endorsed by Grinding Gear Games in any way.

- **Passive tree data and art**: GGG's official export,
  https://github.com/grindinggear/poe2-skilltree-export (tag 1.0.0), which GGG
  publishes for third-party tools. Bundled in release builds unchanged.
- **Skill gem icons**: come from Path of Building 2's data files (below).
- **Atlas tree, support gem art, item art and keyword texts**: copied from a
  player's own game install by the extractor scripts in this repository. They
  are **not** included in release builds.

## Path of Building Community (PoE2)

https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2. MIT licence,
Copyright (c) 2016 David Gowor. All calculations are done by its engine. Release
builds bundle trimmed copies of two versions of its Lua source and data, Stable
and Beta (pinned in `engine/pob2.json`), each with its full `LICENSE.md`,
including its own third-party notices, at `engine/pob2-stable/LICENSE.md` and
`engine/pob2/LICENSE.md`.

## Engine host and app

- **LuaJIT** (https://luajit.org), MIT, Copyright (C) 2005-2026 Mike Pall.
  Compiled into `pob-engine-host` through the `luajit-src` and `mlua` crates (MIT).
- **Tauri** (https://tauri.app), MIT or Apache-2.0.
- **Svelte** (https://svelte.dev), MIT.
- **PixiJS** (https://pixijs.com), MIT.
- **Cinzel** font (https://github.com/NDISCOVER/Cinzel), SIL Open Font License 1.1,
  Copyright 2020 The Cinzel Project Authors. Used for the Exile Atlas wordmark,
  bundled through `@fontsource/cinzel`.
- **dat-schema** (https://github.com/poe-tool-dev/dat-schema), MIT,
  Copyright (c) 2021 Alexander Drozdov. The app's **Game data** import
  carries a trimmed copy of its table layouts (and fetches the latest one).
- **oozextract** (MIT) and **texture2ddecoder** (MIT or Apache-2.0) read the
  game's compressed files and textures for the Game data import.
- **ureq**, **serde**, **flate2** and the other Rust crates listed below,
  each under its own licence (mostly MIT and/or Apache-2.0).

## Tools used only by developers (not shipped)

- **pathofexile-dat** (https://github.com/SnosMe/poe-dat-viewer), MIT, and
  **dat-schema**, used by the older extractor scripts that read a local game
  install.
