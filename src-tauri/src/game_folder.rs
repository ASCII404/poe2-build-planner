//! Finding the folder the game reads Build Planner files from.
//!
//! The game keeps its files in `My Games/Path of Exile 2` inside the user's
//! Documents folder (GGG's developer docs: `.../Path of Exile 2/BuildPlanner`).
//! Documents comes from the OS, so a moved or OneDrive-redirected Documents
//! folder is followed. On Linux the game runs under Proton, so its Documents
//! is inside a Steam prefix (`steamapps/compatdata/<id>/pfx/...`). Anyone can
//! also pick the folder by hand; that choice is kept in the app's settings.

use std::path::{Path, PathBuf};

use serde::Serialize;

/// Path of Exile 2's Steam app id: its Proton prefix is checked first.
const POE2_STEAM_APP: &str = "2694490";
const GAME_DIR: [&str; 2] = ["My Games", "Path of Exile 2"];
pub const BUILD_DIR: &str = "BuildPlanner";

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FolderInfo {
    /// The BuildPlanner folder files are written to, when known.
    pub path: Option<String>,
    /// "custom" (picked by hand), "documents" or "steam" (Proton prefix).
    pub source: Option<String>,
    /// The game's folder exists there (or the picked folder does).
    pub found: bool,
    /// Where it was looked for, for the "not found" message.
    pub looked_in: Vec<String>,
}

/// `<documents>/My Games/Path of Exile 2`.
fn game_dir_in(documents: &Path) -> PathBuf {
    GAME_DIR.iter().fold(documents.to_path_buf(), |p, part| p.join(part))
}

/// Steam library folders: the default ones plus those listed in
/// `steamapps/libraryfolders.vdf` (the game's prefix lives in its library).
fn steam_libraries(home: &Path) -> Vec<PathBuf> {
    let roots = [
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
    ];
    let mut libs: Vec<PathBuf> = Vec::new();
    let mut add = |p: PathBuf| {
        if !libs.contains(&p) {
            libs.push(p);
        }
    };
    for root in roots {
        if !root.is_dir() {
            continue;
        }
        add(root.clone());
        if let Ok(vdf) = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
            for path in library_paths(&vdf) {
                add(PathBuf::from(path));
            }
        }
    }
    libs
}

/// The `"path"  "..."` entries of a libraryfolders.vdf file.
fn library_paths(vdf: &str) -> Vec<String> {
    vdf.lines()
        .filter_map(|line| {
            let mut parts = line.split('"').filter(|s| !s.trim().is_empty());
            if parts.next()? != "path" {
                return None;
            }
            Some(parts.next()?.replace("\\\\", "\\"))
        })
        .collect()
}

/// Game folders inside Steam's Proton prefixes, Path of Exile 2's own first.
fn proton_game_dirs(home: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for lib in steam_libraries(home) {
        let compat = lib.join("steamapps/compatdata");
        let mut ids: Vec<String> = std::fs::read_dir(&compat)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        ids.sort_by_key(|id| id != POE2_STEAM_APP);
        for id in ids {
            let docs = compat.join(id).join("pfx/drive_c/users/steamuser/Documents");
            out.push(game_dir_in(&docs));
        }
    }
    out
}

/// A folder someone picked: the BuildPlanner folder itself, or the game's
/// folder (then files go into its BuildPlanner folder).
pub fn normalize_choice(picked: &Path) -> PathBuf {
    let name = picked.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if name == BUILD_DIR.to_lowercase() {
        picked.to_path_buf()
    } else if name == "path of exile 2" || picked.join(BUILD_DIR).is_dir() {
        picked.join(BUILD_DIR)
    } else {
        picked.to_path_buf()
    }
}

/// Where Build Planner files go: the picked folder, else the first place the
/// game's folder exists (Documents, then Proton prefixes on Linux).
pub fn resolve(custom: Option<PathBuf>, documents: Option<PathBuf>, home: Option<PathBuf>) -> FolderInfo {
    if let Some(dir) = custom {
        let found = dir.is_dir() || dir.parent().is_some_and(|p| p.is_dir());
        return FolderInfo {
            path: Some(dir.display().to_string()),
            source: Some("custom".into()),
            found,
            looked_in: vec![dir.display().to_string()],
        };
    }
    let mut candidates: Vec<(PathBuf, &str)> = Vec::new();
    if let Some(docs) = documents {
        candidates.push((game_dir_in(&docs), "documents"));
    }
    if cfg!(target_os = "linux") {
        if let Some(home) = home {
            candidates.extend(proton_game_dirs(&home).into_iter().map(|d| (d, "steam")));
        }
    }
    let looked_in: Vec<String> = candidates.iter().take(4).map(|(d, _)| d.display().to_string()).collect();
    match candidates.iter().find(|(d, _)| d.is_dir()) {
        Some((dir, source)) => FolderInfo {
            path: Some(dir.join(BUILD_DIR).display().to_string()),
            source: Some((*source).into()),
            found: true,
            looked_in,
        },
        None => FolderInfo {
            path: candidates.first().map(|(d, _)| d.join(BUILD_DIR).display().to_string()),
            source: None,
            found: false,
            looked_in,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("poe2bp-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_the_game_folder_in_documents() {
        let docs = temp("docs");
        let info = resolve(None, Some(docs.clone()), None);
        assert!(!info.found);
        std::fs::create_dir_all(docs.join("My Games/Path of Exile 2")).unwrap();
        let info = resolve(None, Some(docs.clone()), None);
        assert!(info.found);
        assert_eq!(info.source.as_deref(), Some("documents"));
        assert!(info.path.unwrap().ends_with("BuildPlanner"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn finds_the_game_folder_in_a_proton_prefix() {
        let home = temp("home");
        let lib = home.join("games/SteamLibrary");
        std::fs::create_dir_all(home.join(".local/share/Steam/steamapps")).unwrap();
        std::fs::write(
            home.join(".local/share/Steam/steamapps/libraryfolders.vdf"),
            format!("\"libraryfolders\"\n{{\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n", lib.display()),
        )
        .unwrap();
        let game = lib.join("steamapps/compatdata/2694490/pfx/drive_c/users/steamuser/Documents/My Games/Path of Exile 2");
        std::fs::create_dir_all(&game).unwrap();
        let info = resolve(None, Some(home.join("Documents")), Some(home.clone()));
        assert!(info.found, "{info:?}");
        assert_eq!(info.source.as_deref(), Some("steam"));
        assert_eq!(info.path.unwrap(), game.join("BuildPlanner").display().to_string());
    }

    #[test]
    fn a_picked_folder_wins_and_is_normalized() {
        let base = temp("pick");
        let game = base.join("Path of Exile 2");
        std::fs::create_dir_all(&game).unwrap();
        assert_eq!(normalize_choice(&game), game.join("BuildPlanner"));
        assert_eq!(normalize_choice(&game.join("BuildPlanner")), game.join("BuildPlanner"));
        let info = resolve(Some(game.join("BuildPlanner")), None, None);
        assert!(info.found);
        assert_eq!(info.source.as_deref(), Some("custom"));
    }

    #[test]
    fn reads_steam_library_paths() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"/home/me/.local/share/Steam\"\n\t\t\"label\"\t\t\"\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"/mnt/games/SteamLibrary\"\n\t}\n}";
        assert_eq!(library_paths(vdf), vec!["/home/me/.local/share/Steam", "/mnt/games/SteamLibrary"]);
    }
}
