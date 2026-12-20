# Engine bridge

The desktop app calculates builds with Path of Building 2 (PoB2), run headless.

## Pieces

- **`pob2.json`**: the two pinned PoB2s the app can switch between: Stable (a release tag) and Beta (a dev commit). `npm run fetch-pob2` downloads exactly those commits into `pob2-stable/` and `pob2/` (ignored by git). `POB2_CHANNEL=stable` makes tests and `npm run dev` use Stable.
- **`pob-engine-host`** (`crates/engine/src/bin/pob-engine-host.rs`): a small executable that embeds LuaJIT and runs `bridge.lua` with the working directory set to `pob2/src`. It gives Lua real `Inflate`/`Deflate` (zlib), which PoB build codes need and PoB's headless stubs leave empty.
- **`bridge.lua`**: sets up the headless environment the same way PoB's `src/HeadlessWrapper.lua` does, starts PoB, and then serves requests.
- **`lua/`**: pure-Lua stand-ins for PoB's native modules (`lua-utf8`), and the build-editor commands (`bridge_editor.lua`). Every `.lua` file here is preloaded by the host, so `require("name")` finds it.
- **`crates/engine/src/`**: the Rust client the app uses (`EngineService`), with timeouts and automatic restarts.

### Why LuaJIT is compiled in, and pinned

PoB2 (v0.25 and later) uses syntax that LuaJIT only gained in July 2026 (`x += 1`), so distro and older Windows LuaJIT builds can't run it. LuaJIT builds from October 2026 onward read a leading `#` as a line-number directive and reject the `#@` header line on PoB's files. We pin `luajit-src` to a September 2026 LuaJIT (`=210.7.4`), and `bridge.lua` also blanks those header lines, so newer LuaJIT versions keep working.

## Keeping up with game patches

There are two engines, and they never share our changes:

- **Stable** is Path of Building 2 exactly as its community released it: the newest release tag, nothing of ours added. It only ever moves to a newer PoB2 release.
- **Beta** is our own: a newer PoB2 dev commit plus our own calculations, the rules pack in `lua/ext_rules_tree.lua` for lines PoB2 can't read yet. New patch content we model goes here, never into Stable. The bridge knows which engine it is from `POB_ENGINE_CHANNEL`, which the app sets from the PoB2 folder.

So "the app supports a new patch" means: move Beta to a PoB2 dev commit that has it, and add rules for what PoB2 still misses; Stable follows when PoB2 publishes a release.

1. `npm run check-updates` says whether PoB2 has a newer release (Stable) or newer dev commits (Beta), and which PoE2 versions [poe2db.tw](https://poe2db.tw/us/) lists.
2. Move the pin(s) in `pob2.json`, then `npm run fetch-pob2` and the engine tests on both channels (`npm run test:engine`, `POB2_CHANNEL=stable npm run test:engine`).
3. Re-import game data (item art, Atlas, keywords) from the game install after a patch.

poe2db.tw is a reference for people: patch notes, hotfix lists and exact values, useful for checking PoB2's numbers and for writing rules-pack entries. It is not a calculation engine, it has no API, its content is CC BY-NC-SA and the game data in it belongs to Grinding Gear Games, so the app never downloads or bundles anything from it. The app's own game data comes from PoB2 and from the player's game install.

PoB2 dev after v0.26.0 turned PoE2 1.0's campaign rewards into free passives on the tree (`QuestFlagRewardPassive*`) and removed its Quest Rewards config section. On that engine `config_options` lists those passives instead (`quest_passives: true`, vars `questnode:<id>`), `set_config` takes and removes them without spending points, and the level follows PoB's per-act quest point table.

## Protocol

One JSON object per line. Requests go to the host's stdin, answers come from its stdout. Everything PoB prints goes to stderr.

On startup the bridge sends:

```json
{"event":"ready","pob_version":"0.25.0","bridge_version":1}
```

or, if PoB fails to start, `{"event":"fatal","error":"..."}` and exits.

Requests carry an `id` and a `cmd`. Answers echo the `id`:

```json
{"id":1,"cmd":"load_build","pob_code":"eJy..."}
{"id":1,"ok":true,"result":{"build":{...},"stats":{...},"sidebar":[...]}}
{"id":2,"ok":false,"error":"that doesn't look like a PoB code (decompression failed)"}
```

| Command | Fields | Result |
|---|---|---|
| `ping` | | `{"pong":true}` |
| `load_build` | `pob_code` or `pob_xml`, optional `name` | calc result |
| `calculate` | | calc result for the loaded build |
| `export_pob_code` | | `{"pob_code","pob_xml"}` |
| `new_build` | | calc result + `editor` for an empty build |
| `quit` | | `{}`, then the process exits |

Build-editor commands (`engine/lua/bridge_editor.lua`). Each editing command returns a calc result plus `editor`, the full editor state (class, ascendancy, allocated passives, points, skill groups, equipped items), so the app can redraw everything from one answer.

| Command | Fields | Result |
|---|---|---|
| `get_tree` | | nodes (position, name, stats, type, ascendancy, links), orbit groups, classes with ascendancies |
| `get_state` | | calc result + `editor` |
| `set_level` | `level` | calc result + `editor` |
| `set_class` | `class_id` | same; passives that don't connect to the new start are reset, like PoB |
| `set_ascendancy` | `ascendancy_id` (0 = none) | same |
| `toggle_node` | `node` | allocates the node and the shortest path to it, or removes it and everything depending on it |
| `set_attribute` | `node`, `index` (1 Str, 2 Dex, 3 Int) | for "+5 to any Attribute" nodes |
| `reset_tree` | | same |
| `preview_node` | `node` | path to the node and PoB's own "Allocating this will give you" lines; changes nothing |
| `list_gems` | | every gem with name, support flag, tags |
| `set_skills` | `groups: [{label?, enabled?, full_dps?, gems: [{name, level?, quality?, enabled?}]}]`, `main_group` | replaces the skill groups (groups granted by items or passives are kept) |
| `set_main_skill` | `group` | same |
| `set_full_dps` | `group`, `on` | counts the group in PoB's Full DPS (the build's combined damage), or stops counting it; works for granted groups too |
| `stat_breakdown` | `line` (a sidebar line's `line`), or `stat` (a breakdown key like `Life`, or `dps` for the main skill's full damage breakdown), or `key` (any Calcs-tab breakdown) | PoB's explanation of the number: `sections` of `{kind:"text", lines}` or `{kind:"table", label?, columns, rows}`, with `title` on composite ones; changes nothing |
| `skill_damage` | | every enabled skill group calculated as the main skill with the rest of the build as it is: `skills: [{group, name, kind, main?, full_dps?, part?, stats, minion?, minion_stats?}]`, plus `full_dps` (PoB's combined total) and `full_dps_skills` (its breakdown); changes nothing |
| `equip_item` | `text` (item text, as Ctrl+C in game copies it) or `unique` (name), optional `slot` | same |
| `unequip_item` | `slot` | same |
| `search_uniques` | `query`, optional `slot`, `limit` | matching unique items |
| `filter_info` | none | each equipped item's base and kind, with every base of that kind (for the item filter) |
| `check_item` | `text` (an item as Ctrl+C in the game copies it) | `{name, base, rarity, lines, level_req, stats, slots: [{slot, current?, changes, deltas}]}`: the item against the build in every slot it fits; changes nothing |
| `import_build_file` | `json` (a `.build` file's text), optional `level`, `steps` | calc result + `editor` + `plan` (name, author, link, description, level stages, passive steps with notes, gear notes, anything PoB couldn't match) |
| `export_build_file` | optional `name`, `author`, `description` | `{"json","file_name"}`, made by PoB's own `.build` exporter |
| `extension_rules` | | our own modifier rules (below): `rules: [{id, kind, source, example, matches, read, pob_reads, mods}]`; changes nothing |

`.build` files are the game's Build Planner format (see GGG's [developer docs](https://www.pathofexile.com/developer/docs/game)); build sites offer guides in it. Passives are allocated in the file's order (`steps` stops after the first N), skills come from the stage that contains `level` (default: the last stage), and gear slots are notes only, because the format has no item data. The app writes exported files to `Documents/My Games/Path of Exile 2/BuildPlanner` only when you press **Export to game**.

A calc result has:

- `build`: `name`, `class`, `ascendancy`, `level`, `tree_version`, `main_skill`
- `stats`: raw numbers from PoB's main output under PoB's own names (`Life`, `EnergyShield`, `Spirit`, `TotalDPS`, `CombinedDPS`, `TotalEHP`, `FireResist`, ...)
- `sidebar`: PoB's stat sidebar as `{label, value, line?, stat?}` lines (`line` set when PoB can explain it), with `{separator:true}` between groups

The spec's `apply_change` is covered by the editing commands above; the app computes stat changes by comparing results.

## Our own modifier rules (extending PoB's data)

PoB turns each line of text on passives, items and jewels into modifiers. Lines it can't read add nothing to the stats (about 600 different passive tree lines in PoB2 v0.25). `lua/pob_extensions.lua` wraps PoB's `modLib.parseMod` as soon as PoB loads it, before the tree is read, and asks the rules in `lua/ext_rules_*.lua` about **only the lines PoB couldn't read**. So a rule never changes how PoB reads a line, and once a PoB update reads a line itself, PoB's reading is used.

- A `rule` maps a line onto mechanics PoB already calculates (skill types, conditions, existing stat names). An `info` rule marks a line that changes nothing PoB calculates (pickup range, choosing a reward), so the app doesn't show it as missing.
- Don't add a rule for a mechanic PoB doesn't model (Archon, Glory, Shades, Remnants, Slow Magnitude, ...): a wrong number is worse than "not in stats".
- Each rule has an `example` from the game. `crates/engine/tests/extensions.rs` checks that every rule reads its example and that PoB alone still can't; after bumping the PoB2 pin, a failing check names the rule to delete.
- The tree data's `stat_status` and item lines' `extension` field tell the app how each line counts: `unsupported` (PoB leaves it out), `extension` (counted by our rules) or `info`.

To find lines worth a rule, run `get_tree` and look for `stat_status` entries that are `"unsupported"`.

## Rules

The engine only calculates. It never reads or writes game memory, never touches the game client, and makes no network requests: PoB's curl, socket and updater modules are stubbed out in `bridge.lua`, and `fetch-pob2` removes PoB's `first.run` file so PoB never tries to self-update.
