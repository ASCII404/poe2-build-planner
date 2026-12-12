# PoE2 Live Build Planner

A Path of Exile 2 build planner that runs beside the game, notices changes to your character, recalculates stats with Path of Building 2's engine, and shows the remaining plan in the game's own Build Planner (via `.build` files).

> This product isn't affiliated with or endorsed by Grinding Gear Games in any way.

## Status

Design stage. No code yet. The full design is in [docs/SPEC.md](docs/SPEC.md).

## Planned parts

- **Engine:** Path of Building 2 run headless with LuaJIT, behind a JSON stdin/stdout bridge.
- **Server:** REST API, build storage, diffing and `.build` generation.
- **Desktop app (Tauri 2, Windows first):** tree and diff views, overlay, hotkeys, local `.build` export.
- **Phone app (later):** view, plan and diff only.

## Ground rules

This project follows GGG's developer policy (https://www.pathofexile.com/developer/docs): no game memory access, no client modification, no undocumented endpoints or scraping, no macros or game input, and clipboard or screen reads only on a manual key press. See section 2 of the spec.
