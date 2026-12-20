//! The Atlas passive tree (port of scripts/convert-atlas.py; the file choice
//! follows scripts/extract-atlas.mjs).
//!
//!   atlas/atlas.json                              nodes, groups, roots, subtrees
//!   atlas/atlas-skills(.webp/.json)               node icons
//!   atlas/atlas-skills-disabled(.webp/.json)      the same, greyed
//!   atlas/atlas-frame(.webp/.json)                node frames

use std::collections::{BTreeMap, HashMap};
use std::f64::consts::PI;
use std::path::Path;

use image::{imageops, Rgba, RgbaImage};
use regex::Regex;
use serde_json::{json, Map, Value};

use crate::items::{idx, text};
use crate::{sheet, Reader, Row, Tables};

// PoE2 passive tree orbit constants (same as the character tree; PoB2 TreeData/1_0).
const ORBIT_RADII: [f64; 10] = [
    0.0, 82.0, 162.0, 335.0, 493.0, 662.0, 846.0, 251.0, 1080.0, 1322.0,
];
const SKILLS_PER_ORBIT: [f64; 10] = [1.0, 12.0, 24.0, 24.0, 72.0, 72.0, 72.0, 24.0, 72.0, 144.0];
const ATLAS_PSG: &str = "Metadata/AtlasSkillGraphs/AtlasSkillGraph.psg";
const ATLAS_UI_ART: &str = "Atlas";
const STAT_FILES: &[&str] = &[
    "Data/statdescriptions/atlas_stat_descriptions.csd",
    "Data/statdescriptions/map_stat_descriptions.csd",
    "Data/statdescriptions/endgame_map_stat_descriptions.csd",
    "Data/statdescriptions/atlas_variant_stat_descriptions.csd",
];

fn icon_size(kind: &str) -> u32 {
    match kind {
        "keystone" => 128,
        "notable" => 96,
        _ => 64,
    }
}

struct Link {
    id: i32,
}
struct Node {
    id: i32,
    orbit: i32,
    index: i32,
    links: Vec<Link>,
}
struct Group {
    x: f32,
    y: f32,
    passives: Vec<Node>,
}

/// Layout of a .psg (from Path of Building's Export/Scripts/passivetree.lua).
fn parse_psg(data: &[u8]) -> Result<(Vec<u64>, Vec<Group>), String> {
    let mut p = 0usize;
    let mut take = |n: usize| -> Result<&[u8], String> {
        let s = data.get(p..p + n).ok_or("psg ends early")?;
        p += n;
        Ok(s)
    };
    let _version = u16::from_le_bytes(take(2)?.try_into().unwrap());
    take(11)?;
    let i32_ = |b: &[u8]| i32::from_le_bytes(b.try_into().unwrap());
    let n = i32_(take(4)?);
    let mut roots = Vec::new();
    for _ in 0..n.max(0) {
        roots.push(u64::from_le_bytes(take(8)?.try_into().unwrap()));
    }
    let mut groups = Vec::new();
    for _ in 0..i32_(take(4)?).max(0) {
        let x = f32::from_le_bytes(take(4)?.try_into().unwrap());
        let y = f32::from_le_bytes(take(4)?.try_into().unwrap());
        take(4 + 4 + 1)?; // flags, unk1, unk2
        let mut passives = Vec::new();
        for _ in 0..i32_(take(4)?).max(0) {
            let id = i32_(take(4)?);
            let orbit = i32_(take(4)?);
            let index = i32_(take(4)?);
            let mut links = Vec::new();
            for _ in 0..i32_(take(4)?).max(0) {
                let lid = i32_(take(4)?);
                take(4)?;
                links.push(Link { id: lid });
            }
            passives.push(Node {
                id,
                orbit,
                index,
                links,
            });
        }
        groups.push(Group { x, y, passives });
    }
    if p != data.len() {
        return Err(format!("psg parse stopped at {p} of {} bytes", data.len()));
    }
    Ok((roots, groups))
}

struct Variant {
    conds: Vec<String>,
    text: String,
    handlers: Vec<String>,
}
struct Desc {
    stats: Vec<String>,
    variants: Vec<Variant>,
}

fn decode_text(raw: &[u8]) -> String {
    if raw.len() >= 2 && (raw[..2] == [0xff, 0xfe] || raw[..2] == [0xfe, 0xff]) {
        let be = raw[0] == 0xfe;
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| {
                if be {
                    u16::from_be_bytes([c[0], c[1]])
                } else {
                    u16::from_le_bytes([c[0], c[1]])
                }
            })
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(raw).into_owned()
    }
}

/// English descriptions from a game stat description file.
fn read_csd(raw: &[u8]) -> Vec<Desc> {
    let text = decode_text(raw);
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let variant = Regex::new(r#"^(.*?)"(.*)"(.*)$"#).unwrap();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !lines[i].starts_with("description") {
            i += 1;
            continue;
        }
        let parse = || -> Option<(Vec<String>, usize)> {
            let head: Vec<&str> = lines.get(i + 1)?.split_whitespace().collect();
            let n: usize = head.first()?.parse().ok()?;
            let ids = head.get(1..1 + n)?.iter().map(|s| s.to_string()).collect();
            let count: usize = lines.get(i + 2)?.split_whitespace().next()?.parse().ok()?;
            Some((ids, count))
        };
        let Some((stats, count)) = parse() else {
            i += 1;
            continue;
        };
        let mut variants = Vec::new();
        for line in lines.iter().skip(i + 3).take(count) {
            if let Some(m) = variant.captures(line) {
                variants.push(Variant {
                    conds: m[1].split_whitespace().map(String::from).collect(),
                    text: m[2].to_string(),
                    handlers: m[3].split_whitespace().map(String::from).collect(),
                });
            }
        }
        out.push(Desc { stats, variants });
        i += 3 + count;
    }
    out
}

fn matches(cond: &str, v: f64) -> bool {
    let num = |s: &str| s.parse::<f64>().ok();
    if cond == "#" {
        return true;
    }
    if let Some(rest) = cond.strip_prefix('!') {
        return num(rest).map(|n| v != n).unwrap_or(false);
    }
    if let Some((lo, hi)) = cond.split_once('|') {
        let lo_ok = lo == "#" || num(lo).map(|n| v >= n).unwrap_or(false);
        let hi_ok = hi == "#" || num(hi).map(|n| v <= n).unwrap_or(false);
        return lo_ok && hi_ok;
    }
    num(cond).map(|n| v == n).unwrap_or(false)
}

fn apply(handler: &str, v: f64) -> f64 {
    match handler {
        "negate" => -v,
        "subtract_one" => v - 1.0,
        "multiply_by_ten" => v * 10.0,
        "times_twenty" => v * 20.0,
        h if h.starts_with("divide_by_one_hundred") => v / 100.0,
        h if h.starts_with("divide_by_ten") => v / 10.0,
        h if h.starts_with("divide_by_one_thousand")
            || h.starts_with("milliseconds_to_seconds") =>
        {
            v / 1000.0
        }
        h if h.starts_with("per_minute_to_per_second") => v / 60.0,
        _ => v,
    }
}

fn fmt(v: f64, spec: &str) -> String {
    let v = (v * 100.0).round() / 100.0;
    let mut s = if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        let t = format!("{v:.2}");
        t.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    if spec == "+d" && v >= 0.0 {
        s.insert(0, '+');
    }
    s
}

/// Game wording for a node's stats, like the in-game tooltip.
fn describe(descs: &[Desc], stat_values: &[(String, f64)]) -> Vec<String> {
    let mut by_stat: HashMap<&str, &Desc> = HashMap::new();
    for d in descs {
        for s in &d.stats {
            by_stat.entry(s.as_str()).or_insert(d);
        }
    }
    let values_of: HashMap<&str, f64> = stat_values.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    let placeholder = Regex::new(r"\{(\d*)(?::([^}]*))?\}").unwrap();
    let link2 = Regex::new(r"\[([^|\]]*)\|([^\]]*)\]").unwrap();
    let link1 = Regex::new(r"\[([^\]]*)\]").unwrap();
    let mut lines = Vec::new();
    let mut used = std::collections::HashSet::new();
    for (sid, _) in stat_values {
        if used.contains(sid.as_str()) {
            continue;
        }
        let Some(d) = by_stat.get(sid.as_str()) else {
            continue;
        };
        let values: Vec<f64> = d
            .stats
            .iter()
            .map(|x| values_of.get(x.as_str()).copied().unwrap_or(0.0))
            .collect();
        for s in &d.stats {
            used.insert(s.clone());
        }
        for var in &d.variants {
            if !var.conds.is_empty() && !var.conds.iter().zip(&values).all(|(c, v)| matches(c, *v))
            {
                continue;
            }
            let mut vals = values.clone();
            let mut j = 0;
            while j < var.handlers.len() {
                let name = &var.handlers[j];
                match var
                    .handlers
                    .get(j + 1)
                    .and_then(|n| n.parse::<usize>().ok())
                {
                    Some(n) if var.handlers[j + 1].chars().all(|c| c.is_ascii_digit()) => {
                        if n >= 1 && n - 1 < vals.len() {
                            vals[n - 1] = apply(name, vals[n - 1]);
                        }
                        j += 2;
                    }
                    _ => j += 1,
                }
            }
            let out = placeholder.replace_all(&var.text, |c: &regex::Captures| {
                let i: usize = c
                    .get(1)
                    .map(|m| m.as_str())
                    .filter(|s| !s.is_empty())
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                match vals.get(i) {
                    Some(v) => fmt(*v, c.get(2).map(|m| m.as_str()).unwrap_or("")),
                    None => c[0].to_string(),
                }
            });
            let out = link2.replace_all(&out, "$2");
            let out = link1.replace_all(&out, "$1");
            lines.extend(out.split("\\n").map(String::from));
            break;
        }
    }
    lines
}

pub(crate) struct Sprite {
    pub path: String,
    /// x offset in the sheet (the list calls it "top").
    pub top: u32,
    /// y offset in the sheet.
    pub left: u32,
    pub width: u32,
    pub height: u32,
}

/// Art/UIImages1.txt: `"Name" "Sheet.dds" x1 y1 x2 y2` per line (UTF-16).
pub(crate) fn parse_sprites(raw: &[u8]) -> HashMap<String, Sprite> {
    let text = if raw.len() >= 2 && raw[1] == 0 || raw.starts_with(&[0xff, 0xfe]) {
        let start = if raw.starts_with(&[0xff, 0xfe]) { 2 } else { 0 };
        let units: Vec<u16> = raw[start..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        String::from_utf8_lossy(raw).into_owned()
    };
    let line_re = Regex::new(r#"^"([^"]+)" "([^"]+)" ([^ ]+) ([^ ]+) ([^ ]+) ([^ ]+)$"#).unwrap();
    let mut out = HashMap::new();
    for line in text.trim().lines() {
        let Some(c) = line_re.captures(line.trim()) else {
            continue;
        };
        let n = |i: usize| c[i].parse::<i64>().unwrap_or(0);
        let (top, left) = (n(3), n(4));
        out.insert(
            c[1].to_string(),
            Sprite {
                path: c[2].to_string(),
                top: top.max(0) as u32,
                left: left.max(0) as u32,
                width: (n(5) - top + 1).max(0) as u32,
                height: (n(6) - left + 1).max(0) as u32,
            },
        );
    }
    out
}

fn r1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn frames_json(frames: Map<String, Value>, image: &str, im: &RgbaImage) -> Value {
    json!({ "frames": frames, "meta": { "image": image, "scale": "1", "size": { "w": im.width(), "h": im.height() } } })
}

fn grey(im: &RgbaImage) -> RgbaImage {
    let mut out = im.clone();
    for p in out.pixels_mut() {
        let [r, g, b, a] = p.0;
        // Pillow's L conversion, then blended 75% over transparent.
        let l = (r as u32 * 299 + g as u32 * 587 + b as u32 * 114) / 1000;
        let l = (l as f32 * 0.75).round() as u8;
        *p = Rgba([l, l, l, (a as f32 * 0.75).round() as u8]);
    }
    out
}

/// Writes atlas/; returns the node count (0 if the game has no Atlas layout).
pub fn convert(t: &Tables, r: &mut Reader, out: &Path) -> Result<usize, String> {
    let psg = match r.file(ATLAS_PSG) {
        Ok(Some(b)) => b,
        Ok(None) => {
            r.problems
                .push(format!("{ATLAS_PSG} isn't in this game version"));
            return Ok(0);
        }
        Err(e) => {
            r.problems.push(e);
            return Ok(0);
        }
    };
    let (roots, groups) = match parse_psg(&psg) {
        Ok(v) => v,
        Err(e) => {
            r.problems.push(format!("Atlas layout: {e}"));
            return Ok(0);
        }
    };
    let passives = t.get("PassiveSkills");
    let stats = t.get("Stats");
    let subtrees = t.get("AtlasPassiveSkillSubTrees");
    let by_graph: HashMap<i64, &Row> = passives
        .iter()
        .filter_map(|p| Some((p.get("PassiveSkillGraphId")?.as_i64()?, p)))
        .collect();
    let mut descs = Vec::new();
    for f in STAT_FILES {
        match r.file(f) {
            Ok(Some(raw)) => descs.extend(read_csd(&raw)),
            Ok(None) => {}
            Err(e) => r.problems.push(e),
        }
    }

    let out = out.join("atlas");
    let mut nodes = Vec::new();
    let mut out_groups = Map::new();
    let mut icons: Vec<(String, &'static str)> = Vec::new();
    for (gi, g) in groups.iter().enumerate() {
        out_groups.insert(
            gi.to_string(),
            json!({ "x": r1(g.x as f64), "y": r1(g.y as f64) }),
        );
        for n in &g.passives {
            let Some(row) = by_graph.get(&(n.id as i64)) else {
                continue;
            };
            let o = n.orbit.clamp(0, 9) as usize;
            let angle = 2.0 * PI * n.index as f64 / SKILLS_PER_ORBIT[o];
            let x = g.x as f64 + angle.sin() * ORBIT_RADII[o];
            let y = g.y as f64 - angle.cos() * ORBIT_RADII[o];
            let flag = |k: &str| row.get(k).and_then(Value::as_bool) == Some(true);
            let kind = if roots.contains(&(n.id as u64)) {
                "AtlasStart"
            } else if flag("IsKeystone") {
                "Keystone"
            } else if flag("IsNotable") {
                "Notable"
            } else {
                "Normal"
            };
            let mut stat_list = Vec::new();
            let mut stat_values = Vec::new();
            for (i, sid) in row
                .get("Stats")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                let Some(stat) = sid.as_u64().and_then(|s| stats.get(s as usize)) else {
                    continue;
                };
                let id = text(stat, "Id").unwrap_or("").to_string();
                let value = row
                    .get(&format!("Stat{}Value", i + 1))
                    .cloned()
                    .unwrap_or(Value::Null);
                stat_values.push((id.clone(), value.as_f64().unwrap_or(0.0)));
                stat_list.push(json!({ "id": id, "value": value }));
            }
            let text_lines = if descs.is_empty() {
                Vec::new()
            } else {
                describe(&descs, &stat_values)
            };
            let icon = text(row, "Icon_DDSFile").map(String::from);
            if let Some(icon) = &icon {
                if kind != "AtlasStart" && !icons.iter().any(|(p, _)| p == icon) {
                    icons.push((
                        icon.clone(),
                        match kind {
                            "Keystone" => "keystone",
                            "Notable" => "notable",
                            _ => "normal",
                        },
                    ));
                }
            }
            let subtree = idx(row, "AtlasSubTree")
                .and_then(|s| subtrees.get(s))
                .and_then(|s| text(s, "Id"));
            nodes.push(json!({
                "id": n.id,
                "skill_id": text(row, "Id").unwrap_or(""),
                "name": text(row, "Name").unwrap_or(""),
                "type": kind,
                "x": r1(x),
                "y": r1(y),
                "group": gi,
                "orbit": o,
                "icon": icon,
                "stat_ids": stat_list,
                "stats": text_lines,
                "subtree": subtree,
                "links": n.links.iter().map(|l| l.id).collect::<Vec<_>>(),
            }));
        }
    }

    // Icon sheets (one tree unit = one game pixel at 1080p).
    icons.sort_by_key(|(_, k)| std::cmp::Reverse(icon_size(k)));
    let cols = 16u32;
    let cell = 128u32;
    let rows = ((icons.len() as u32).div_ceil(cols)).max(1);
    let mut sheet_im = RgbaImage::from_pixel(cols * cell, rows * cell, Rgba([0, 0, 0, 0]));
    let mut dim = sheet_im.clone();
    let (mut frames, mut dim_frames) = (Map::new(), Map::new());
    for (i, (path, kind)) in icons.iter().enumerate() {
        let Some(im) = r.texture(path) else { continue };
        let size = icon_size(kind);
        let im = sheet::resize(&im, size, size);
        let (x, y) = ((i as u32 % cols) * cell, (i as u32 / cols) * cell);
        imageops::replace(&mut sheet_im, &im, x as i64, y as i64);
        imageops::replace(&mut dim, &grey(&im), x as i64, y as i64);
        let f = json!({ "frame": { "x": x, "y": y, "w": size, "h": size } });
        frames.insert(format!("atlasActive:{path}"), f.clone());
        dim_frames.insert(format!("atlasInactive:{path}"), f);
    }
    let n_icons = frames.len();
    sheet::save_webp(&sheet_im, &out.join("atlas-skills.webp"))?;
    sheet::save_webp(&dim, &out.join("atlas-skills-disabled.webp"))?;
    sheet::write_json(
        &out.join("atlas-skills.json"),
        &frames_json(frames, "atlas-skills.webp", &sheet_im),
    )?;
    sheet::write_json(
        &out.join("atlas-skills-disabled.json"),
        &frames_json(dim_frames, "atlas-skills-disabled.webp", &dim),
    )?;

    // Node frames (PassiveSkillTreeUIArt "Atlas").
    let sprites = match r.file("Art/UIImages1.txt") {
        Ok(Some(raw)) => parse_sprites(&raw),
        Ok(None) => HashMap::new(),
        Err(e) => {
            r.problems.push(e);
            HashMap::new()
        }
    };
    let frame_art = t.get("PassiveSkillTreeNodeFrameArt");
    let mut crops: Vec<(String, RgbaImage)> = Vec::new();
    if let Some(ui) = t
        .get("PassiveSkillTreeUIArt")
        .iter()
        .find(|row| text(row, "Id") == Some(ATLAS_UI_ART))
    {
        let mut sheets: BTreeMap<String, Option<RgbaImage>> = BTreeMap::new();
        for (kind, col) in [
            ("Normal", "PassiveFrame"),
            ("Notable", "NotableFrame"),
            ("Keystone", "KeystoneFrame"),
            ("AtlasStart", "AscendancyStart"),
        ] {
            let Some(row) = idx(ui, col).and_then(|i| frame_art.get(i)) else {
                continue;
            };
            for (state, key) in [
                ("normal", "Normal"),
                ("path", "CanAllocate"),
                ("alloc", "Active"),
            ] {
                let Some(s) = text(row, key).and_then(|name| sprites.get(name)) else {
                    continue;
                };
                if !sheets.contains_key(&s.path) {
                    let im = r.texture(&s.path);
                    sheets.insert(s.path.clone(), im);
                }
                let Some(sheet_im) = &sheets[&s.path] else {
                    continue;
                };
                // In UIImages lists "top" is the x offset and "left" the y offset.
                if s.top + s.width > sheet_im.width() || s.left + s.height > sheet_im.height() {
                    continue;
                }
                let crop =
                    imageops::crop_imm(sheet_im, s.top, s.left, s.width, s.height).to_image();
                crops.push((format!("atlasFrame:{kind}:{state}"), crop));
            }
        }
    }
    let fw = crops.iter().map(|(_, im)| im.width()).sum::<u32>().max(1);
    let fh = crops
        .iter()
        .map(|(_, im)| im.height())
        .max()
        .unwrap_or(1)
        .max(1);
    let mut fsheet = RgbaImage::from_pixel(fw, fh, Rgba([0, 0, 0, 0]));
    let mut fframes = Map::new();
    let mut x = 0u32;
    for (name, im) in &crops {
        imageops::replace(&mut fsheet, im, x as i64, 0);
        fframes.insert(
            name.clone(),
            json!({ "frame": { "x": x, "y": 0, "w": im.width(), "h": im.height() } }),
        );
        x += im.width();
    }
    sheet::save_webp(&fsheet, &out.join("atlas-frame.webp"))?;
    sheet::write_json(
        &out.join("atlas-frame.json"),
        &frames_json(fframes, "atlas-frame.webp", &fsheet),
    )?;

    let n = nodes.len();
    let data = json!({
        "tree_version": "atlas",
        "nodes": nodes,
        "groups": out_groups,
        "orbit_radii": ORBIT_RADII,
        "classes": [],
        "roots": roots,
        "subtrees": subtrees.iter().map(|s| json!({ "id": text(s, "Id"), "description": s.get("Description") })).collect::<Vec<_>>(),
    });
    sheet::write_json(&out.join("atlas.json"), &data)?;
    if n_icons == 0 {
        r.problems.push("no Atlas icons found".into());
    }
    Ok(n)
}
