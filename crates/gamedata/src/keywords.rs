//! The game's keyword explanations (port of scripts/convert-keywords.py).

use std::collections::BTreeMap;
use std::path::Path;

use regex::Regex;
use serde_json::json;

use crate::items::text;
use crate::{sheet, Tables};

// Ordinary words that would underline most lines.
const SKIP: &[&str] = &[
    "test", "damage", "skill", "skills", "item", "items", "level", "enemy", "enemies", "you",
];

pub fn clean(s: &str) -> String {
    let tag = Regex::new(r"<[^>{}]*>\{([^{}]*)\}").unwrap();
    let link = Regex::new(r"\[([^\]|]+)\|([^\]]+)\]|\[([^\]]+)\]").unwrap();
    let spaces = Regex::new(r"[ \t]+").unwrap();
    let mut s = s.replace("\r\n", "\n");
    loop {
        let next = tag.replace_all(&s, "$1").into_owned();
        if next == s {
            break;
        }
        s = next;
    }
    let s = link.replace_all(&s, |c: &regex::Captures| {
        c.get(2)
            .or(c.get(3))
            .map(|m| m.as_str().to_string())
            .unwrap_or_default()
    });
    spaces.replace_all(&s, " ").trim().to_string()
}

/// Writes keywords.json; returns how many terms.
pub fn convert(t: &Tables, out: &Path) -> Result<usize, String> {
    let mut terms: BTreeMap<String, String> = BTreeMap::new();
    let mut seen = std::collections::HashSet::new();
    for row in t.get("KeywordPopups") {
        let name = clean(text(row, "Term").or(text(row, "Name")).unwrap_or(""));
        let desc = clean(
            text(row, "Definition")
                .or(text(row, "Description"))
                .unwrap_or(""),
        );
        if text(row, "Id") == Some("Test") || SKIP.contains(&name.to_lowercase().as_str()) {
            continue;
        }
        if !name.is_empty() && !desc.is_empty() && seen.insert(name.to_lowercase()) {
            terms.insert(name, desc);
        }
    }
    let n = terms.len();
    if n > 0 {
        sheet::write(
            &out.join("keywords.json"),
            serde_json::to_string(&json!({ "terms": terms }))
                .unwrap()
                .as_bytes(),
        )?;
    }
    Ok(n)
}
