//! The game's data tables (`.datc64`), read with the community's table layout
//! (dat-schema, https://github.com/poe-tool-dev/dat-schema). Same reading
//! rules as pathofexile-dat.

use std::collections::HashMap;

use serde_json::{json, Map, Value};

const POE2: u64 = 2; // ValidFor.PoE2 in dat-schema
const NULL_ROW: u32 = 0xfefe_fefe;

#[derive(Debug, Clone)]
struct Column {
    name: String,
    ty: String,
    array: bool,
    interval: bool,
}

/// Column layouts for the tables we read.
pub struct Schema {
    tables: HashMap<String, Vec<Column>>,
}

impl Schema {
    /// From dat-schema's `schema.min.json` (or a trimmed copy with the same shape).
    pub fn from_json(text: &str) -> Result<Self, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| format!("table layout: {e}"))?;
        let mut tables: HashMap<String, (bool, Vec<Column>)> = HashMap::new();
        for t in v["tables"].as_array().ok_or("table layout has no tables")? {
            let Some(name) = t["name"].as_str() else {
                continue;
            };
            let poe2 = t["validFor"].as_u64().unwrap_or(0) & POE2 != 0;
            if let Some((had_poe2, _)) = tables.get(name) {
                if *had_poe2 || !poe2 {
                    continue;
                }
            }
            let cols = t["columns"]
                .as_array()
                .map(|cs| {
                    cs.iter()
                        .map(|c| Column {
                            name: c["name"].as_str().unwrap_or("").to_string(),
                            ty: c["type"].as_str().unwrap_or("").to_string(),
                            array: c["array"].as_bool().unwrap_or(false),
                            interval: c["interval"].as_bool().unwrap_or(false),
                        })
                        .collect()
                })
                .unwrap_or_default();
            tables.insert(name.to_string(), (poe2, cols));
        }
        Ok(Self {
            tables: tables.into_iter().map(|(k, (_, c))| (k, c)).collect(),
        })
    }

    /// A smaller layout file with just these tables (PoE2 versions).
    pub fn trimmed_json(text: &str, names: &[&str]) -> Result<String, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let mut keep: Vec<Value> = Vec::new();
        for name in names {
            let found: Vec<&Value> = v["tables"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|t| t["name"] == *name)
                .collect();
            if let Some(t) = found
                .iter()
                .find(|t| t["validFor"].as_u64().unwrap_or(0) & POE2 != 0)
                .or(found.first())
            {
                keep.push((*t).clone());
            }
        }
        Ok(serde_json::to_string_pretty(&json!({
            "version": v["version"],
            "createdAt": v["createdAt"],
            "tables": keep,
        }))
        .unwrap())
    }

    pub fn has(&self, table: &str) -> bool {
        self.tables.contains_key(table)
    }
}

fn scalar_size(ty: &str) -> Option<usize> {
    Some(match ty {
        "bool" => 1,
        "i16" | "u16" => 2,
        "i32" | "u32" | "f32" | "enumrow" => 4,
        "string" | "row" => 8,
        "foreignrow" => 16,
        _ => return None,
    })
}

fn field_size(c: &Column) -> Option<usize> {
    if c.array {
        return Some(16);
    }
    if c.ty == "array" {
        return Some(16);
    }
    scalar_size(&c.ty).map(|s| if c.interval { s * 2 } else { s })
}

struct Dat<'a> {
    fixed: &'a [u8],
    var: &'a [u8],
    row_len: usize,
    rows: usize,
}

fn rd<const N: usize>(b: &[u8], at: usize) -> Option<[u8; N]> {
    b.get(at..at + N).map(|s| s.try_into().unwrap())
}

fn read_string(var: &[u8], offset: usize) -> Option<String> {
    let mut end = offset;
    loop {
        let w = var.get(end..end + 4)?;
        if w == [0, 0, 0, 0] && (end - offset) % 2 == 0 {
            break;
        }
        end += 1;
    }
    let units: Vec<u16> = var[offset..end]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    Some(String::from_utf16_lossy(&units))
}

/// One value of a scalar type at `at` in `buf` (fixed data, or an array's
/// elements in the variable data).
fn one(ty: &str, buf: &[u8], at: usize, var: &[u8]) -> Option<Value> {
    Some(match ty {
        "bool" => json!(*buf.get(at)? != 0),
        "i16" => json!(i16::from_le_bytes(rd(buf, at)?)),
        "u16" => json!(u16::from_le_bytes(rd(buf, at)?)),
        "i32" | "enumrow" => json!(i32::from_le_bytes(rd(buf, at)?)),
        "u32" => json!(u32::from_le_bytes(rd(buf, at)?)),
        "f32" => json!(f32::from_le_bytes(rd(buf, at)?) as f64),
        "string" => json!(read_string(var, u32::from_le_bytes(rd(buf, at)?) as usize)?),
        "row" | "foreignrow" => {
            let r = u32::from_le_bytes(rd(buf, at)?);
            if r == NULL_ROW {
                Value::Null
            } else {
                json!(r)
            }
        }
        _ => return None,
    })
}

impl Dat<'_> {
    fn value(&self, c: &Column, row: usize, offset: usize) -> Option<Value> {
        let at = row * self.row_len + offset;
        if c.array || c.ty == "array" {
            let count = u32::from_le_bytes(rd(self.fixed, at)?) as usize;
            if count == 0 {
                return Some(json!([]));
            }
            let start = u32::from_le_bytes(rd(self.fixed, at + 8)?) as usize;
            let el = scalar_size(&c.ty)?;
            let mut out = Vec::with_capacity(count);
            for i in 0..count {
                out.push(one(&c.ty, self.var, start + i * el, self.var)?);
            }
            Some(Value::Array(out))
        } else if c.interval {
            let el = scalar_size(&c.ty)?;
            Some(json!([
                one(&c.ty, self.fixed, at, self.var)?,
                one(&c.ty, self.fixed, at + el, self.var)?
            ]))
        } else {
            one(&c.ty, self.fixed, at, self.var)
        }
    }
}

fn parse(bytes: &[u8]) -> Result<Dat<'_>, String> {
    const MAGIC: [u8; 8] = [0xbb; 8];
    let rows = u32::from_le_bytes(rd(bytes, 0).ok_or("table too small")?) as usize;
    let data = &bytes[4..];
    let mut from = 0;
    let boundary = loop {
        let idx = data[from..]
            .windows(8)
            .position(|w| w == MAGIC)
            .map(|i| i + from)
            .ok_or("table has no variable data section")?;
        if rows == 0 || idx % rows == 0 {
            break idx;
        }
        from = idx + 1;
    };
    Ok(Dat {
        fixed: &data[..boundary],
        var: &data[boundary..],
        row_len: if rows > 0 { boundary / rows } else { 0 },
        rows,
    })
}

pub type Row = Map<String, Value>;

/// All rows of a table as `{ "_index": n, "<column>": value, ... }`, like the
/// dev extractor's tables.json. Columns the layout gets wrong are left out.
pub fn read_table(schema: &Schema, name: &str, bytes: &[u8]) -> Result<Vec<Row>, String> {
    let cols = schema
        .tables
        .get(name)
        .ok_or_else(|| format!("no layout for table {name}"))?;
    let dat = parse(bytes)?;
    let mut columns: Vec<(&Column, Vec<Value>)> = Vec::new();
    let mut offset = 0usize;
    for c in cols {
        let Some(size) = field_size(c) else { break };
        if !c.name.is_empty() && offset + size <= dat.row_len {
            let values: Option<Vec<Value>> =
                (0..dat.rows).map(|r| dat.value(c, r, offset)).collect();
            if let Some(values) = values {
                columns.push((c, values));
            }
        }
        offset += size;
    }
    Ok((0..dat.rows)
        .map(|r| {
            let mut row = Map::new();
            row.insert("_index".into(), json!(r));
            for (c, values) in &columns {
                row.insert(c.name.clone(), values[r].clone());
            }
            row
        })
        .collect())
}
