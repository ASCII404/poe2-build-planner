//! Item filters: the game reads `.filter` files from its own folder
//! (`My Games/Path of Exile 2`, the parent of the BuildPlanner folder), and
//! filters followed on the website from its `OnlineFilters` subfolder. The
//! app lists and reads them so a build's rules can be put on top of one, and
//! writes the result there only when the player clicks Save. Nothing else of
//! the game's is touched.

use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;

use crate::game_folder::BUILD_DIR;

pub const ONLINE_DIR: &str = "OnlineFilters";
/// Filters are text; anything bigger than this isn't one.
const MAX_FILTER_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FilterFile {
    /// File name; for a followed filter, `OnlineFilters/<file>`.
    pub name: String,
    /// The name to show: the file name without `.filter`, or a followed
    /// filter's own name from its first lines when it has one.
    pub label: String,
    pub online: bool,
    pub size: u64,
    /// Seconds since 1970.
    pub modified: u64,
    /// Written by this app (it starts with our header).
    pub ours: bool,
}

pub const HEADER: &str = "# Made by Exile Atlas";
/// The header filters had before the app was renamed: still ours.
const OLD_HEADERS: [&str; 1] = ["# Made by PoE2 Build Planner"];

/// True when a filter's first line says this app wrote it (any of its names).
fn is_ours(head: &str) -> bool {
    let head = head.trim_start_matches('\u{feff}');
    head.starts_with(HEADER) || OLD_HEADERS.iter().any(|h| head.starts_with(h))
}

/// The game's folder from the BuildPlanner folder the app writes builds to.
pub fn game_dir(build_planner: &Path) -> PathBuf {
    let is_bp = build_planner
        .file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(BUILD_DIR));
    match (is_bp, build_planner.parent()) {
        (true, Some(parent)) => parent.to_path_buf(),
        _ => build_planner.to_path_buf(),
    }
}

fn first_lines(path: &Path) -> String {
    use std::io::Read;
    let mut buf = vec![0u8; 2048];
    let n = std::fs::File::open(path).and_then(|mut f| f.read(&mut buf)).unwrap_or(0);
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

/// A followed filter's name: online filter files usually start with a
/// comment naming the filter; fall back to the file name.
fn label_from(text: &str, fallback: &str) -> String {
    for line in text.lines().take(5) {
        let l = line.trim().trim_start_matches('\u{feff}');
        if let Some(rest) = l.strip_prefix('#') {
            let rest = rest.trim();
            for key in ["name:", "Name:", "NAME:"] {
                if let Some(v) = rest.strip_prefix(key) {
                    if !v.trim().is_empty() {
                        return v.trim().to_string();
                    }
                }
            }
        }
    }
    fallback.to_string()
}

fn entry(path: &Path, name: String, online: bool) -> Option<FilterFile> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_FILTER_BYTES {
        return None;
    }
    let head = first_lines(path);
    let base = path.file_name()?.to_string_lossy().into_owned();
    let stem = base.strip_suffix(".filter").unwrap_or(&base).to_string();
    let label = if online { label_from(&head, &stem) } else { stem };
    Some(FilterFile {
        name,
        label,
        online,
        size: meta.len(),
        modified: meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0),
        ours: is_ours(&head),
    })
}

/// The `.filter` files in the game's folder, then followed online filters.
pub fn list(game: &Path) -> Vec<FilterFile> {
    let mut out = Vec::new();
    let names = |dir: &Path| -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir)
            .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect())
            .unwrap_or_default();
        v.sort_by_key(|n| n.to_lowercase());
        v
    };
    for n in names(game) {
        if n.to_lowercase().ends_with(".filter") {
            out.extend(entry(&game.join(&n), n, false));
        }
    }
    let online = game.join(ONLINE_DIR);
    for n in names(&online) {
        if n.starts_with('.') {
            continue;
        }
        out.extend(entry(&online.join(&n), format!("{ONLINE_DIR}/{n}"), true));
    }
    out
}

/// Resolves a listed name to its file, keeping it inside the game's folder
/// (or its OnlineFilters folder).
pub fn resolve(game: &Path, name: &str) -> Result<PathBuf, String> {
    let (dir, file) = match name.split_once('/') {
        Some((d, f)) if d == ONLINE_DIR => (game.join(ONLINE_DIR), f),
        Some(_) => return Err(format!("{name} isn't in the game's filter folder.")),
        None => (game.to_path_buf(), name),
    };
    if file.is_empty() || file.contains(['/', '\\', ':']) || file == "." || file == ".." {
        return Err(format!("{name} isn't a filter file name."));
    }
    Ok(dir.join(file))
}

/// A name to save a filter under: no folders or characters Windows refuses,
/// ending in `.filter`.
pub fn safe_name(name: &str) -> String {
    let mut clean: String = name
        .chars()
        .map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { '-' } else { c })
        .collect();
    clean = clean.trim().trim_matches('.').to_string();
    if clean.is_empty() {
        clean = "Exile Atlas".into();
    }
    if !clean.to_lowercase().ends_with(".filter") {
        clean.push_str(".filter");
    }
    clean
}

pub fn read(game: &Path, name: &str) -> Result<String, String> {
    let path = resolve(game, name)?;
    let meta = std::fs::metadata(&path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
    if meta.len() > MAX_FILTER_BYTES {
        return Err(format!("{} is too big to be an item filter.", path.display()));
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(text.trim_start_matches('\u{feff}').to_string())
}

#[derive(Debug, Serialize)]
pub struct WrittenFilter {
    pub name: String,
    pub path: String,
    pub folder: String,
    pub replaced: bool,
}

/// Writes a filter into the game's folder (never into OnlineFilters, which
/// the game manages).
pub fn write(game: &Path, name: &str, text: &str) -> Result<WrittenFilter, String> {
    let file = safe_name(name);
    std::fs::create_dir_all(game).map_err(|e| format!("Couldn't create {}: {e}", game.display()))?;
    let path = game.join(&file);
    let replaced = path.exists();
    if replaced && !entry(&path, file.clone(), false).is_some_and(|f| f.ours) {
        return Err(format!(
            "{file} already exists and wasn't made by this app, so it was left alone. Pick another name."
        ));
    }
    std::fs::write(&path, text).map_err(|e| format!("Couldn't write {}: {e}", path.display()))?;
    Ok(WrittenFilter {
        name: file,
        path: path.display().to_string(),
        folder: game.display().to_string(),
        replaced,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("poe2bp-filter-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(ONLINE_DIR)).unwrap();
        dir
    }

    #[test]
    fn game_dir_is_the_parent_of_build_planner() {
        let g = Path::new("/docs/My Games/Path of Exile 2");
        assert_eq!(game_dir(&g.join("BuildPlanner")), g);
        assert_eq!(game_dir(g), g);
    }

    #[test]
    fn lists_reads_and_writes_filters() {
        let g = temp("list");
        std::fs::write(g.join("NeverSink.filter"), "Show\n").unwrap();
        std::fs::write(g.join("notes.txt"), "x").unwrap();
        std::fs::write(g.join(ONLINE_DIR).join("abc123"), "#name:Followed Strict\nShow\n").unwrap();
        let files = list(&g);
        let names: Vec<_> = files.iter().map(|f| (f.name.as_str(), f.label.as_str(), f.online)).collect();
        assert_eq!(
            names,
            vec![("NeverSink.filter", "NeverSink", false), ("OnlineFilters/abc123", "Followed Strict", true)]
        );
        assert_eq!(read(&g, "OnlineFilters/abc123").unwrap(), "#name:Followed Strict\nShow\n");
        assert!(read(&g, "../secret").is_err());
        assert!(read(&g, "OnlineFilters/../x").is_err());
        assert!(read(&g, "Other/x").is_err());

        // Our own file can be replaced; someone else's can't.
        let w = write(&g, "My build", &format!("{HEADER}\nShow\n")).unwrap();
        assert_eq!((w.name.as_str(), w.replaced), ("My build.filter", false));
        assert!(list(&g).iter().any(|f| f.name == "My build.filter" && f.ours));
        assert!(write(&g, "My build.filter", &format!("{HEADER}\nHide\n")).unwrap().replaced);
        assert!(write(&g, "NeverSink", "Hide\n").is_err());
        // Filters written before the rename are still ours.
        std::fs::write(g.join("Old build.filter"), "# Made by PoE2 Build Planner\nShow\n").unwrap();
        assert!(write(&g, "Old build", &format!("{HEADER}\nHide\n")).unwrap().replaced);
        assert_eq!(std::fs::read_to_string(g.join("NeverSink.filter")).unwrap(), "Show\n");
        let _ = std::fs::remove_dir_all(&g);
    }

    #[test]
    fn safe_names_stay_in_the_folder() {
        assert_eq!(safe_name("../../x"), "-..-x.filter");
        assert_eq!(safe_name("a:b"), "a-b.filter");
        assert_eq!(safe_name(""), "Exile Atlas.filter");
        assert_eq!(safe_name("Mine.filter"), "Mine.filter");
    }
}
