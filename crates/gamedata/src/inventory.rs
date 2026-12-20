//! The game's inventory panel art (the character's equipment screen), for the
//! Build overview: the panel with its painted slots, the flask and charm
//! slots, the weapon set tabs and the frames of extra slots.
//!
//! Each picture is a named UI image (Art/UIImages1.txt); the 4K version is
//! used when the game has one, cropped to the image's own area of its sheet.
//! Output: inventory-art/<name>.webp and inventory-art/inventory.json
//! ({name: {w, h}}).

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::path::Path;

use image::imageops;
use serde_json::{json, Value};

use crate::atlas::{parse_sprites, Sprite};
use crate::{sheet, Reader};

const DIR: &str = "Art/2DArt/UIImages/InGame/InventoryPanel/";

/// (UI image name in the game, file name here).
pub const IMAGES: &[(&str, &str)] = &[
    ("InventoryPanelUpperBackground", "panel"),
    ("InventoryPanelPotionLifeLeft", "flask-life"),
    ("InventoryPanelPotionManaRight", "flask-mana"),
    ("InventoryPanelCharmSlots3x1", "charms"),
    ("InventoryPanelCharmBlocker", "charm-blocked"),
    ("InventoryPanelRingSlot", "ring-slot"),
    ("InventorySquare", "square"),
    ("InventoryPanelWeaponSwap1Active", "set1-on"),
    ("InventoryPanelWeaponSwap1Inactive", "set1-off"),
    ("InventoryPanelWeaponSwap2Active", "set2-on"),
    ("InventoryPanelWeaponSwap2Inactive", "set2-off"),
    ("InventoryPanelWeaponSwap3Active", "set3-on"),
    ("InventoryPanelWeaponSwap3Inactive", "set3-off"),
];

fn crop(r: &mut Reader, s: &Sprite) -> Option<image::RgbaImage> {
    let im = r.texture(&s.path)?;
    // Some lists end one pixel past the sheet.
    let w = s.width.min(im.width().saturating_sub(s.top));
    let h = s.height.min(im.height().saturating_sub(s.left));
    if w == 0 || h == 0 {
        return None;
    }
    Some(imageops::crop_imm(&im, s.top, s.left, w, h).to_image())
}

/// Writes inventory-art/; returns how many pictures it made.
pub fn convert(r: &mut Reader, out: &Path) -> Result<usize, String> {
    let sprites: HashMap<String, Sprite> = match r.file("Art/UIImages1.txt") {
        Ok(Some(raw)) => parse_sprites(&raw),
        Ok(None) => HashMap::new(),
        Err(e) => {
            r.problems.push(e);
            HashMap::new()
        }
    };
    let dir = out.join("inventory-art");
    let mut made: BTreeMap<String, Value> = BTreeMap::new();
    for (name, file) in IMAGES {
        let im = [format!("{DIR}4k/{name}"), format!("{DIR}{name}")]
            .iter()
            .filter_map(|n| sprites.get(n))
            .find_map(|s| crop(r, s));
        let Some(im) = im else {
            r.problems
                .push(format!("inventory picture {name} not found"));
            continue;
        };
        sheet::save_webp(&im, &dir.join(format!("{file}.webp")))?;
        made.insert(
            file.to_string(),
            json!({ "w": im.width(), "h": im.height() }),
        );
    }
    if made.contains_key("panel") {
        sheet::write_json(&dir.join("inventory.json"), &json!(made))?;
        Ok(made.len())
    } else {
        // Without the panel the app keeps its own look.
        let _ = std::fs::remove_dir_all(&dir);
        Ok(0)
    }
}
