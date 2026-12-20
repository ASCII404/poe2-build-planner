//! Game data the downloads can't include (item and support gem pictures, the
//! Atlas tree, keyword explanations): read on request from the player's own
//! Path of Exile 2 install, read-only, and kept in the app's data folder.
//! The UI loads the files through the `gamedata://` protocol.

use std::path::{Path, PathBuf};
use std::time::Duration;

use poe2_gamedata::{bundle::Bundles, detect, Schema, BUNDLED_SCHEMA};
use serde::Serialize;
use tauri::{Emitter, Manager};

/// dat-schema's current table layouts (a public GitHub release). Game patches
/// move table columns around, so the newest layout is preferred; the copy
/// built into the app is the fallback when offline.
const SCHEMA_URL: &str =
    "https://github.com/poe-tool-dev/dat-schema/releases/download/latest/schema.min.json";

pub fn data_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path()
        .app_local_data_dir()
        .ok()
        .map(|d| d.join("game-data"))
}

#[derive(Debug, Clone, Serialize)]
pub struct GameDataStatus {
    /// Files were imported and are in use.
    pub imported: bool,
    /// The install they came from (or the one found, if nothing was imported).
    pub game_dir: Option<String>,
    pub summary: Option<serde_json::Value>,
    pub imported_at: Option<u64>,
    /// The game was patched since the import (its file index changed), so
    /// the app imports again by itself.
    pub stale: bool,
}

/// What changes when the game is patched: its file index's size and time.
fn game_fingerprint(game_dir: &Path) -> Option<String> {
    let meta = std::fs::metadata(game_dir.join("Bundles2").join("_.index.bin")).ok()?;
    let secs = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some(format!("{}-{secs}", meta.len()))
}

fn read_info(dir: &Path) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(dir.join("info.json")).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn status(app: &tauri::AppHandle, saved_game_dir: Option<String>) -> GameDataStatus {
    let info = data_dir(app).and_then(|d| read_info(&d));
    let game_dir = saved_game_dir
        .filter(|d| detect::normalize(Path::new(d)).is_some())
        .or_else(|| {
            detect::find(app.path().home_dir().ok().as_deref()).map(|p| p.display().to_string())
        });
    // Stale only when we know both: the import's fingerprint (imports made by
    // older versions have none) and the same game folder's current one.
    let stale = info.as_ref().is_some_and(|i| {
        let (Some(was), Some(dir)) = (i["game_fingerprint"].as_str(), i["game_dir"].as_str()) else {
            return false;
        };
        game_fingerprint(Path::new(dir)).is_some_and(|now| now != was)
    });
    GameDataStatus {
        imported: info.is_some(),
        stale,
        game_dir,
        summary: info.as_ref().map(|i| i["summary"].clone()),
        imported_at: info.as_ref().and_then(|i| i["imported_at"].as_u64()),
    }
}

fn latest_schema() -> Option<Schema> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .into();
    let mut res = agent
        .get(SCHEMA_URL)
        .header("User-Agent", crate::build_links::USER_AGENT)
        .call()
        .ok()?;
    let text = res
        .body_mut()
        .with_config()
        .limit(32 * 1024 * 1024)
        .read_to_string()
        .ok()?;
    let schema = Schema::from_json(&text).ok()?;
    poe2_gamedata::TABLES
        .iter()
        .all(|t| schema.has(t))
        .then_some(schema)
}

#[derive(Clone, Serialize)]
struct Progress {
    step: String,
    fraction: f32,
}

/// Imports from `game_dir` (a folder the player picked or that was found).
/// Blocking; run it off the UI thread.
pub fn import(app: &tauri::AppHandle, game_dir: &Path) -> Result<poe2_gamedata::Summary, String> {
    let out = data_dir(app).ok_or("Couldn't find the app's data folder.")?;
    import_to(&out, game_dir, &|step: &str, fraction: f32| {
        let _ = app.emit(
            "game-data-progress",
            Progress {
                step: step.to_string(),
                fraction,
            },
        );
    })
}

/// The import itself, into `out` (the app's `game-data` folder).
pub fn import_to(
    out: &Path,
    game_dir: &Path,
    send: &dyn Fn(&str, f32),
) -> Result<poe2_gamedata::Summary, String> {
    let game_dir = detect::normalize(game_dir).ok_or_else(|| {
        format!(
            "{} isn't a Path of Exile 2 folder. Pick the folder that has the game's Bundles2 folder in it.",
            game_dir.display()
        )
    })?;
    send("Getting the latest table layout", 0.0);
    let bundled = Schema::from_json(BUNDLED_SCHEMA)?;
    let latest = latest_schema();
    send("Reading the game's file index", 0.01);
    let run = |schema: &Schema| -> Result<poe2_gamedata::Summary, String> {
        let mut files = Bundles::open(&game_dir)?;
        poe2_gamedata::import(&mut files, schema, out, &mut |step, f| send(step, f))
    };
    let summary = match &latest {
        Some(schema) => run(schema).or_else(|_| run(&bundled))?,
        None => run(&bundled)?,
    };
    // Note when and from where, for the status line.
    if let Some(mut info) = read_info(out) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        info["imported_at"] = serde_json::json!(now);
        info["game_dir"] = serde_json::json!(game_dir.display().to_string());
        info["game_fingerprint"] = serde_json::json!(game_fingerprint(&game_dir));
        let _ = std::fs::write(out.join("info.json"), info.to_string());
    }
    Ok(summary)
}

/// The app's identifier (tauri.conf.json), which names its data folder.
pub const IDENTIFIER: &str = "dev.poe2buildplanner.desktop";

/// The app's local data folder without a running app (Tauri uses the OS
/// local data folder + the identifier): %LOCALAPPDATA% on Windows,
/// $XDG_DATA_HOME or ~/.local/share on Linux.
fn local_data_dir() -> Option<PathBuf> {
    let env = |k: &str| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(target_os = "windows") {
        env("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local/share")))
    }?;
    Some(base.join(IDENTIFIER))
}

fn home_dir() -> Option<PathBuf> {
    let var = if cfg!(target_os = "windows") {
        "USERPROFILE"
    } else {
        "HOME"
    };
    std::env::var_os(var)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// `--import-game-data [--if-missing] [<game folder>]`: the import without a
/// window, run by the Windows installer right after it installs the app.
/// Finds the game by itself when no folder is given. Logs to
/// `game-data-import.log` in the data folder. Returns the exit code.
pub fn headless(args: &[String]) -> i32 {
    let if_missing = args.iter().any(|a| a == "--if-missing");
    let picked = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .map(PathBuf::from);
    let Some(base) = local_data_dir() else {
        return 2;
    };
    let _ = std::fs::create_dir_all(&base);
    let log_path = base.join("game-data-import.log");
    let log = |line: &str| {
        use std::io::Write;
        println!("{line}");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
        {
            let _ = writeln!(f, "{line}");
        }
    };
    let out = base.join("game-data");
    if if_missing && read_info(&out).is_some() {
        log("Game data is already imported; nothing to do.");
        return 0;
    }
    let Some(game_dir) = picked.or_else(|| detect::find(home_dir().as_deref())) else {
        log("Path of Exile 2 wasn't found. The app will ask for the folder when it starts.");
        return 0;
    };
    log(&format!(
        "Importing game data from {} (read-only)…",
        game_dir.display()
    ));
    let last = std::cell::Cell::new(-1i32);
    match import_to(&out, &game_dir, &|step, f| {
        let pct = (f * 100.0) as i32;
        if pct / 10 != last.get() / 10 {
            last.set(pct);
            println!("{pct}% {step}");
        }
    }) {
        Ok(s) => {
            log(&format!(
                "Imported {} item pictures, {} gem pictures, {} Atlas passives and {} keyword explanations.",
                s.bases + s.uniques,
                s.gems,
                s.atlas_nodes,
                s.keywords
            ));
            0
        }
        Err(e) => {
            log(&format!(
                "The import didn't work: {e}. The app will offer it again when it starts."
            ));
            1
        }
    }
}

/// Serves `gamedata://localhost/<path>` (`http://gamedata.localhost/<path>`
/// on Windows) from the data folder.
pub fn serve(
    app: &tauri::AppHandle,
    request: &tauri::http::Request<Vec<u8>>,
) -> tauri::http::Response<Vec<u8>> {
    let respond = |status: u16, mime: &str, body: Vec<u8>| {
        tauri::http::Response::builder()
            .status(status)
            .header("Content-Type", mime)
            .header("Access-Control-Allow-Origin", "*")
            .body(body)
            .unwrap()
    };
    let raw = request.uri().path().trim_start_matches('/');
    let path = percent_decode(raw);
    if path.is_empty()
        || path
            .split(['/', '\\'])
            .any(|p| p == ".." || p.contains(':'))
    {
        return respond(400, "text/plain", b"bad path".to_vec());
    }
    let Some(dir) = data_dir(app) else {
        return respond(404, "text/plain", Vec::new());
    };
    let file = path.split('/').fold(dir, |p, part| p.join(part));
    match std::fs::read(&file) {
        Ok(bytes) => {
            let mime = match file.extension().and_then(|e| e.to_str()) {
                Some("json") => "application/json",
                Some("webp") => "image/webp",
                Some("png") => "image/png",
                _ => "application/octet-stream",
            };
            respond(200, mime, bytes)
        }
        Err(_) => respond(404, "text/plain", Vec::new()),
    }
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::percent_decode;

    #[test]
    fn fingerprint_changes_when_the_game_is_patched() {
        let g = std::env::temp_dir().join(format!("ea-fp-{}", std::process::id()));
        std::fs::create_dir_all(g.join("Bundles2")).unwrap();
        assert_eq!(super::game_fingerprint(&g), None);
        std::fs::write(g.join("Bundles2").join("_.index.bin"), b"old").unwrap();
        let before = super::game_fingerprint(&g).unwrap();
        std::fs::write(g.join("Bundles2").join("_.index.bin"), b"patched").unwrap();
        assert_ne!(super::game_fingerprint(&g).unwrap(), before);
        let _ = std::fs::remove_dir_all(&g);
    }

    #[test]
    fn identifier_matches_the_config() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(conf["identifier"], super::IDENTIFIER);
    }

    #[test]
    fn decodes_paths() {
        assert_eq!(
            percent_decode("item-art%2Fitems.json"),
            "item-art/items.json"
        );
        assert_eq!(percent_decode("atlas/atlas.json"), "atlas/atlas.json");
        assert_eq!(percent_decode("a%20b%"), "a b%");
    }
}
