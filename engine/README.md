# Engine bridge

The desktop app calculates builds with Path of Building 2 (PoB2), run headless.

## Pieces

- **`pob2.json`**: the pinned PoB2 release and commit. `npm run fetch-pob2` downloads exactly that commit into `pob2/` (ignored by git).
- **`pob-engine-host`** (`crates/engine/src/bin/pob-engine-host.rs`): a small executable that embeds LuaJIT and runs `bridge.lua` with the working directory set to `pob2/src`. It gives Lua real `Inflate`/`Deflate` (zlib), which PoB build codes need and PoB's headless stubs leave empty.
- **`bridge.lua`**: sets up the headless environment the same way PoB's `src/HeadlessWrapper.lua` does, starts PoB, and then serves requests.
- **`lua/`**: pure-Lua stand-ins for PoB's native modules (`lua-utf8`).
- **`crates/engine/src/`**: the Rust client the app uses (`EngineService`), with timeouts and automatic restarts.

### Why LuaJIT is compiled in, and pinned

PoB2 v0.25 uses syntax that LuaJIT only gained in July 2026 (`x += 1`), so distro and older Windows LuaJIT builds can't run it. LuaJIT builds from October 2026 onward read a leading `#` as a line-number directive and reject the `#@` header line on PoB's files. We pin `luajit-src` to a September 2026 LuaJIT (`=210.7.4`), and `bridge.lua` also blanks those header lines, so newer LuaJIT versions keep working.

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
| `new_build` | | calc result for an empty build |
| `quit` | | `{}`, then the process exits |

A calc result has:

- `build`: `name`, `class`, `ascendancy`, `level`, `tree_version`, `main_skill`
- `stats`: raw numbers from PoB's main output under PoB's own names (`Life`, `EnergyShield`, `Spirit`, `TotalDPS`, `CombinedDPS`, `TotalEHP`, `FireResist`, ...)
- `sidebar`: PoB's stat sidebar as `{label, value}` lines, with `{separator:true}` between groups

Not yet implemented (spec section 6): `apply_change` (passive, gem and item edits with a stat delta).

## Rules

The engine only calculates. It never reads or writes game memory, never touches the game client, and makes no network requests: PoB's curl, socket and updater modules are stubbed out in `bridge.lua`, and `fetch-pob2` removes PoB's `first.run` file so PoB never tries to self-update.
