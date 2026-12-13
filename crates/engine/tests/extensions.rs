//! Our own modifier rules on top of PoB2 (engine/lua/pob_extensions.lua and
//! engine/lua/ext_rules_*.lua), against the real PoB2 engine.
//! Run with `npm run test:engine`.

use std::path::{Path, PathBuf};

use pob_engine::{Channel, Engine, EnginePaths, REQUEST_TIMEOUT, STARTUP_TIMEOUT};
use serde_json::{json, Value};

fn engine() -> Engine {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let host = PathBuf::from(env!("CARGO_BIN_EXE_pob-engine-host"));
    let mut p = EnginePaths::for_repo(&root, host.parent().unwrap());
    p.host_exe = host;
    p.check().unwrap();
    Engine::start(&p, STARTUP_TIMEOUT).unwrap()
}

fn call(e: &mut Engine, cmd: &str, body: Value) -> Value {
    e.request(cmd, body, REQUEST_TIMEOUT)
        .unwrap_or_else(|err| panic!("{cmd}: {err}"))
}

#[test]
fn rules_read_only_what_pob_cannot() {
    let mut e = engine();

    // Every rule reads its own example line, which PoB alone can't read.
    // When a PoB update starts reading an example itself, this fails: drop
    // that rule (PoB's own reading is used from then on anyway).
    let report = call(&mut e, "extension_rules", json!({}));
    let rules = report["rules"].as_array().unwrap();
    assert!(rules.len() >= 20, "{report}");
    let mut ids = std::collections::HashSet::new();
    for r in rules {
        let id = r["id"].as_str().unwrap();
        assert!(ids.insert(id.to_string()), "duplicate rule id {id}");
        assert!(r["example"].is_string(), "rule {id} has no example");
        // A rule for a line only the newer (Beta) PoB2 lost: the Stable
        // PoB2 reads it itself, so the rule never runs there.
        if r["older_pob_reads"] == true && Channel::from_env() == Channel::Stable {
            assert_eq!(r["pob_reads"], true, "rule {id}: Stable PoB2 no longer reads {:?}", r["example"]);
            continue;
        }
        assert_eq!(r["matches"], true, "rule {id} doesn't match its example: {r}");
        assert_eq!(r["read"], true, "rule {id}: example still not read: {r}");
        assert_eq!(
            r["pob_reads"], false,
            "PoB now reads {:?} itself: remove rule {id}",
            r["example"]
        );
        let mods = r["mods"].as_array().unwrap();
        match r["kind"].as_str().unwrap() {
            "rule" => assert!(!mods.is_empty(), "rule {id} gives no modifiers: {r}"),
            "info" => assert!(mods.is_empty(), "info rule {id} gives modifiers: {r}"),
            k => panic!("rule {id} has kind {k}"),
        }
    }

    // The passive tree marks each line: read by our rules, known to change
    // nothing, or still left out by PoB.
    call(&mut e, "new_build", json!({}));
    let tree = call(&mut e, "get_tree", json!({}));
    let mut seen = std::collections::HashMap::new();
    for node in tree["nodes"].as_array().unwrap() {
        let Some(status) = node["stat_status"].as_array() else {
            continue;
        };
        let stats = node["stats"].as_array().unwrap();
        assert_eq!(status.len(), stats.len(), "{node}");
        for (s, line) in status.iter().zip(stats) {
            if let Some(s) = s.as_str() {
                seen.entry(s.to_string())
                    .or_insert_with(|| line.as_str().unwrap().to_string());
            }
        }
    }
    for kind in ["extension", "info", "unsupported"] {
        assert!(seen.contains_key(kind), "no tree line marked {kind}: {seen:?}");
    }

    // Item lines too: a line our rules read is counted, not "not in stats".
    let r = call(
        &mut e,
        "equip_item",
        json!({ "slot": "Ring 1", "text": "Rarity: RARE\nTest Band\nRuby Ring\n12% increased Impale Magnitude\n+20 to maximum Life" }),
    );
    let ring = r["editor"]["items"]["slots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["slot"] == "Ring 1")
        .unwrap();
    let line = ring["item"]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["text"] == "12% increased Impale Magnitude")
        .unwrap_or_else(|| panic!("{ring}"));
    assert_eq!(line["extension"], "extension", "{line}");
    assert!(line["unsupported"].is_null(), "{line}");
}
