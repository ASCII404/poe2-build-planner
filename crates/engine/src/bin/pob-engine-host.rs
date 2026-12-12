//! `pob-engine-host`: a tiny LuaJIT runner for `engine/bridge.lua`.
//!
//! Path of Building 2 needs a recent LuaJIT (it uses compound assignment such
//! as `x += 1`, added to LuaJIT v2.1 in 2026). There are no official LuaJIT
//! builds for Windows, so instead of asking every developer to build one we
//! embed LuaJIT (compiled from source by the `mlua` crate) in this small
//! program. The desktop app starts it as a child process and talks to it with
//! JSON lines over stdin/stdout, as described in docs/SPEC.md section 6.
//!
//! Usage:
//!   pob-engine-host --bridge <engine/bridge.lua> --pob <engine/pob2> [--lua-dir <engine/lua>]
//!
//! The host also gives Lua two functions that PoB expects from its native
//! runtime: `Inflate(data)` and `Deflate(data)` (zlib streams, as used by PoB
//! build codes).

use std::io::{Read, Write};
use std::path::PathBuf;

use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use mlua::{Lua, LuaOptions, StdLib};

struct Args {
    bridge: PathBuf,
    pob: PathBuf,
    lua_dir: Option<PathBuf>,
}

fn parse_args() -> Result<Args, String> {
    let mut bridge = None;
    let mut pob = None;
    let mut lua_dir = None;
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let mut val = || it.next().ok_or_else(|| format!("missing value for {a}"));
        match a.as_str() {
            "--bridge" => bridge = Some(PathBuf::from(val()?)),
            "--pob" => pob = Some(PathBuf::from(val()?)),
            "--lua-dir" => lua_dir = Some(PathBuf::from(val()?)),
            "--version" => {
                println!("pob-engine-host {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Args {
        bridge: bridge.ok_or("--bridge is required")?,
        pob: pob.ok_or("--pob is required")?,
        lua_dir,
    })
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    // std::path::absolute, unlike canonicalize, doesn't produce Windows
    // `\\?\` paths, which Lua can't open.
    let bridge = std::path::absolute(&args.bridge)
        .map_err(|e| format!("bridge script {}: {e}", args.bridge.display()))?;
    let pob = std::path::absolute(&args.pob)
        .map_err(|e| format!("PoB2 folder {}: {e}", args.pob.display()))?;
    let lua_dir = match args.lua_dir {
        Some(d) => std::path::absolute(&d).map_err(|e| format!("lua dir {}: {e}", d.display()))?,
        None => bridge.parent().unwrap().join("lua"),
    };
    let pob_src = pob.join("src");
    if !pob_src.join("Launch.lua").exists() {
        return Err(format!(
            "{} doesn't look like a Path of Building 2 checkout (no src/Launch.lua). Run `npm run fetch-pob2` first.",
            pob.display()
        ));
    }

    // PoB loads its files with paths relative to its src folder.
    std::env::set_current_dir(&pob_src).map_err(|e| format!("cd {}: {e}", pob_src.display()))?;

    // SAFETY: PoB needs the `jit` library, which mlua only loads in unsafe
    // mode. We only run our own bridge and the pinned PoB2 source.
    let lua = unsafe { Lua::unsafe_new_with(StdLib::ALL, LuaOptions::new()) };

    let globals = lua.globals();
    let package: mlua::Table = globals.get("package").map_err(|e| e.to_string())?;
    // Lua opens files with the C runtime, which can't handle non-ASCII
    // characters in Windows paths (e.g. a user folder with accents). So Lua
    // only ever sees paths relative to PoB's src folder, and our own modules
    // are read here in Rust and handed to Lua as preloaded modules.
    package
        .set(
            "path",
            "./?.lua;./?/init.lua;../runtime/lua/?.lua;../runtime/lua/?/init.lua",
        )
        .map_err(|e| e.to_string())?;
    package.set("cpath", "").map_err(|e| e.to_string())?;
    let preload: mlua::Table = package.get("preload").map_err(|e| e.to_string())?;
    if let Ok(entries) = std::fs::read_dir(&lua_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("lua") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|n| n.to_str()).map(str::to_owned) else {
                continue;
            };
            let code = std::fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
            let loader = lua
                .load(code)
                .set_name(format!("@{}", path.display()))
                .into_function()
                .map_err(|e| format!("{}: {e}", path.display()))?;
            preload.set(name, loader).map_err(|e| e.to_string())?;
        }
    }

    let inflate = lua
        .create_function(|lua, data: mlua::LuaString| {
            let mut out = Vec::new();
            match ZlibDecoder::new(&data.as_bytes()[..]).read_to_end(&mut out) {
                Ok(_) => Ok(Some(lua.create_string(&out)?)),
                Err(_) => Ok(None),
            }
        })
        .map_err(|e| e.to_string())?;
    let deflate = lua
        .create_function(|lua, data: mlua::LuaString| {
            let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
            enc.write_all(&data.as_bytes())
                .map_err(mlua::Error::external)?;
            let out = enc.finish().map_err(mlua::Error::external)?;
            lua.create_string(&out)
        })
        .map_err(|e| e.to_string())?;
    // Exposed under host-specific names; bridge.lua installs them over PoB's
    // stubs after PoB's own API definitions are loaded.
    globals
        .set("__host_inflate", inflate)
        .map_err(|e| e.to_string())?;
    globals
        .set("__host_deflate", deflate)
        .map_err(|e| e.to_string())?;
    // Loads a Lua file by an absolute path (read in Rust, so any path works).
    let host_load = lua
        .create_function(|lua, path: String| {
            let code =
                std::fs::read(&path).map_err(|e| mlua::Error::external(format!("{path}: {e}")))?;
            lua.load(code).set_name(format!("@{path}")).into_function()
        })
        .map_err(|e| e.to_string())?;
    globals
        .set("__host_load", host_load)
        .map_err(|e| e.to_string())?;
    globals
        .set(
            "__host_script_dir",
            bridge
                .parent()
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/"),
        )
        .map_err(|e| e.to_string())?;
    globals
        .set("__host_pob_dir", pob.to_string_lossy().replace('\\', "/"))
        .map_err(|e| e.to_string())?;

    let code = std::fs::read(&bridge).map_err(|e| format!("read {}: {e}", bridge.display()))?;
    lua.load(&code[..])
        .set_name(format!("@{}", bridge.display()))
        .exec()
        .map_err(|e| format!("bridge.lua failed: {e}"))
}

fn main() {
    if let Err(e) = run() {
        // stdout is reserved for the JSON protocol, so report on stderr and
        // also emit one JSON line so the client gets a clear reason.
        eprintln!("pob-engine-host: {e}");
        let msg = e
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n");
        println!("{{\"event\":\"fatal\",\"error\":\"{msg}\"}}");
        std::process::exit(1);
    }
}
