//! Item and gem pictures (port of scripts/convert-item-art.py, with the
//! texture choice from scripts/extract-art.mjs).
//!
//!   gem-art/gem-items.webp/.json  gem art, 64 px cells, gem name -> art path
//!   item-art/items.webp/.json     item pictures (~44 px per inventory cell),
//!                                 base and unique names -> art path

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use image::RgbaImage;
use regex::Regex;
use serde_json::{json, Map, Value};

use crate::{sheet, Reader, Row, Tables};

const GEM_CELL: u32 = 64;
const ITEM_SCALE: f64 = 0.42; // game art is ~104 px per inventory cell

pub fn idx(row: &Row, key: &str) -> Option<usize> {
    row.get(key)?.as_u64().map(|v| v as usize)
}

pub fn text<'a>(row: &'a Row, key: &str) -> Option<&'a str> {
    row.get(key)?.as_str().filter(|s| !s.is_empty())
}

/// Returns (gems, bases, uniques) with art.
pub fn convert(
    t: &Tables,
    r: &mut Reader,
    out: &Path,
    progress: &mut dyn FnMut(f32),
) -> Result<(usize, usize, usize), String> {
    let bases = t.get("BaseItemTypes");
    let visuals = t.get("ItemVisualIdentity");
    let classes = t.get("ItemClasses");
    let words = t.get("Words");
    let dds = |visual: Option<usize>| {
        visual
            .and_then(|v| visuals.get(v))
            .and_then(|row| text(row, "DDSFile"))
    };

    // Item classes the planner shows: gear, flasks, charms, jewels and gems.
    let wanted_class = Regex::new(
        r"(?i)amulet|ring|belt|glove|boot|body|armour|helmet|shield|buckler|quiver|bow|wand|staff|mace|sword|axe|dagger|claw|spear|flail|sceptre|focus|talisman|flask|charm|jewel|gem|trap",
    )
    .unwrap();
    let extra_base = Regex::new(r"(?i)/Incursion/(Arm|Leg)\d|/AssassinCoins/").unwrap();
    let gem_bases: BTreeSet<usize> = t
        .get("SkillGems")
        .iter()
        .filter_map(|g| idx(g, "BaseItemType"))
        .collect();

    // What to load: gem art, gear base art, unique art.
    let mut gem_list: Vec<(String, String)> = Vec::new(); // (gem name, path)
    let mut base_list: Vec<(String, String)> = Vec::new();
    for &i in &gem_bases {
        let Some(base) = bases.get(i) else { continue };
        if let (Some(name), Some(path)) = (text(base, "Name"), dds(idx(base, "ItemVisualIdentity")))
        {
            gem_list.push((name.to_string(), path.to_string()));
        }
    }
    // The dev extractor copied the art of wanted item classes, uniques and
    // gems; any base that shares one of those pictures gets it too.
    let mut wanted: BTreeSet<&str> = BTreeSet::new();
    for (i, base) in bases.iter().enumerate() {
        let cls = idx(base, "ItemClass").and_then(|c| classes.get(c));
        let cls_name = cls
            .map(|c| {
                format!(
                    "{} {}",
                    text(c, "Id").unwrap_or(""),
                    text(c, "Name").unwrap_or("")
                )
            })
            .unwrap_or_default();
        // Transcendent Limbs and Prospero's Coins: their classes have
        // names of their own, so match them by base id.
        let extra = text(base, "Id").is_some_and(|id| extra_base.is_match(id));
        if gem_bases.contains(&i) || wanted_class.is_match(&cls_name) || extra {
            if let Some(p) = dds(idx(base, "ItemVisualIdentity")) {
                wanted.insert(p);
            }
        }
    }
    for u in t.get("UniqueStashLayout") {
        if u.get("IsAlternateArt").and_then(Value::as_bool) != Some(true) {
            if let Some(p) = dds(idx(u, "ItemVisualIdentityKey")) {
                wanted.insert(p);
            }
        }
    }
    for (i, base) in bases.iter().enumerate() {
        if gem_bases.contains(&i) {
            continue;
        }
        let Some(name) = text(base, "Name") else {
            continue;
        };
        if let Some(path) = dds(idx(base, "ItemVisualIdentity"))
            .filter(|p| p.starts_with("Art/2DItems/") && wanted.contains(p))
        {
            base_list.push((name.to_string(), path.to_string()));
        }
    }
    let mut unique_list: Vec<(String, String)> = Vec::new();
    for u in t.get("UniqueStashLayout") {
        if u.get("IsAlternateArt").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let name = idx(u, "WordsKey")
            .and_then(|w| words.get(w))
            .and_then(|w| text(w, "Text"));
        if let (Some(name), Some(path)) = (name, dds(idx(u, "ItemVisualIdentityKey"))) {
            unique_list.push((name.to_string(), path.to_string()));
        }
    }

    let total = (gem_list.len() + base_list.len() + unique_list.len()).max(1) as f32;
    let mut done = 0f32;
    let mut cache: BTreeMap<String, Option<RgbaImage>> = BTreeMap::new();
    let mut load = |r: &mut Reader, path: &str| -> Option<RgbaImage> {
        if !cache.contains_key(path) {
            let im = r.texture(path);
            cache.insert(path.to_string(), im);
        }
        cache[path].clone()
    };

    // Gems
    let mut gem_images: BTreeMap<String, RgbaImage> = BTreeMap::new();
    let mut gem_names = Map::new();
    for (name, path) in &gem_list {
        done += 1.0;
        progress(done / total);
        if !gem_images.contains_key(path) {
            let Some(im) = load(r, path) else { continue };
            gem_images.insert(path.clone(), sheet::resize(&im, GEM_CELL, GEM_CELL));
        }
        gem_names.entry(name.clone()).or_insert_with(|| json!(path));
    }
    let mut extra = Map::new();
    extra.insert("cell".into(), json!(GEM_CELL));
    extra.insert("names".into(), Value::Object(gem_names.clone()));
    sheet::save_sheet(&gem_images, &out.join("gem-art"), "gem-items", extra, false)?;

    // Items
    let mut item_images: BTreeMap<String, RgbaImage> = BTreeMap::new();
    let mut add = |r: &mut Reader, path: &str, images: &mut BTreeMap<String, RgbaImage>| -> bool {
        if images.contains_key(path) {
            return true;
        }
        let Some(im) = load(r, path) else {
            return false;
        };
        let w = ((im.width() as f64 * ITEM_SCALE).round() as u32).max(1);
        let h = ((im.height() as f64 * ITEM_SCALE).round() as u32).max(1);
        images.insert(path.to_string(), sheet::resize(&im, w, h));
        true
    };
    let mut base_names = Map::new();
    for (name, path) in &base_list {
        done += 1.0;
        progress(done / total);
        if add(r, path, &mut item_images) {
            base_names
                .entry(name.clone())
                .or_insert_with(|| json!(path));
        }
    }
    let mut unique_names = Map::new();
    for (name, path) in &unique_list {
        done += 1.0;
        progress(done / total);
        if add(r, path, &mut item_images) {
            unique_names
                .entry(name.clone())
                .or_insert_with(|| json!(path));
        }
    }
    let (nb, nu) = (base_names.len(), unique_names.len());
    let mut extra = Map::new();
    extra.insert("scale".into(), json!(ITEM_SCALE));
    extra.insert("bases".into(), Value::Object(base_names));
    extra.insert("uniques".into(), Value::Object(unique_names));
    sheet::save_sheet(&item_images, &out.join("item-art"), "items", extra, true)?;
    Ok((gem_names.len(), nb, nu))
}
