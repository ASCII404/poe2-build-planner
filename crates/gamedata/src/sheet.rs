//! Resizing, sprite sheets and writing files.

use std::collections::BTreeMap;
use std::path::Path;

use image::imageops::{self, FilterType};
use image::{Rgba, RgbaImage};
use serde_json::Value;

/// Lanczos resize with premultiplied alpha (like Pillow), so transparent
/// edges don't turn dark.
pub fn resize(im: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    if im.width() == w && im.height() == h {
        return im.clone();
    }
    let mut pre = im.clone();
    for p in pre.pixels_mut() {
        let a = p[3] as u32;
        for c in 0..3 {
            p[c] = ((p[c] as u32 * a + 127) / 255) as u8;
        }
    }
    let mut out = imageops::resize(&pre, w.max(1), h.max(1), FilterType::Lanczos3);
    for p in out.pixels_mut() {
        let a = p[3] as u32;
        if a > 0 {
            for c in 0..3 {
                p[c] = ((p[c] as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    out
}

/// Saves as lossless WebP.
pub fn save_webp(im: &RgbaImage, path: &Path) -> Result<(), String> {
    let mut buf = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut buf)
        .encode(
            im.as_raw(),
            im.width(),
            im.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|e| format!("Couldn't encode {}: {e}", path.display()))?;
    write(path, &buf)
}

pub fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("Couldn't create {}: {e}", dir.display()))?;
    }
    std::fs::write(path, bytes).map_err(|e| format!("Couldn't write {}: {e}", path.display()))
}

pub fn write_json(path: &Path, v: &Value) -> Result<(), String> {
    write(path, serde_json::to_string(v).unwrap().as_bytes())
}

/// Shelf packing, tallest first (same as scripts/convert-item-art.py).
/// Returns each key's position and the sheet's height.
pub fn pack(
    images: &BTreeMap<String, RgbaImage>,
    width: u32,
) -> (BTreeMap<String, (u32, u32)>, u32) {
    let mut order: Vec<&String> = images.keys().collect();
    order.sort_by(|a, b| {
        let (ia, ib) = (&images[*a], &images[*b]);
        ib.height()
            .cmp(&ia.height())
            .then(ib.width().cmp(&ia.width()))
            .then(a.cmp(b))
    });
    let (mut x, mut y, mut shelf) = (0u32, 0u32, 0u32);
    let mut out = BTreeMap::new();
    for key in order {
        let im = &images[key];
        if x + im.width() > width {
            x = 0;
            y += shelf + 1;
            shelf = 0;
        }
        out.insert(key.clone(), (x, y));
        x += im.width() + 1;
        shelf = shelf.max(im.height());
    }
    (out, y + shelf)
}

/// Packs images into one sheet: `<name>.webp` and `<name>.json` with
/// `extra` plus `icons: { key: [x, y] }` (or `[x, y, w, h]` with sizes).
pub fn save_sheet(
    images: &BTreeMap<String, RgbaImage>,
    folder: &Path,
    name: &str,
    mut extra: serde_json::Map<String, Value>,
    sizes: bool,
) -> Result<(), String> {
    const SHEET_W: u32 = 2048;
    let (coords, height) = pack(images, SHEET_W);
    let mut sheet = RgbaImage::from_pixel(SHEET_W, height.max(1), Rgba([0, 0, 0, 0]));
    let mut icons = serde_json::Map::new();
    for (key, (x, y)) in &coords {
        let im = &images[key];
        imageops::replace(&mut sheet, im, *x as i64, *y as i64);
        let v = if sizes {
            serde_json::json!([x, y, im.width(), im.height()])
        } else {
            serde_json::json!([x, y])
        };
        icons.insert(key.clone(), v);
    }
    save_webp(&sheet, &folder.join(format!("{name}.webp")))?;
    extra.insert("icons".into(), Value::Object(icons));
    write_json(&folder.join(format!("{name}.json")), &Value::Object(extra))
}
