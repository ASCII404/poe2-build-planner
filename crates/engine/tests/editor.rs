//! End-to-end tests of the build-editor commands (engine/lua/bridge_editor.lua)
//! against the real PoB2 engine. Run with `npm run test:engine`.

use std::path::{Path, PathBuf};

use pob_engine::{Engine, EnginePaths, REQUEST_TIMEOUT, STARTUP_TIMEOUT};
use serde_json::{json, Value};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn engine() -> Engine {
    let host = PathBuf::from(env!("CARGO_BIN_EXE_pob-engine-host"));
    let mut p = EnginePaths::for_repo(&repo_root(), host.parent().unwrap());
    p.host_exe = host;
    p.check().unwrap();
    Engine::start(&p, STARTUP_TIMEOUT).unwrap()
}

fn call(e: &mut Engine, cmd: &str, body: Value) -> Value {
    e.request(cmd, body, REQUEST_TIMEOUT)
        .unwrap_or_else(|err| panic!("{cmd}: {err}"))
}

fn stat(r: &Value, key: &str) -> f64 {
    r["stats"][key]
        .as_f64()
        .unwrap_or_else(|| panic!("no stat {key}"))
}

fn allocated(r: &Value) -> Vec<u64> {
    r["editor"]["tree"]["allocated"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap())
        .collect()
}

/// One long scenario: starting one engine per step would make this slow.
#[test]
fn edit_a_build_from_scratch() {
    let mut e = engine();

    // A new build: Sorceress (class 7) at level 1 with only the start node.
    let r = call(&mut e, "new_build", json!({}));
    let r = call(&mut e, "set_class", json!({ "class_id": 7 }));
    assert_eq!(r["editor"]["tree"]["class"], "Sorceress");
    assert_eq!(allocated(&r).len(), 1);
    drop(r);

    // Tree data: thousands of nodes, every class with its ascendancies.
    let tree = call(&mut e, "get_tree", json!({}));
    let nodes = tree["nodes"].as_array().unwrap();
    assert!(nodes.len() > 4000, "only {} nodes", nodes.len());
    let classes = tree["classes"].as_array().unwrap();
    let sorc = classes.iter().find(|c| c["name"] == "Sorceress").unwrap();
    assert!(sorc["ascendancies"]
        .as_array()
        .unwrap()
        .iter()
        .any(|a| a["name"] == "Stormweaver"));

    // Allocate a node next to the start: the path is just that node.
    let start = sorc["start_node"].as_u64().unwrap();
    let by_id = |id: u64| nodes.iter().find(|n| n["id"].as_u64() == Some(id));
    let neighbour = nodes
        .iter()
        .find(|n| {
            n["ascendancy"].is_null()
                && (n["links"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|l| l.as_u64() == Some(start))
                    || by_id(start).unwrap()["links"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|l| l == &n["id"]))
        })
        .expect("a node next to the start")["id"]
        .as_u64()
        .unwrap();
    let preview = call(&mut e, "preview_node", json!({ "node": neighbour }));
    assert_eq!(preview["reachable"], true);
    assert_eq!(preview["path"].as_array().unwrap().len(), 1);
    let r = call(&mut e, "toggle_node", json!({ "node": neighbour }));
    assert!(allocated(&r).contains(&neighbour));
    assert_eq!(r["editor"]["tree"]["points"]["used"], 1);

    // Removing it again.
    let r = call(&mut e, "toggle_node", json!({ "node": neighbour }));
    assert!(!allocated(&r).contains(&neighbour));

    // Unreachable ascendancy nodes are refused with a clear message.
    let other_asc = nodes
        .iter()
        .find(|n| n["ascendancy"] == "Titan" && n["type"] == "Notable")
        .unwrap();
    let err = e
        .request(
            "toggle_node",
            json!({ "node": other_asc["id"] }),
            REQUEST_TIMEOUT,
        )
        .unwrap_err();
    assert!(err.to_string().contains("Titan"), "{err}");

    // Ascendancy.
    let storm = sorc["ascendancies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["name"] == "Stormweaver")
        .unwrap();
    let r = call(
        &mut e,
        "set_ascendancy",
        json!({ "ascendancy_id": storm["id"] }),
    );
    assert_eq!(r["editor"]["tree"]["ascendancy"], "Stormweaver");

    // Skills: a Fireball group becomes the main skill and gives DPS.
    let gems = call(&mut e, "list_gems", json!({}));
    assert!(gems["gems"]
        .as_array()
        .unwrap()
        .iter()
        .any(|g| g["name"] == "Fireball" && g["support"] == false));
    let r = call(
        &mut e,
        "set_skills",
        json!({ "groups": [{ "gems": [{ "name": "Fireball", "level": 20 }] }], "main_group": 1 }),
    );
    assert_eq!(r["build"]["main_skill"], "Fireball");
    assert!(stat(&r, "TotalDPS") > 0.0);
    let groups = r["editor"]["skills"]["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 1);

    // Items: a pasted rare helmet changes life and resistances, removing it undoes that.
    let life_before = stat(&r, "Life");
    let r = call(
        &mut e,
        "equip_item",
        json!({ "text": "Rarity: RARE\nTest Hood\nTwig Circlet\n+50 to maximum Life\n+30% to Fire Resistance" }),
    );
    let helmet = r["editor"]["items"]["slots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["slot"] == "Helmet")
        .unwrap();
    assert_eq!(helmet["item"]["base"], "Twig Circlet");
    assert_eq!(stat(&r, "FireResist"), -20.0);
    assert!(stat(&r, "Life") > life_before);
    let r = call(&mut e, "unequip_item", json!({ "slot": "Helmet" }));
    assert_eq!(stat(&r, "FireResist"), -50.0);

    // Unique search finds items for a slot, and they can be equipped by name.
    let found = call(
        &mut e,
        "search_uniques",
        json!({ "query": "", "slot": "Helmet", "limit": 5 }),
    );
    let first = found["items"][0]["name"].as_str().unwrap().to_string();
    let r = call(
        &mut e,
        "equip_item",
        json!({ "unique": first, "slot": "Helmet" }),
    );
    let helmet = r["editor"]["items"]["slots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["slot"] == "Helmet")
        .unwrap();
    assert!(!helmet["item"].is_null());

    // Bad item text is a clear error, not a crash.
    let err = e
        .request("equip_item", json!({ "text": "hello" }), REQUEST_TIMEOUT)
        .unwrap_err();
    assert!(err.to_string().contains("couldn't read"), "{err}");

    // Level.
    let r = call(&mut e, "set_level", json!({ "level": 70 }));
    assert_eq!(r["build"]["level"], 70);

    // Everything survives a PoB-code round trip.
    let code = e.export_pob_code(REQUEST_TIMEOUT).unwrap().pob_code;
    let before = call(&mut e, "get_state", json!({}));
    e.load_pob_code(&code, REQUEST_TIMEOUT).unwrap();
    let after = call(&mut e, "get_state", json!({}));
    assert_eq!(before["stats"], after["stats"]);
    assert_eq!(
        before["editor"]["tree"]["allocated"],
        after["editor"]["tree"]["allocated"]
    );
    e.quit();
}
