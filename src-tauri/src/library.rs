//! "Your builds": builds the player saved in the app, one JSON file each in
//! the app's data folder (`builds/<id>.json`). Each keeps the build as a
//! Path of Building code, plus the game version (PoB's passive tree version)
//! and the planner version it was saved with, so builds from older patches
//! can be pointed out after the game and the app update.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tauri::Manager;

/// What the UI sends to save a build.
#[derive(Debug, Clone, Deserialize)]
pub struct SaveRequest {
    /// Overwrite this saved build; a new one is made without it.
    pub id: Option<String>,
    pub name: String,
    pub pob_code: String,
    /// The .build guide that was loaded with it, if any (its file's text).
    pub plan_json: Option<String>,
    /// Atlas passives (ids), kept by the UI.
    pub atlas: Option<Vec<i64>>,
    /// PoB's tree version of the build ("1_0").
    pub game_version: Option<String>,
    pub pob_version: Option<String>,
    pub class: Option<String>,
    pub ascendancy: Option<String>,
    pub level: Option<u32>,
    pub main_skill: Option<String>,
}

/// A saved build as listed (no build data).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SavedBuildInfo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub game_version: Option<String>,
    #[serde(default)]
    pub planner_version: Option<String>,
    #[serde(default)]
    pub pob_version: Option<String>,
    #[serde(default)]
    pub class: Option<String>,
    #[serde(default)]
    pub ascendancy: Option<String>,
    #[serde(default)]
    pub level: Option<u32>,
    #[serde(default)]
    pub main_skill: Option<String>,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

/// A saved build with everything needed to open it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedBuild {
    #[serde(flatten)]
    pub info: SavedBuildInfo,
    pub pob_code: String,
    #[serde(default)]
    pub plan_json: Option<String>,
    #[serde(default)]
    pub atlas: Option<Vec<i64>>,
}

pub fn library_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map(|d| d.join("builds"))
        .map_err(|_| "Couldn't find the app's data folder.".to_string())
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Ids are made here (letters, digits and dashes), so a file name can't
/// leave the folder.
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

fn file_for(dir: &Path, id: &str) -> Result<PathBuf, String> {
    if !valid_id(id) {
        return Err("That saved build doesn't exist.".into());
    }
    Ok(dir.join(format!("{id}.json")))
}

fn clean_name(name: &str) -> String {
    let name: String = name.chars().filter(|c| !c.is_control()).collect();
    let name = name.trim();
    if name.is_empty() {
        "Unnamed build".into()
    } else {
        name.chars().take(80).collect()
    }
}

fn read(path: &Path) -> Result<SavedBuild, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("Couldn't read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{} isn't a saved build: {e}", path.display()))
}

fn write(dir: &Path, build: &SavedBuild) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("Couldn't create {}: {e}", dir.display()))?;
    let path = file_for(dir, &build.info.id)?;
    let text = serde_json::to_string_pretty(build).map_err(|e| e.to_string())?;
    // Write beside it and swap, so a crash never leaves half a file.
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("Couldn't write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("Couldn't save {}: {e}", path.display()))
}

/// Saved builds, most recently saved first.
pub fn list(dir: &Path) -> Vec<SavedBuildInfo> {
    let mut out: Vec<SavedBuildInfo> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .filter_map(|p| read(&p).ok())
        .filter(|b| valid_id(&b.info.id))
        .map(|b| b.info)
        .collect();
    out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then_with(|| a.name.cmp(&b.name)));
    out
}

pub fn save(dir: &Path, req: SaveRequest, planner_version: &str) -> Result<SavedBuildInfo, String> {
    if req.pob_code.trim().is_empty() {
        return Err("There's no build to save yet.".into());
    }
    let now = now_ms();
    let existing = match &req.id {
        Some(id) => Some(read(&file_for(dir, id)?)?),
        None => None,
    };
    let id = match existing {
        Some(ref b) => b.info.id.clone(),
        None => {
            // Time-based, with a suffix if two saves land in the same millisecond.
            let mut n = 0;
            loop {
                let id = if n == 0 { format!("b{now}") } else { format!("b{now}-{n}") };
                if !dir.join(format!("{id}.json")).exists() {
                    break id;
                }
                n += 1;
            }
        }
    };
    let build = SavedBuild {
        info: SavedBuildInfo {
            id,
            name: clean_name(&req.name),
            game_version: req.game_version,
            planner_version: Some(planner_version.to_string()),
            pob_version: req.pob_version,
            class: req.class,
            ascendancy: req.ascendancy,
            level: req.level,
            main_skill: req.main_skill,
            created_at: existing.as_ref().map(|b| b.info.created_at).unwrap_or(now),
            updated_at: now,
        },
        pob_code: req.pob_code,
        plan_json: req.plan_json,
        atlas: req.atlas,
    };
    write(dir, &build)?;
    Ok(build.info)
}

pub fn load(dir: &Path, id: &str) -> Result<SavedBuild, String> {
    read(&file_for(dir, id)?)
}

pub fn rename(dir: &Path, id: &str, name: &str) -> Result<SavedBuildInfo, String> {
    let mut build = load(dir, id)?;
    build.info.name = clean_name(name);
    write(dir, &build)?;
    Ok(build.info)
}

pub fn delete(dir: &Path, id: &str) -> Result<(), String> {
    let path = file_for(dir, id)?;
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Couldn't delete {}: {e}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(name: &str) -> SaveRequest {
        SaveRequest {
            id: None,
            name: name.into(),
            pob_code: "code".into(),
            plan_json: None,
            atlas: Some(vec![1, 2]),
            game_version: Some("1_0".into()),
            pob_version: Some("0.25.0".into()),
            class: Some("Witch".into()),
            ascendancy: None,
            level: Some(90),
            main_skill: None,
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("poe2-library-test-{tag}-{}", now_ms()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn saves_lists_renames_and_deletes() {
        let dir = temp_dir("crud");
        let a = save(&dir, req("First"), "0.1.2").unwrap();
        assert_eq!(a.planner_version.as_deref(), Some("0.1.2"));
        assert_eq!(a.game_version.as_deref(), Some("1_0"));
        std::thread::sleep(std::time::Duration::from_millis(5));
        let b = save(&dir, req("  Second  "), "0.1.3").unwrap();
        assert_eq!(b.name, "Second");
        let names: Vec<_> = list(&dir).into_iter().map(|b| b.name).collect();
        assert_eq!(names, ["Second", "First"]);

        // Saving over a build keeps its id and creation time.
        std::thread::sleep(std::time::Duration::from_millis(5));
        let mut again = req("First v2");
        again.id = Some(a.id.clone());
        let a2 = save(&dir, again, "0.1.3").unwrap();
        assert_eq!(a2.id, a.id);
        assert_eq!(a2.created_at, a.created_at);
        assert_eq!(list(&dir).len(), 2);
        assert_eq!(load(&dir, &a.id).unwrap().atlas, Some(vec![1, 2]));

        assert_eq!(rename(&dir, &b.id, "").unwrap().name, "Unnamed build");
        delete(&dir, &b.id).unwrap();
        assert_eq!(list(&dir).len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn ids_stay_in_the_folder() {
        let dir = temp_dir("ids");
        assert!(load(&dir, "../settings").is_err());
        assert!(delete(&dir, "..\\x").is_err());
        assert!(rename(&dir, "", "x").is_err());
        assert!(valid_id("b1700000000000-2"));
    }
}
