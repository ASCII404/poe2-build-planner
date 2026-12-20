# Exile Atlas (formerly PoE2 Live Build Planner)

A Path of Exile 2 build planner that runs beside the game, notices changes to the character, recalculates stats with Path of Building 2's engine, and shows the remaining plan in the game's own Build Planner.

> This product isn't affiliated with or endorsed by Grinding Gear Games in any way.
> (GGG requires this notice to be visible in public apps.)

---

## 1. Goals

- **Plan:** compare the current character with a goal build, with full stat calculations (DPS, defences) after each change.
- **Track:** detect changes to the character (passives, gems, gear) with as little manual work as possible.
- **Show in-game:** generate `.build` files so the game's own Build Planner shows the remaining steps on the passive tree, gem window and gear slots.
- **Overlay:** a small always-on-top window on desktop with stat changes and upgrade checks.
- **Multi-device:** Windows first. Android and iOS later as companion apps using the same UI. The phone plans the build; the PC does the calculations and writes the `.build` file.

## 2. Hard rules (GGG policy) — do not break these

The rules come from https://www.pathofexile.com/developer/docs. Breaking them can get the user's account banned.

- **Never read or write game memory, and never modify the game client or its install files.** Doing so means immediate account termination.
- **Never call undocumented endpoints or scrape pathofexile.com.** Only resources listed in the API Reference are allowed.
- **Screen and clipboard reads:** at most once per manual key press, and the user must know what the app does with the data.
- **Game log (Client.txt):** reading is allowed if the user knows what the app does with it. Never send game input in response to log changes, timers or screen reading.
- **No macros** that send input to the game.
- **Writing `.build` files** into `Documents/My Games/Path of Exile 2/BuildPlanner` is the intended use of that folder. Keep writes on demand, not constant.
- **API rules:** use the User-Agent `OAuth {clientId}/{version} (contact: {email})`, parse `X-Rate-Limit-*` headers, honour `Retry-After`, and avoid repeated 4xx errors.
- **Never ship OAuth client secrets** inside the desktop or mobile app.

## 3. Data sources

| Source | What it gives | Status |
|---|---|---|
| **Clipboard on a hotkey** | Full item text (the user hovers an item and presses Ctrl+C; the app reads it on a hotkey) | Available now |
| **Client.txt log** | Level-ups and zone changes. Use only as hints, e.g. to prompt "you levelled up, update?" | Available now |
| **Manual input** | The user clicks allocated nodes and gems in the app's tree and gem UI, or imports a PoB code | Available now |
| **Official API, `GET /character/poe2/<name>`** (scope `account:characters`) | `passives.hashes`, `passives.specialisations` (set1–set3), `passives.skill_overrides`, `passives.jewel_data`, `skills` (PoE2 gems), `jewels`, `equipment` | **Blocked:** GGG says "We are currently unable to process new applications." Design for it and add it later |
| **Currency exchange API** (public, no auth, realm `poe2`) | Hourly currency prices | Optional, for pricing upgrades |

Notes:
- Stash endpoints are PoE1-only, so the app can't scan stashes for upgrades.
- The docs don't say how quickly the character API reflects in-game changes. Measure it when access exists.

## 4. Architecture

```
┌───────────────────────────────────┐          ┌──────────────────────────────┐
│ Desktop app (Tauri 2) — PRIMARY   │  HTTPS + │ Sync server (thin relay)     │
│ - PoB2 engine, local (bundled     │  WS/SSE  │ - accounts / guest devices   │
│   LuaJIT + bridge.lua)            │◄────────►│ - QR device pairing          │
│ - all calculations + diffs        │          │ - per-device tokens          │
│ - writes .build files locally     │          │ - build storage (DB)         │
│ - overlay window, global hotkeys  │          │ - live sync (WS/SSE)         │
│ - clipboard read on hotkey        │          │ - LATER: OAuth confidential  │
│ - Client.txt tail (hints)         │          │   client + character polling │
│ - shows pairing QR code           │          │ - OPTIONAL LATER: engine for │
└───────────────────────────────────┘          │   quick phone previews       │
                                               └──────────────────────────────┘
                                                              ▲
                                                ┌─────────────┴──────────────┐
                                                │ Phone app (Tauri 2,        │
                                                │ same UI) — LATER           │
                                                │ - edits plans only         │
                                                │ - shows stats from the PC  │
                                                │   ("stats pending" when    │
                                                │   the PC is offline)       │
                                                └────────────────────────────┘
```

Flow: the phone edits the plan → the server stores it and pushes it to the paired PC → the PC recalculates with the local engine and writes the `.build` file → the PC uploads the computed stats → the server pushes them to the phone.

Principles:
- **The desktop app is the calculator.** It runs the PoB2 engine locally and is the only place that writes `.build` files. No engine hosting costs.
- **Engine behind one interface:** `calculate(build) -> stats`. It runs on the desktop; a server-side engine can be added later behind the same interface (only for quick phone previews) without the UI changing.
- **The phone only plans.** It edits builds and shows stats computed by the PC, with a "stats pending" state when the PC is offline.
- **All character input goes through one module** (`CharacterSource`) with interchangeable implementations: `ManualSource`, `ClipboardSource`, `PobCodeSource`, and later `OAuthApiSource`.
- **Portable build format:** store PoB XML or PoB codes plus our own JSON model. Nothing is tied to one device.
- **The server is a thin sync relay** and the single store for builds. It holds accounts, device pairing and build storage, and pushes changes between devices. It does no calculations.

### Device pairing

- Accounts: a normal account (email + password or magic link) **or** a guest device account, so pairing works without signing up.
- The desktop shows a QR code holding a short-lived, one-time pairing code. The phone scans it and both devices are linked to the same account.
- Each device gets its own token, which can be revoked on its own from either device.

## 5. Tech stack

| Part | Choice | Notes |
|---|---|---|
| App shell | **Tauri 2** (Rust + webview) | One codebase for Windows, macOS, Linux, Android and iOS |
| UI | TypeScript + **Svelte** (or React) | Shared by desktop and mobile |
| Passive tree rendering | **PixiJS** / WebGL canvas | Tree data comes from PoB2's tree files |
| Hotkeys | `tauri-plugin-global-shortcut` | Desktop only (not supported on mobile, which is fine) |
| Clipboard | Tauri clipboard plugin | Read only on a hotkey |
| Overlay | Tauri window: transparent, always on top, click-through toggle | Works only with the game in windowed or borderless mode |
| Server | Rust (axum) **or** Node/TypeScript (Fastify) | Pick one; TypeScript lets the server share types with the UI. Thin sync relay with WebSocket or SSE for live updates |
| Engine | **PathOfBuilding-PoE2** (MIT) run headless with **LuaJIT** as a child process of the desktop app, JSON over stdin/stdout | Bundled with the desktop app. See section 6 |
| Pairing | QR code shown on desktop, scanned by the phone | Short-lived one-time code; per-device revocable tokens |
| DB | SQLite to start, Postgres later if needed | |
| Hosting | A cheap VPS or Oracle Cloud Always Free (Linux) with Docker | Enough for a thin sync server; no engine on the server |

## 6. PoB2 engine integration

- Source: https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2 (MIT; also check the third-party licenses listed in its LICENSE.md).
- Pin a specific release or commit in `engine/pob2/`. Updating = bump the pin + re-run tests.
- PoB has `src/HeadlessWrapper.lua` (used by its test suite). **Installed releases don't include it**, so write our own `engine/bridge.lua` based on it.
- The bridge is a long-lived LuaJIT process that reads JSON requests from stdin and writes JSON responses to stdout:
  - `load_build { pob_code | pob_xml }`
  - `calculate {} -> { dps, ehp, life, es, resists, ... }`
  - `apply_change { passive_add/remove | gem_change | item_equip } -> stats delta`
  - `export_pob_code {}`
- Running headless needs a `LUA_PATH` that includes PoB's `runtime/lua/` (xml and other dependencies).
- Reference projects to study (don't copy blindly):
  - `juddisjudd/pob-mcp` — headless PoB2 in a background process, JSON-RPC.
  - `poe2-agent` crate (`src/pob.rs`) — embedding PoB2 via `mlua` in Rust.
- The desktop app bundles LuaJIT, the pinned PoB2 source and `bridge.lua`, and runs the bridge as a child process. Restart it if it crashes or times out.
- If a server-side engine is added later (optional, for quick phone previews only), use a pool of workers there with the same restart rules.

## 7. In-game Build Planner output (`.build` files)

Spec: https://www.pathofexile.com/developer/docs/game (schema version 1, **experimental**, so expect changes).

- Location (Windows): `C:/Users/<Name>/Documents/My Games/Path of Exile 2/BuildPlanner/*.build`
- Location (SteamOS): `/home/deck/.local/share/Steam/steamapps/compatdata/2315204395/pfx/drive_c/users/steamuser/Documents/My Games/Path of Exile 2/BuildPlanner`
- At least one valid file must be in the folder for the in-game Build Planner to activate.
- Each file is JSON containing one Build object:
  - `name` (required); `author`, `link`, `description`, `ascendancy` (optional)
  - `passives`: strings or `{ id, level_interval, weapon_set (0–2), additional_text }`
    - `id` is a PassiveSkills table id, e.g. `strength89`
  - `skills`: strings or `{ id, level_interval, additional_text, support_skills[] }`
    - `id` is a BaseItemTypes id, e.g. `Metadata/Items/Gems/SkillGemEarthquake`
    - Meta gems are **not** supported.
  - `inventory_slots`: `{ inventory_id (e.g. Weapon1, Ring2), slot_x, slot_y, level_interval, unique_name, additional_text }`
  - `level_interval`: a number or `[min, max]` (use it for staged plans by level)
  - `additional_text` markup: `<b>{..}`, `<i>`, `<u>`, sizes `<s>/<m>/<l>`, colours `<red>`, `<gold>`, `<rgb(r,g,b)>{..}`; tags can be nested
- GGG's docs mention a file watcher on this folder. **Untested:** whether the game reloads edited files while it's running. Test this early (milestone 3).
- GGG's own example has errors (`Gem/` vs `Gems/` paths; passive id `area_attacks25_`). **Validate all ids against the game's data tables** (via PoB2 data) before writing.
- The desktop app generates this file's contents and writes it locally. The server never generates or writes `.build` files.

## 8. Core features

1. **Import goal build** from a PoB code or poe.ninja/pobb.in link.
2. **Current character state** via manual tree/gem clicks, PoB code import, and the clipboard hotkey for items.
3. **Diff view:** current vs goal — missing passives, gem differences, gear slots — each with its stat effect.
4. **Item check (hotkey):** paste an item, see the stat change if equipped compared with the current item.
5. **Export `.build`** with only the remaining steps, plus notes like "next: take X (+Y% DPS)".
6. **Log hints:** on level-up or zone change, show "update your progress?" (never automatic game input).
7. **Overlay mode:** compact always-on-top panel with a hotkey to show or hide it and to toggle click-through.
8. **Plan on the phone:** edit the build on the phone; the paired PC recalculates, refreshes the `.build` file and sends the stats back. The phone shows "stats pending" until the PC answers.
9. **Device pairing:** scan a QR code on the desktop to link the phone; manage and revoke devices.

## 9. Server API (first draft)

The server is a thin sync relay. It stores builds and stats and pushes changes; it does no calculations.

```
# Accounts and devices
POST   /accounts                     create account (email + password or magic link)
POST   /accounts/guest               create a guest device account -> device token
POST   /pairing/codes                desktop: create a short-lived one-time code (shown as QR)
POST   /pairing/claim                phone: { code } -> device token for the same account
GET    /devices                      list paired devices
DELETE /devices/:id                  revoke a device's token

# Builds (plans)
POST   /builds                       create (from PoB code/XML)
GET    /builds                       list
GET    /builds/:id                   build, plan and latest computed stats
PUT    /builds/:id                   update the plan (phone or desktop)
PUT    /builds/:id/current           update current character state

# Stats computed by the desktop
PUT    /builds/:id/stats             desktop uploads stats/diff for a plan revision
                                     (phone shows "stats pending" until this arrives)

# Live sync
GET    /sync                         WebSocket (or SSE) stream: build changed,
                                     stats updated, device paired/revoked
```

Notes:
- Each write carries a plan revision number, so stats are always matched to the revision they were computed for.
- Item evaluation, diffing and `.build` / PoB code export run in the desktop app, not on the server.
- Auth for our own app: accounts or guest device accounts, with one revocable token per device. Separate from GGG OAuth.
- OPTIONAL LATER: `POST /builds/:id/preview` on a server-side engine, for quick phone previews when the PC is offline.

## 10. Milestones

1. **Engine bridge:** LuaJIT + pinned PoB2 + `bridge.lua`, packaged to run as a child process of the desktop app. Load a PoB code, return stats. Write tests.
2. **Thin sync server:** accounts and guest device accounts, QR pairing with one-time codes, per-device revocable tokens, build storage in SQLite, live sync over WebSocket/SSE. Docker deploy to a cheap VPS or Oracle Always Free. No engine on the server.
3. **`.build` export:** generate a valid file on the desktop, test it in-game, and test reloading while the game runs.
4. **Desktop app MVP (Tauri):** bundles the engine; import a build, tree view, diff view, export `.build` to the local folder, pair with the server and upload computed stats.
5. **Overlay + hotkeys:** clipboard item evaluation, Client.txt hints, compact overlay mode.
6. **Phone app:** same UI built for Android first, then iOS; scan the pairing QR code, edit plans, show stats from the PC ("stats pending" when the PC is offline).
7. **GGG OAuth (when registration reopens):** register the server as a **confidential client** (access tokens 28 days, refresh tokens 90 days, usually its own rate limit, HTTPS redirect on our domain). Add `OAuthApiSource` with gentle polling. Measure how quickly the API reflects changes.
8. **Optional:** server-side engine for quick phone previews when the PC is offline.

## 11. OAuth notes (for milestone 7)

- Docs: https://www.pathofexile.com/developer/docs/authorization
- **Confidential client (preferred, on our server):** any grant; HTTPS redirect on a registered domain (no localhost/IP); access 28 days, refresh 90 days.
- **Public client (desktop/mobile, avoid if possible):** Authorization Code + PKCE (S256, verifier with ≥32 bytes of entropy), local redirect `http://127.0.0.1:<port>/callback`; access 10 hours, refresh 7 days; one rate-limit pool shared with every public client; users see an "authenticity can't be verified" warning.
- Authorization codes expire after 30 s. A used refresh token is invalidated immediately, and the new one keeps the old expiry.
- Scope needed: `account:characters` (plus `account:profile`).
- GGG rejects low-effort or LLM-written applications. The human owner must write the application with a clear description of the product.
- Each registration covers one product. Ask GGG whether a server backend serving desktop and mobile clients counts as one product.
- **Open question:** the policy says desktop executables that call the API must be public clients. Our desktop app never calls GGG directly (only our server does), but confirm this design with GGG when applying.

## 12. Open questions / to test

- Does the game reload `.build` files while running?
- How fast does `/character/poe2/<name>` reflect changes (instant, on zone change, on logout)?
- PoB2 headless: which runtime Lua modules are needed (xml, utf8, curl?), and can network-dependent parts be stubbed?
- Licensing of bundled third-party pieces in PoB2 (check LICENSE.md).
- `.build` schema changes (it's marked experimental).
- Bundle size and startup time of LuaJIT + PoB2 inside the desktop installer.
- Conflict handling when the phone and the desktop edit the same plan at once (last write wins per field, or revision checks?).

## 13. References

- GGG developer docs: https://www.pathofexile.com/developer/docs
- API reference: https://www.pathofexile.com/developer/docs/reference
- Authorization: https://www.pathofexile.com/developer/docs/authorization
- Game file formats (.build): https://www.pathofexile.com/developer/docs/game
- Path of Building 2: https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2
- Tauri 2: https://v2.tauri.app
