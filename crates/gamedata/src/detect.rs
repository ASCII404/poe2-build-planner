//! Finding the Path of Exile 2 install (the folder with `Bundles2`).

use std::path::{Path, PathBuf};

const GAME: &str = "Path of Exile 2";

/// Is this a game folder? A picked `Bundles2` folder counts as its parent.
pub fn normalize(picked: &Path) -> Option<PathBuf> {
    let dir = if picked
        .file_name()
        .map(|n| n.eq_ignore_ascii_case("Bundles2"))
        .unwrap_or(false)
    {
        picked.parent()?.to_path_buf()
    } else {
        picked.to_path_buf()
    };
    dir.join("Bundles2")
        .join("_.index.bin")
        .is_file()
        .then_some(dir)
}

/// The `"path" "..."` entries of Steam's libraryfolders.vdf.
pub fn library_paths(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|line| {
            let mut parts = line.split('"').filter(|s| !s.trim().is_empty());
            if parts.next()? != "path" {
                return None;
            }
            Some(PathBuf::from(parts.next()?.replace("\\\\", "\\")))
        })
        .collect()
}

/// Places the game is usually installed: Steam libraries (from Steam's own
/// list), the standalone client's default folders, and common library
/// folders on every drive.
pub fn candidates(home: Option<&Path>) -> Vec<PathBuf> {
    let mut steam_roots: Vec<PathBuf> = Vec::new();
    let mut out: Vec<PathBuf> = Vec::new();
    if cfg!(windows) {
        for var in ["ProgramFiles(x86)", "ProgramFiles"] {
            if let Some(pf) = std::env::var_os(var) {
                steam_roots.push(PathBuf::from(&pf).join("Steam"));
                out.push(PathBuf::from(&pf).join("Grinding Gear Games").join(GAME));
            }
        }
        for d in b'C'..=b'Z' {
            let drive = PathBuf::from(format!("{}:\\", d as char));
            if !drive.exists() {
                continue;
            }
            for lib in [
                "SteamLibrary",
                "Steam",
                "Program Files (x86)\\Steam",
                "Program Files\\Steam",
                "Games\\Steam",
                "Games\\SteamLibrary",
            ] {
                steam_roots.push(drive.join(lib));
            }
            for p in [
                "Program Files (x86)\\Grinding Gear Games",
                "Program Files\\Grinding Gear Games",
                "Grinding Gear Games",
                "Games\\Grinding Gear Games",
                "Games",
            ] {
                out.push(drive.join(p).join(GAME));
            }
        }
    } else if let Some(home) = home {
        for r in [
            ".local/share/Steam",
            ".steam/steam",
            ".var/app/com.valvesoftware.Steam/.local/share/Steam",
        ] {
            steam_roots.push(home.join(r));
        }
    }
    let mut libs: Vec<PathBuf> = Vec::new();
    for root in &steam_roots {
        if !root.is_dir() {
            continue;
        }
        libs.push(root.clone());
        if let Ok(vdf) = std::fs::read_to_string(root.join("steamapps").join("libraryfolders.vdf"))
        {
            libs.extend(library_paths(&vdf));
        }
    }
    let mut all: Vec<PathBuf> = libs
        .iter()
        .map(|l| l.join("steamapps").join("common").join(GAME))
        .collect();
    all.extend(out);
    let mut seen = Vec::new();
    all.retain(|p| {
        let key = p.to_string_lossy().to_lowercase();
        if seen.contains(&key) {
            false
        } else {
            seen.push(key);
            true
        }
    });
    all
}

/// The first install found.
pub fn find(home: Option<&Path>) -> Option<PathBuf> {
    candidates(home).iter().find_map(|p| normalize(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_library_paths() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"S:\\\\SteamLibrary\"\n\t}\n}";
        assert_eq!(
            library_paths(vdf),
            vec![
                PathBuf::from("C:\\Program Files (x86)\\Steam"),
                PathBuf::from("S:\\SteamLibrary")
            ]
        );
    }

    #[test]
    fn a_picked_bundles2_folder_means_its_parent() {
        let dir = std::env::temp_dir().join(format!("poe2gd-detect-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Bundles2")).unwrap();
        std::fs::write(dir.join("Bundles2").join("_.index.bin"), b"x").unwrap();
        assert_eq!(normalize(&dir.join("Bundles2")), Some(dir.clone()));
        assert_eq!(normalize(&dir), Some(dir.clone()));
        assert_eq!(normalize(&dir.join("nope")), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
