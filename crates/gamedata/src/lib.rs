//! Game data for the planner, from the player's own Path of Exile 2 install.
//!
//! Some of what the planner shows isn't published by GGG or shipped with Path
//! of Building: item and support gem pictures, the Atlas passive tree and the
//! game's keyword explanations. They are in the game's own files, so the app
//! reads them from the player's install, on request, and keeps the result in
//! its data folder. Reading is strictly read-only: nothing in the game folder
//! is changed, the running game is never touched, and nothing is sent anywhere.
//!
//! Output (the same files the dev scripts make in `public/`):
//!   atlas/atlas.json + atlas-skills, atlas-skills-disabled, atlas-frame sheets
//!   item-art/items.webp/.json, gem-art/gem-items.webp/.json, keywords.json,
//!   inventory-art/ (the game's inventory panel),
//!   info.json (what was imported, when, from where)

pub mod atlas;
pub mod bundle;
pub mod dat;
pub mod dds;
pub mod detect;
pub mod inventory;
pub mod items;
pub mod keywords;
pub mod sheet;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use image::RgbaImage;
use serde::Serialize;

pub use dat::{Row, Schema};

/// The layout of just the tables we read, as of when the app was built.
/// The app prefers the latest layout from dat-schema's GitHub release when
/// it can get it, since game patches move columns around.
pub const BUNDLED_SCHEMA: &str = include_str!("../dat-schema-trimmed.json");

/// Every table the import reads.
pub const TABLES: &[&str] = &[
    // items and gems
    "BaseItemTypes",
    "ItemClasses",
    "ItemVisualIdentity",
    "SkillGems",
    "UniqueStashLayout",
    "Words",
    // keyword glossary
    "KeywordPopups",
    // Atlas tree
    "PassiveSkillTrees",
    "PassiveSkills",
    "Stats",
    "AtlasPassiveSkillSubTrees",
    "PassiveSkillTreeUIArt",
    "PassiveSkillTreeNodeFrameArt",
];

const TABLE_DIR: &str = "Data/Balance";

/// Somewhere to read game files from by their path in the game
/// (`Data/Balance/Words.datc64`).
pub trait GameFiles {
    fn read(&mut self, path: &str) -> Result<Option<Vec<u8>>, String>;
}

/// Files already copied out (the dev scripts' `art-export/files` folder).
/// Used by tests and the command-line tool.
pub struct ExportDir(pub PathBuf);

impl GameFiles for ExportDir {
    fn read(&mut self, path: &str) -> Result<Option<Vec<u8>>, String> {
        let p = path.split('/').fold(self.0.clone(), |p, part| p.join(part));
        match std::fs::read(&p) {
            Ok(b) => Ok(Some(b)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", p.display())),
        }
    }
}

/// The tables, read once.
#[derive(Default)]
pub struct Tables(HashMap<String, Vec<Row>>);

impl Tables {
    /// A table's rows (empty if it couldn't be read).
    pub fn get(&self, name: &str) -> &[Row] {
        self.0.get(name).map(|v| v.as_slice()).unwrap_or(&[])
    }
}

/// Reads tables and textures, noting what went wrong.
pub struct Reader<'a> {
    files: &'a mut dyn GameFiles,
    schema: &'a Schema,
    pub problems: Vec<String>,
}

impl<'a> Reader<'a> {
    pub fn new(files: &'a mut dyn GameFiles, schema: &'a Schema) -> Self {
        Self {
            files,
            schema,
            problems: Vec::new(),
        }
    }

    pub fn file(&mut self, path: &str) -> Result<Option<Vec<u8>>, String> {
        self.files.read(path)
    }

    /// Reads these tables; one the game or the layout lacks is empty (and noted).
    pub fn tables(&mut self, names: &[&str]) -> Tables {
        let mut out = Tables::default();
        for name in names {
            let rows = match self.files.read(&format!("{TABLE_DIR}/{name}.datc64")) {
                Ok(Some(bytes)) => dat::read_table(self.schema, name, &bytes).unwrap_or_else(|e| {
                    self.problems.push(format!("table {name}: {e}"));
                    Vec::new()
                }),
                Ok(None) => {
                    self.problems
                        .push(format!("table {name} isn't in this game version"));
                    Vec::new()
                }
                Err(e) => {
                    self.problems.push(format!("table {name}: {e}"));
                    Vec::new()
                }
            };
            out.0.insert(name.to_string(), rows);
        }
        out
    }

    /// A texture, following the game's `*Other/Path.dds` redirects.
    pub fn texture(&mut self, path: &str) -> Option<RgbaImage> {
        let mut path = path.to_string();
        for _ in 0..4 {
            let bytes = match self.files.read(&path) {
                Ok(Some(b)) => b,
                Ok(None) => return None,
                Err(e) => {
                    self.problems.push(e);
                    return None;
                }
            };
            if bytes.first() == Some(&b'*') {
                path = String::from_utf8_lossy(&bytes[1..])
                    .trim()
                    .trim_end_matches('\0')
                    .to_string();
                continue;
            }
            return match dds::decode(&bytes) {
                Ok(im) => Some(im),
                Err(e) => {
                    self.problems.push(format!("{path}: {e}"));
                    None
                }
            };
        }
        None
    }
}

/// What an import made.
#[derive(Debug, Clone, Serialize, Default)]
pub struct Summary {
    pub gems: usize,
    pub bases: usize,
    pub uniques: usize,
    pub keywords: usize,
    pub atlas_nodes: usize,
    /// Inventory panel pictures (0: none, the app keeps its own look).
    pub inventory: usize,
    pub problems: Vec<String>,
}

/// Progress for the UI: a short step name and how far along (0..1).
pub type Progress<'a> = &'a mut dyn FnMut(&str, f32);

/// Reads everything and writes the app's files into `out` (replacing what was
/// there only once all of it is done).
pub fn import(
    files: &mut dyn GameFiles,
    schema: &Schema,
    out: &Path,
    progress: Progress,
) -> Result<Summary, String> {
    let tmp = out.with_extension("partial");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| format!("Couldn't create {}: {e}", tmp.display()))?;
    let mut r = Reader::new(files, schema);
    let mut summary = Summary::default();

    progress("Reading the game's tables", 0.02);
    let t = r.tables(TABLES);
    if t.get("BaseItemTypes").is_empty() && t.get("PassiveSkills").is_empty() {
        return Err(format!(
            "Couldn't read the game's tables ({}). The game may have changed its file layout; try again after updating the app.",
            r.problems.join("; ")
        ));
    }
    progress("Keyword explanations", 0.08);
    summary.keywords = keywords::convert(&t, &tmp)?;
    progress("Item and gem pictures", 0.1);
    let (gems, bases, uniques) = items::convert(&t, &mut r, &tmp, &mut |f| {
        progress("Item and gem pictures", 0.1 + 0.7 * f)
    })?;
    summary.gems = gems;
    summary.bases = bases;
    summary.uniques = uniques;
    progress("Atlas tree", 0.82);
    summary.atlas_nodes = atlas::convert(&t, &mut r, &tmp)?;
    progress("Inventory panel", 0.9);
    summary.inventory = inventory::convert(&mut r, &tmp)?;
    summary.problems = r.problems.clone();
    progress("Saving", 0.98);
    sheet::write_json(
        &tmp.join("info.json"),
        &serde_json::json!({ "summary": summary }),
    )?;
    let _ = std::fs::remove_dir_all(out);
    std::fs::rename(&tmp, out)
        .map_err(|e| format!("Couldn't move the files into {}: {e}", out.display()))?;
    progress("Done", 1.0);
    Ok(summary)
}
