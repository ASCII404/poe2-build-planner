//! End-to-end tests of the build-editor commands (engine/lua/bridge_editor.lua)
//! against the real PoB2 engine. Run with `npm run test:engine`.

use std::path::{Path, PathBuf};

use pob_engine::{Channel, Engine, EnginePaths, REQUEST_TIMEOUT, STARTUP_TIMEOUT};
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
    call(&mut e, "new_build", json!({}));
    // PoB fills its unique list over several frames after startup; a search
    // right away must still see all of it.
    let found = call(
        &mut e,
        "search_uniques",
        json!({ "query": "quill", "slot": "Weapon 1" }),
    );
    assert!(
        found["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["name"] == "Quill Rain, Shortbow"),
        "{found}"
    );
    let r = call(&mut e, "set_class", json!({ "class_id": 7 }));
    assert_eq!(r["editor"]["tree"]["class"], "Sorceress");
    assert_eq!(r["build"]["level"], 1);
    assert_eq!(allocated(&r).len(), 1);
    // No skill picked yet: PoB's fallback punch isn't reported as the main skill.
    assert!(r["build"]["main_skill"].is_null(), "{}", r["build"]["main_skill"]);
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
    // Fireball is an intelligence (blue) gem.
    assert_eq!(groups[0]["gems"][0]["color"], 3);
    // Its icon path matches PoB's packed skill art (public/gem-art).
    assert!(groups[0]["gems"][0]["icon"]
        .as_str()
        .unwrap()
        .starts_with("Art/2DArt/SkillIcons/"));

    // Per-skill damage: a second skill is calculated as if it were the main
    // skill, and marking both for Full DPS gives a combined total.
    let r = call(
        &mut e,
        "set_skills",
        json!({ "groups": [
            { "gems": [{ "name": "Fireball", "level": 20 }], "full_dps": true },
            { "gems": [{ "name": "Spark", "level": 20 }] },
        ], "main_group": 1 }),
    );
    assert_eq!(r["build"]["main_skill"], "Fireball");
    let groups = r["editor"]["skills"]["groups"].as_array().unwrap();
    assert_eq!(groups[0]["full_dps"], true);
    assert!(groups[1]["full_dps"].is_null());
    let r = call(&mut e, "set_full_dps", json!({ "group": 2, "on": true }));
    assert_eq!(r["editor"]["skills"]["groups"][1]["full_dps"], true);
    let dmg = call(&mut e, "skill_damage", json!({}));
    let skills = dmg["skills"].as_array().unwrap();
    assert_eq!(skills.len(), 2, "{dmg}");
    let fireball = skills.iter().find(|s| s["name"] == "Fireball").unwrap();
    let spark = skills.iter().find(|s| s["name"] == "Spark").unwrap();
    assert_eq!(fireball["main"], true);
    assert!(spark["main"].is_null());
    assert_eq!(spark["kind"], "spell");
    let fb = fireball["stats"]["TotalDPS"].as_f64().unwrap();
    let sp = spark["stats"]["TotalDPS"].as_f64().unwrap();
    assert!(fb > 0.0 && sp > 0.0, "{dmg}");
    assert!(spark["stats"]["AverageHit"].as_f64().unwrap() > 0.0);
    // Fireball's numbers match the main build's, which is Fireball.
    assert!((fb - stat(&r, "TotalDPS")).abs() < 1e-6 * fb.max(1.0), "{fb} vs {}", stat(&r, "TotalDPS"));
    let full = dmg["full_dps"].as_f64().unwrap();
    assert!(full >= fb + sp - 1.0, "Full DPS {full} < {fb} + {sp}");
    // PoB's breakdown: each skill, plus lines like "Best Ignite DPS".
    let parts: Vec<&str> = dmg["full_dps_skills"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert!(parts.contains(&"Fireball") && parts.contains(&"Spark"), "{parts:?}");
    // Stat explanations: PoB's own breakdown of the main skill's damage and
    // of a sidebar line.
    let bd = call(&mut e, "stat_breakdown", json!({ "stat": "dps" }));
    let titles: Vec<&str> = bd["sections"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|s| s["title"].as_str())
        .collect();
    assert!(titles.contains(&"Hit DPS") && titles.contains(&"Average hit"), "{bd}");
    assert!(titles.contains(&"Fire damage"), "{titles:?}");
    let life = call(&mut e, "stat_breakdown", json!({ "stat": "Life" }));
    assert_eq!(life["label"], "Total Life");
    assert!(life["sections"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s["kind"] == "table" && s["rows"].as_array().unwrap().len() > 0), "{life}");
    let line = r["sidebar"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["stat"] == "FireResist")
        .unwrap()["line"]
        .clone();
    let fire = call(&mut e, "stat_breakdown", json!({ "line": line }));
    assert_eq!(fire["label"], "Fire Resistance");

    // Computing every skill doesn't move the main skill.
    let r = call(&mut e, "calculate", json!({}));
    assert_eq!(r["build"]["main_skill"], "Fireball");
    let r = call(
        &mut e,
        "set_skills",
        json!({ "groups": [{ "gems": [{ "name": "Fireball", "level": 20 }] }], "main_group": 1 }),
    );
    assert!(r["editor"]["skills"]["groups"][0]["full_dps"].is_null());

    // The gem picker's "works with this skill" list for the Fireball group.
    let fit = call(&mut e, "support_fit", json!({ "group": 1 }));
    let fit: Vec<&str> = fit["names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert!(fit.len() > 10, "only {} supports fit Fireball", fit.len());
    assert!(!fit.contains(&"Adhesive Grenades I"), "a grenade support fits a spell");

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
    // +30% fire on -60%, plus Stable's +10% from quest reward options.
    let quests = if Channel::from_env() == Channel::Stable { 10.0 } else { 0.0 };
    assert_eq!(stat(&r, "FireResist"), -30.0 + quests);
    assert!(stat(&r, "Life") > life_before);

    // Build overview: the helmet's own impact on the build.
    let impact = call(&mut e, "item_impact", json!({}));
    let hood = impact["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["slot"] == "Helmet")
        .unwrap();
    assert_eq!(hood["deltas"]["FireResist"], 30.0, "{hood}");
    assert!(hood["deltas"]["Life"].as_f64().unwrap() >= 50.0, "{hood}");
    assert!(!hood["changes"].as_array().unwrap().is_empty(), "{hood}");
    assert!(hood["defences"]["energy_shield"].as_f64().unwrap() > 0.0, "{hood}");
    // An allocated Energy Shield passive shows up as boosting the hood.
    let es_node = nodes
        .iter()
        .find(|n| {
            n["ascendancy"].is_null()
                && n["stats"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|l| l.as_str().unwrap_or("").contains("increased maximum Energy Shield"))
        })
        .unwrap()["id"]
        .as_u64()
        .unwrap();
    call(&mut e, "toggle_node", json!({ "node": es_node }));
    let impact = call(&mut e, "item_impact", json!({}));
    let hood = impact["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["slot"] == "Helmet")
        .unwrap();
    assert!(
        hood["tree"].as_array().unwrap().iter().any(|n| n["id"].as_u64() == Some(es_node)),
        "{hood}"
    );
    let r = call(&mut e, "unequip_item", json!({ "slot": "Helmet" }));
    assert_eq!(stat(&r, "FireResist"), -60.0 + quests);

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

    // The full item list for a slot has both uniques and plain base types,
    // and a base type can be equipped as a normal item.
    let all = call(
        &mut e,
        "search_items",
        json!({ "query": "", "slot": "Helmet", "limit": 1000 }),
    );
    let items = all["items"].as_array().unwrap();
    assert!(items.iter().any(|i| i["kind"] == "unique"), "{all}");
    let twig = items
        .iter()
        .find(|i| i["kind"] == "base" && i["base"] == "Twig Circlet")
        .unwrap_or_else(|| panic!("no Twig Circlet base in {} items", items.len()));
    assert!(!items.iter().any(|i| i["type"] == "Ring"), "a ring fits a helmet slot");
    let r = call(
        &mut e,
        "equip_item",
        json!({ "base_id": twig["base_id"], "slot": "Helmet" }),
    );
    let helmet = r["editor"]["items"]["slots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["slot"] == "Helmet")
        .unwrap();
    assert_eq!(helmet["item"]["base"], "Twig Circlet");
    assert_eq!(helmet["item"]["rarity"], "NORMAL");

    // Bad item text is a clear error, not a crash.
    let err = e
        .request("equip_item", json!({ "text": "hello" }), REQUEST_TIMEOUT)
        .unwrap_err();
    assert!(err.to_string().contains("couldn't read"), "{err}");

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

fn gem_names(r: &Value) -> Vec<String> {
    r["editor"]["skills"]["groups"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g["source"].is_null())
        .map(|g| g["gems"][0]["name"].as_str().unwrap_or("").to_string())
        .collect()
}

#[test]
fn imports_and_exports_build_planner_files() {
    let mut e = engine();
    let file =
        std::fs::read_to_string(repo_root().join("engine/tests/fixtures/shadow-guide.build"))
            .unwrap();

    // Default: the last stage.
    let r = call(&mut e, "import_build_file", json!({ "json": file }));
    assert_eq!(r["build"]["class"], "Shadow");
    assert_eq!(r["build"]["ascendancy"], "Assassin");
    // The level follows the guide's few passives, not the stage's level 16.
    assert_eq!(r["build"]["level"], 5);
    let plan = &r["plan"];
    assert_eq!(plan["name"], "Test Guide - Shadow");
    assert_eq!(plan["stages"].as_array().unwrap().len(), 2, "{plan}");
    // Five passives plus poe.ninja's quest-reward entry: a free quest passive
    // in newer PoB2, a guide step only in Stable; never an unmatched entry.
    assert_eq!(plan["steps"].as_array().unwrap().len(), 6);
    assert_eq!(plan["steps"][2]["quest"], true, "{plan}");
    assert_eq!(
        plan["steps"][0]["note"],
        "Allocation Step #1\n- Next node: Attack Damage"
    );
    // The Stable PoB2 (v0.25.0) doesn't have PoE2 1.0 gems such as Blade of
    // Night yet; with it, only those may be unresolved besides the fake passive.
    let stable = Channel::from_env() == Channel::Stable;
    if stable {
        let unresolved = plan["unresolved"].as_array().unwrap();
        assert_eq!(unresolved[0], "passive not_a_real_passive", "{plan}");
        assert!(unresolved[1..].iter().all(|u| u.as_str().unwrap().starts_with("gem ")), "{plan}");
    } else {
        assert_eq!(plan["unresolved"], json!(["passive not_a_real_passive"]));
    }
    assert_eq!(
        plan["items"][0]["note"],
        "Stat Priority\n1. Physical damage"
    );
    // Gear: a recommended craft from the ring's base and stat priorities,
    // the unique by name, a magic flask; the weapon note has no base.
    let items = plan["items"].as_array().unwrap();
    assert!(items[0]["equipped"].is_null(), "{}", items[0]);
    let ring = &items[1];
    assert_eq!(ring["kind"], "recommended", "{ring}");
    assert_eq!(ring["equipped"], "Ring 1");
    assert_eq!(ring["matched"].as_array().unwrap().len(), 3, "{ring}");
    assert_eq!(ring["missed"], json!(["Pseudo +# total to Strength"]));
    assert_eq!(items[2]["equipped"], "Amulet", "{}", items[2]);
    assert_eq!(items[3]["equipped"], "Flask 1", "{}", items[3]);
    let gear = &r["editor"]["items"]["slots"];
    let slot = |name: &str| {
        gear.as_array()
            .unwrap()
            .iter()
            .find(|s| s["slot"] == name)
            .unwrap()["item"]
            .clone()
    };
    assert_eq!(slot("Ring 1")["rarity"], "RARE");
    assert_eq!(slot("Ring 1")["name"], "Guide Recommended");
    assert_eq!(slot("Amulet")["name"], "The Anvil");
    assert_eq!(slot("Flask 1")["rarity"], "MAGIC");
    let full = allocated(&r);
    assert_eq!(plan["steps_taken"], 7);
    for step in plan["steps"].as_array().unwrap().iter().filter(|s| s["quest"].is_null()) {
        assert!(
            full.contains(&step["node"].as_u64().unwrap()),
            "step not allocated: {step}"
        );
    }
    let names = gem_names(&r);
    assert!(stable || names.contains(&"Blade of Night".to_string()), "{names:?}");
    assert!(names.contains(&"Ghost Dance".to_string()), "{names:?}");
    assert!(!names.contains(&"Viper Strike".to_string()), "{names:?}");

    // An earlier stage, and only the first two passives.
    let r = call(
        &mut e,
        "import_build_file",
        json!({ "json": file, "level": 5, "steps": 2 }),
    );
    assert_eq!(r["build"]["level"], 3);
    assert_eq!(r["plan"]["steps_taken"], 2);
    let names = gem_names(&r);
    assert!(stable || names.contains(&"Viper Strike".to_string()), "{names:?}");
    assert!(!names.contains(&"Blade of Night".to_string()), "{names:?}");
    assert!(allocated(&r).len() < full.len());

    // Export with PoB's exporter: internal passive ids and the ascendancy.
    let r = call(&mut e, "import_build_file", json!({ "json": file }));
    let x = call(&mut e, "export_build_file", json!({}));
    assert!(x["file_name"].as_str().unwrap().ends_with(".build"));
    let out: Value = serde_json::from_str(x["json"].as_str().unwrap()).unwrap();
    assert_eq!(out["ascendancy"], "Shadow1");
    let ids: Vec<&str> = out["passives"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["id"].as_str().unwrap())
        .collect();
    for id in [
        "attack_speed25",
        "attack_speed27",
        "attack_damage1",
        "attack_damage3",
        "AscendancyShadow1Small8",
    ] {
        assert!(ids.contains(&id), "{id} missing from export: {ids:?}");
    }
    let weapon_set = out["passives"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "attack_damage3")
        .unwrap();
    assert_eq!(weapon_set["weapon_set"], 1);
    assert!(stable || out["skills"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s["id"] == "Metadata/Items/Gems/SkillGemBladeOfNight"));

    // Exported file imports back to the same tree.
    let back = call(&mut e, "import_build_file", json!({ "json": x["json"] }));
    let mut a = allocated(&r);
    let mut b = allocated(&back);
    a.sort();
    b.sort();
    assert_eq!(a, b);

    // Not a .build file.
    let err = e.request(
        "import_build_file",
        json!({ "json": "{\"hello\":1}" }),
        REQUEST_TIMEOUT,
    );
    assert!(err.unwrap_err().to_string().contains("isn't a .build file"));
    e.quit();
}

/// A guide whose passives, skills and gear change between level stages:
/// picking a stage loads the build exactly as the guide has it there.
#[test]
fn build_file_stages_switch_passives_skills_and_gear() {
    let mut e = engine();
    let file =
        std::fs::read_to_string(repo_root().join("engine/tests/fixtures/staged-guide.build"))
            .unwrap();
    let node = |plan: &Value, i: usize| plan["steps"][i]["node"].as_u64().unwrap();

    // Default: the last stage (levels 31-100).
    let late = call(&mut e, "import_build_file", json!({ "json": file }));
    let plan = &late["plan"];
    let stages: Vec<(u64, u64)> = plan["stages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["from"].as_u64().unwrap(), s["to"].as_u64().unwrap()))
        .collect();
    assert_eq!(stages, vec![(0, 15), (16, 30), (31, 100)], "{plan}");
    // The campaign's acts by level, from PoB's quest data, to name stages.
    let acts = plan["acts"].as_array().unwrap();
    assert_eq!(acts[0]["name"], "Act 1", "{plan}");
    assert_eq!(acts[0]["from"], 1);
    assert_eq!(acts.last().unwrap()["name"], "Endgame", "{plan}");
    assert_eq!(acts.last().unwrap()["to"], 100);
    for w in acts.windows(2) {
        assert_eq!(w[1]["from"].as_u64(), w[0]["to"].as_u64().map(|t| t + 1), "{plan}");
    }
    assert_eq!(plan["level"], 31);
    let tree = allocated(&late);
    for i in [0, 2, 3] {
        assert!(tree.contains(&node(plan, i)), "step {i} not allocated: {plan}");
    }
    assert!(!tree.contains(&node(plan, 1)), "early-only passive kept: {plan}");
    assert_eq!(plan["steps"][1]["other_stage"], true, "{plan}");
    assert!(plan["steps"][0]["other_stage"].is_null(), "{plan}");
    let names = gem_names(&late);
    assert!(names.contains(&"Ghost Dance".to_string()), "{names:?}");
    assert!(!names.contains(&"Viper Strike".to_string()), "{names:?}");
    let amulet = |r: &Value| {
        r["editor"]["items"]["slots"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["slot"] == "Amulet")
            .map(|s| s["item"]["name"].clone())
            .unwrap_or(Value::Null)
    };
    assert_eq!(amulet(&late), "The Anvil");

    // Levels 16-30: the late passive isn't taken yet.
    let mid = call(&mut e, "import_build_file", json!({ "json": file, "level": 16 }));
    let tree = allocated(&mid);
    assert!(tree.contains(&node(&mid["plan"], 2)));
    assert!(!tree.contains(&node(&mid["plan"], 3)));

    // Levels 1-15: its own passive, skill and no amulet; stats follow.
    let early = call(&mut e, "import_build_file", json!({ "json": file, "level": 1 }));
    let plan = &early["plan"];
    let tree = allocated(&early);
    assert!(tree.contains(&node(plan, 0)) && tree.contains(&node(plan, 1)), "{plan}");
    assert!(!tree.contains(&node(plan, 2)) && !tree.contains(&node(plan, 3)), "{plan}");
    // The Stable PoB2 (v0.25.0) doesn't have PoE2 1.0's Viper Strike.
    let stable = Channel::from_env() == Channel::Stable;
    let names = gem_names(&early);
    assert!(stable || names.contains(&"Viper Strike".to_string()), "{names:?}");
    assert!(!names.contains(&"Ghost Dance".to_string()), "{names:?}");
    assert!(amulet(&early).is_null() || amulet(&early) != "The Anvil", "{}", amulet(&early));
    assert_ne!(early["stats"], late["stats"]);
    e.quit();
}

/// A poe.ninja export of one character: every passive in no particular
/// order, skills without levels, no gear. The passives are taken as listed
/// (no extra path nodes), so the level comes out as the character's own, and
/// gems that share a name with others (Shred, Parry) are found by their id.
#[test]
fn imports_a_poe_ninja_character_snapshot() {
    let mut e = engine();
    let file =
        std::fs::read_to_string(repo_root().join("engine/tests/fixtures/ninja-snapshot.build"))
            .unwrap();
    let r = call(&mut e, "import_build_file", json!({ "json": file }));
    let plan = &r["plan"];
    assert_eq!(plan["snapshot"], true, "{plan}");
    assert_eq!(r["build"]["ascendancy"], "Oracle");
    assert_eq!(r["build"]["level"], 95, "{plan}");
    // One passive PoB's tree can't reach the way the game does; it isn't
    // pathed to with passives the character never took.
    assert!(plan["unresolved"].as_array().unwrap().len() <= 1, "{plan}");
    let groups = r["editor"]["skills"]["groups"].as_array().unwrap();
    for name in ["Shred", "Parry"] {
        let g = groups
            .iter()
            .find(|g| g["gems"][0]["name"] == name)
            .unwrap_or_else(|| panic!("no {name} group"));
        assert!(g["gems"][0]["error"].is_null(), "{g}");
        assert_eq!(g["display"], name, "{g}");
    }
    // Saving the skills back keeps them (the id travels with the name).
    let back: Vec<Value> = groups
        .iter()
        .filter(|g| g["source"].is_null())
        .cloned()
        .collect();
    let again = call(&mut e, "set_skills", json!({ "groups": back, "main_group": 1 }));
    assert_eq!(again["editor"]["skills"]["groups"][0]["display"], "Shred");
    e.quit();
}

/// The tree can't go over the passive or ascendancy point budget: PoB only
/// warns about it, the bridge refuses the allocation and leaves the tree as it was.
#[test]
fn cannot_spend_more_points_than_available() {
    let mut e = engine();
    call(&mut e, "new_build", json!({}));
    call(&mut e, "set_class", json!({ "class_id": 7 }));
    let tree = call(&mut e, "get_tree", json!({}));
    let nodes = tree["nodes"].as_array().unwrap();
    let sorc = tree["classes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "Sorceress")
        .unwrap();
    let storm = sorc["ascendancies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["name"] == "Stormweaver")
        .unwrap();
    call(&mut e, "set_ascendancy", json!({ "ascendancy_id": storm["id"] }));

    let try_nodes = |e: &mut Engine, ids: Vec<u64>, msg: &str| -> Value {
        let mut refused = false;
        for id in ids {
            match e.request("toggle_node", json!({ "node": id }), REQUEST_TIMEOUT) {
                Ok(_) => {}
                Err(err) if err.to_string().contains(msg) => {
                    refused = true;
                    break;
                }
                Err(_) => {} // unreachable or start node: skip
            }
        }
        assert!(refused, "never refused: {msg}");
        call(e, "get_state", json!({}))
    };

    // Ascendancy: keep taking Stormweaver passives until it says no.
    let asc_ids: Vec<u64> = nodes
        .iter()
        .filter(|n| n["ascendancy"] == "Stormweaver" && n["type"] != "AscendClassStart")
        .map(|n| n["id"].as_u64().unwrap())
        .collect();
    let mut all = asc_ids.clone();
    all.extend(asc_ids.iter()); // second pass reaches nodes behind the first ones
    let r = try_nodes(&mut e, all, "not enough ascendancy points");
    let p = &r["editor"]["tree"]["points"];
    assert!(p["ascendancy_used"].as_u64() <= p["ascendancy_max"].as_u64(), "{p}");

    // Main tree: far-away notables until the 123-ish points run out.
    let mut far: Vec<&Value> = nodes
        .iter()
        .filter(|n| n["ascendancy"].is_null() && n["type"] == "Notable")
        .collect();
    far.sort_by(|a, b| {
        let d = |n: &Value| n["x"].as_f64().unwrap().hypot(n["y"].as_f64().unwrap());
        d(b).partial_cmp(&d(a)).unwrap()
    });
    let ids = far.iter().map(|n| n["id"].as_u64().unwrap()).collect();
    let before = call(&mut e, "get_state", json!({}));
    let r = try_nodes(&mut e, ids, "not enough passive points");
    let p = &r["editor"]["tree"]["points"];
    assert!(p["used"].as_u64() <= p["max"].as_u64(), "{p}");
    assert!(p["used"].as_u64() > before["editor"]["tree"]["points"]["used"].as_u64());

    // The level follows the points spent, and the stats use it.
    let level = r["build"]["level"].as_u64().unwrap();
    assert!(level > 80, "level {level} with {p}");
    // Only level points raise the level: all 24 quest points are in by then.
    let used = p["used"].as_u64().unwrap();
    assert_eq!(level, (used + 1 - 24).min(100), "level {level} with {p}");
    assert_eq!(r["editor"]["level"], r["build"]["level"]);
    assert!(stat(&r, "Life") > stat(&before, "Life") + 100.0, "life didn't follow the level");

    // Spend the last points one node at a time: the 24 quest points stay
    // usable past the 99 level points, and level 100 never blocks them.
    let taken: std::collections::HashSet<u64> = allocated(&r).into_iter().collect();
    let mut r = r;
    for n in nodes.iter().filter(|n| n["ascendancy"].is_null()) {
        let id = n["id"].as_u64().unwrap();
        let p = &r["editor"]["tree"]["points"];
        if p["used"] == p["max"] {
            break;
        }
        if taken.contains(&id) || n["type"] == "ClassStart" {
            continue;
        }
        if e.request("toggle_node", json!({ "node": id }), REQUEST_TIMEOUT).is_ok() {
            r = call(&mut e, "get_state", json!({}));
        }
    }
    let p = &r["editor"]["tree"]["points"];
    assert_eq!(p["max"].as_u64(), Some(123), "{p}");
    assert_eq!(p["used"].as_u64(), Some(123), "{p}");
    assert_eq!(r["build"]["level"].as_u64(), Some(100), "{p}");

    // Reset passive tree: every main tree passive goes, the ascendancy's stay.
    let asc_used = p["ascendancy_used"].as_u64().unwrap();
    assert!(asc_used > 0, "{p}");
    let r = call(&mut e, "reset_tree", json!({}));
    let p = &r["editor"]["tree"]["points"];
    assert_eq!(p["used"].as_u64(), Some(0), "{p}");
    assert_eq!(p["ascendancy_used"].as_u64(), Some(asc_used), "{p}");
    assert_eq!(r["build"]["level"].as_u64(), Some(1), "{p}");
    e.quit();
}

fn first_base(e: &mut Engine, query: &str, slot: &str) -> String {
    let r = call(
        e,
        "search_items",
        json!({ "query": query, "slot": slot, "kind": "base", "limit": 50 }),
    );
    r["items"][0]["base_id"]
        .as_str()
        .unwrap_or_else(|| panic!("no {query} base for {slot}: {r}"))
        .to_string()
}

#[test]
fn gem_details_crafting_and_quests() {
    let mut e = engine();
    call(&mut e, "new_build", json!({}));
    let r = call(
        &mut e,
        "set_skills",
        json!({ "groups": [{ "gems": [
            { "name": "Fireball", "level": 15, "quality": 20 },
            { "name": "Fire Penetration I", "level": 20, "quality": 20 }
        ] }], "main_group": 1 }),
    );
    // Skill gems keep level and quality; supports have neither in PoE2.
    let gems = &r["editor"]["skills"]["groups"][0]["gems"];
    assert_eq!((gems[0]["level"].as_u64(), gems[0]["quality"].as_u64()), (Some(15), Some(20)), "{gems}");
    assert_eq!((gems[1]["level"].as_u64(), gems[1]["quality"].as_u64()), (Some(1), Some(0)), "{gems}");

    // Gem details: PoB's tooltip lines, and what the gem changes.
    let fireball = call(&mut e, "gem_details", json!({ "group": 1, "gem": 1 }));
    let lines = fireball["lines"].as_array().unwrap();
    assert!(lines.iter().any(|l| l["kind"] == "description"
        && l["text"].as_str().unwrap().contains("ball of Fire")), "{fireball}");
    assert!(lines.iter().any(|l| l["kind"] == "stat"
        && l["text"].as_str().unwrap().contains("Fire Damage")), "{fireball}");
    let support = call(&mut e, "gem_details", json!({ "group": 1, "gem": 2 }));
    assert_eq!(support["support"], true);
    assert!(support["deltas"]["TotalDPS"].as_f64().unwrap() > 0.0, "{support}");
    let arc = call(&mut e, "gem_details", json!({ "name": "Arc" }));
    assert!(arc["lines"].as_array().unwrap().len() > 3, "{arc}");
    assert!(arc.get("deltas").is_none() || arc["deltas"].is_null());
    // Stats PoB's calculations leave out are flagged, without PoB's own label.
    let cry = call(&mut e, "gem_details", json!({ "name": "Ancestral Cry" }));
    let cry_lines = cry["lines"].as_array().unwrap();
    assert!(cry_lines.iter().any(|l| l["kind"] == "unsupported"
        && l["text"].as_str().unwrap().contains("Glory")), "{cry}");
    assert!(!cry.to_string().contains("Not supported in PoB"), "{cry}");

    // Every gear type that rolls mods has a mod pool: rings, flasks, charms, belts.
    for (q, slot) in [("Ruby Ring", "Ring 1"), ("Life Flask", "Flask 1"), ("", "Charm 1"), ("", "Belt"), ("", "Amulet")] {
        let id = first_base(&mut e, q, slot);
        let opts = call(&mut e, "craft_options", json!({ "base_id": id }));
        assert!(!opts["prefixes"].as_array().unwrap().is_empty(), "{slot}: {opts}");
        assert!(!opts["suffixes"].as_array().unwrap().is_empty(), "{slot}: {opts}");
    }

    // Flasks and charms can only be magic: one prefix and one suffix.
    let flask = first_base(&mut e, "Life Flask", "Flask 1");
    let fopts = call(&mut e, "craft_options", json!({ "base_id": flask }));
    assert_eq!(fopts["magic_only"], true, "{fopts}");
    let p = &fopts["prefixes"][0]["tiers"][0]["mod_id"];
    let s = &fopts["suffixes"][0]["tiers"][0]["mod_id"];
    let fp = call(
        &mut e,
        "craft_preview",
        json!({ "slot": "Flask 1", "craft": { "base_id": flask, "rarity": "RARE", "prefixes": [{ "mod_id": p }], "suffixes": [{ "mod_id": s }] } }),
    );
    assert!(fp["text"].as_str().unwrap().starts_with("Rarity: MAGIC"), "{fp}");
    assert_eq!(fp["lines"].as_array().unwrap().iter().filter(|l| l["kind"] == "explicit").count(), 2, "{fp}");

    // A rare ring with the best life prefix (top roll) and fire resistance (bottom roll).
    let ring = first_base(&mut e, "Ruby Ring", "Ring 1");
    let opts = call(&mut e, "craft_options", json!({ "base_id": ring }));
    let series = |kind: &str, label: &str| {
        opts[kind]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["label"].as_str().unwrap() == label)
            .unwrap_or_else(|| panic!("no {label}: {opts}"))
            .clone()
    };
    let life = series("prefixes", "+# to maximum Life");
    let fire = series("suffixes", "+#% to Fire Resistance");
    assert_eq!(life["tiers"][0]["tier"], 1);
    let craft = json!({
        "base_id": ring, "rarity": "RARE", "title": "Test Band", "item_level": 82,
        "prefixes": [{ "mod_id": life["tiers"][0]["mod_id"], "range": 1.0 }],
        "suffixes": [{ "mod_id": fire["tiers"][0]["mod_id"], "range": 0.0 }],
    });
    let preview = call(&mut e, "craft_preview", json!({ "slot": "Ring 1", "craft": craft }));
    assert!(preview["deltas"]["Life"].as_f64().unwrap() > 0.0, "{preview}");
    let mods = preview["mods"].as_array().unwrap();
    assert_eq!(mods.len(), 2, "{preview}");
    assert!(mods[0]["deltas"]["Life"].as_f64().unwrap() > 0.0, "{preview}");
    assert!(mods[1]["deltas"]["FireResist"].as_f64().unwrap() > 0.0, "{preview}");
    assert!(mods[1]["deltas"].get("Life").is_none(), "{preview}");

    // Equipping it keeps the crafter's settings, so it can be edited again.
    let r = call(&mut e, "equip_item", json!({ "slot": "Ring 1", "text": preview["text"] }));
    let slot = r["editor"]["items"]["slots"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["slot"] == "Ring 1")
        .unwrap()
        .clone();
    assert_eq!(slot["item"]["name"], "Test Band");
    assert_eq!(slot["item"]["craft"]["base_id"], ring.as_str());
    assert_eq!(slot["item"]["craft"]["prefixes"][0]["mod_id"], life["tiers"][0]["mod_id"]);

    // Quest rewards: PoB's checkboxes and choices; unticking one changes the stats.
    if Channel::from_env() == Channel::Stable {
        stable_quest_options(&mut e);
    } else {
        quest_passives(&mut e);
    }
}

// PoB2 v0.26.0: the Quest Rewards config section.
fn stable_quest_options(e: &mut Engine) {
    let q = call(e, "config_options", json!({}));
    let options = q["options"].as_array().unwrap();
    assert!(options.iter().any(|o| o["type"] == "list"), "{q}");
    let manor = options
        .iter()
        .find(|o| o["label"] == "Act 1: Ogham Manor")
        .unwrap_or_else(|| panic!("{q}"));
    assert_eq!(manor["value"], true);
    let before = stat(&call(e, "get_state", json!({})), "Life");
    let r = call(e, "set_config", json!({ "var": manor["var"], "value": false }));
    assert!(stat(&r, "Life") < before);
    let venom = options
        .iter()
        .find(|o| o["label"] == "Act 3: Venom Crypts")
        .unwrap();
    let choice = venom["list"][1]["value"].clone();
    let mut values = serde_json::Map::new();
    values.insert(venom["var"].as_str().unwrap().to_string(), choice.clone());
    call(e, "set_config", json!({ "values": values }));
    let q = call(e, "config_options", json!({}));
    let venom = q["options"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["label"] == "Act 3: Venom Crypts")
        .unwrap();
    assert_eq!(venom["value"], choice);
}

// Newer PoB2: PoE2 1.0's quest rewards are free passives on the tree, listed
// in the same shape; taking one costs no passive point.
fn quest_passives(e: &mut Engine) {
    let q = call(e, "config_options", json!({}));
    assert_eq!(q["quest_passives"], true, "{q}");
    let options = q["options"].as_array().unwrap();
    assert!(options.len() >= 15, "{q}");
    let tattoo = options
        .iter()
        .find(|o| o["label"] == "Tattoo of Ngamahu")
        .unwrap_or_else(|| panic!("{q}"));
    assert_eq!(tattoo["type"], "list");
    assert_eq!(tattoo["value"], "None");
    let fire = tattoo["list"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["label"].as_str().unwrap().contains("Fire Resistance"))
        .unwrap_or_else(|| panic!("{tattoo}"))["value"]
        .clone();
    let before = call(e, "get_state", json!({}));
    let r = call(e, "set_config", json!({ "var": tattoo["var"], "value": fire }));
    assert_eq!(stat(&r, "FireResist"), stat(&before, "FireResist") + 5.0);
    assert_eq!(r["build"]["level"], before["build"]["level"], "quest passives cost no points");
    let q = call(e, "config_options", json!({}));
    let tattoo = q["options"].as_array().unwrap().iter().find(|o| o["label"] == "Tattoo of Ngamahu").unwrap();
    assert_eq!(tattoo["value"], fire);
    let r = call(e, "set_config", json!({ "var": tattoo["var"], "value": "None" }));
    assert_eq!(stat(&r, "FireResist"), stat(&before, "FireResist"));
}

#[test]
fn filter_info_lists_gear_bases_and_their_kind() {
    let mut e = engine();
    call(&mut e, "new_build", json!({}));
    let id = first_base(&mut e, "Quarterstaff", "Weapon 1");
    call(&mut e, "equip_item", json!({ "slot": "Weapon 1", "base_id": id }));
    let r = call(&mut e, "filter_info", json!({}));
    let items = r["items"].as_array().unwrap();
    let staff = items.iter().find(|i| i["slot"] == "Weapon 1").unwrap_or_else(|| panic!("{r}"));
    assert_eq!(staff["kind"], "Staff: Warstaff", "{staff}");
    let similar = staff["similar"].as_array().unwrap();
    assert!(similar.len() > 5, "{staff}");
    // Highest level first, every one a quarterstaff, the equipped base among them.
    assert!(similar.iter().any(|s| s["name"] == staff["base"]), "{staff}");
    assert!(similar.iter().all(|s| s["name"].as_str().unwrap().contains("Quarterstaff")), "{staff}");
    let levels: Vec<u64> = similar.iter().map(|s| s["level"].as_u64().unwrap()).collect();
    assert!(levels.windows(2).all(|w| w[0] >= w[1]), "{levels:?}");
    e.quit();
}

#[test]
fn check_item_compares_a_copied_item_in_every_slot_it_fits() {
    let mut e = engine();
    call(&mut e, "new_build", json!({}));
    // As Ctrl+C copies it in the game.
    let text = "Item Class: Rings\r\nRarity: Rare\r\nGale Loop\r\nRuby Ring\r\n--------\r\nRequires: Level 20\r\n--------\r\nItem Level: 45\r\n--------\r\n+25% to Fire Resistance (implicit)\r\n--------\r\n+40 to maximum Life\r\n+25% to Cold Resistance\r\n";
    let r = call(&mut e, "check_item", json!({ "text": text }));
    assert_eq!(r["base"], "Ruby Ring", "{r}");
    assert_eq!(r["name"], "Gale Loop", "{r}");
    let slots: Vec<&str> = r["slots"].as_array().unwrap().iter().map(|s| s["slot"].as_str().unwrap()).collect();
    assert_eq!(slots, vec!["Ring 1", "Ring 2"], "{r}");
    let ring = &r["slots"][0];
    assert!(ring["deltas"]["Life"].as_f64().unwrap() > 30.0, "{ring}");
    assert!(ring["deltas"]["ColdResist"].as_f64().unwrap() > 20.0, "{ring}");
    assert!(!ring["changes"].as_array().unwrap().is_empty(), "{ring}");
    assert!(r["stats"]["Life"].as_f64().unwrap() > 0.0, "{r}");
    // Nothing was equipped.
    let state = call(&mut e, "get_state", json!({}));
    assert!(state["editor"]["items"]["slots"].as_array().unwrap().iter().all(|s| s["item"].is_null()), "{state}");
    // Not an item: a plain message.
    let bad = e.request("check_item", json!({ "text": "hello" }), std::time::Duration::from_secs(30));
    assert!(bad.is_err());
    e.quit();
}

#[test]
fn extra_slots_open_with_the_ascendancy_that_grants_them() {
    let mut e = engine();
    call(&mut e, "new_build", json!({}));
    let slot = |r: &Value, name: &str| -> Value {
        r["editor"]["items"]["slots"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["slot"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("no slot {name}"))
    };
    let tree = call(&mut e, "get_tree", json!({}));
    let classes = tree["classes"].as_array().unwrap();
    let nodes = tree["nodes"].as_array().unwrap();
    let node = |name: &str| {
        nodes.iter().find(|n| n["name"] == name).unwrap()["id"]
            .as_u64()
            .unwrap()
    };
    let pick = |e: &mut Engine, class: &str, asc: &str| {
        let c = classes.iter().find(|c| c["name"] == class).unwrap();
        call(e, "set_class", json!({ "class_id": c["id"] }));
        let a = c["ascendancies"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["name"] == asc)
            .unwrap();
        call(e, "set_ascendancy", json!({ "ascendancy_id": a["id"] }))
    };

    // Duelist: a third weapon set once Master at Arms takes Manifold Master.
    let r = pick(&mut e, "Duelist", "Master at Arms");
    assert_eq!(
        slot(&r, "Weapon 1 Set 3")["locked"],
        true,
        "{}",
        slot(&r, "Weapon 1 Set 3")
    );
    assert_eq!(slot(&r, "Ring 3")["locked"], true);
    assert!(slot(&r, "Weapon 1 Swap")["locked"].is_null());
    let r = call(
        &mut e,
        "toggle_node",
        json!({ "node": node("Manifold Master") }),
    );
    assert!(
        slot(&r, "Weapon 1 Set 3")["locked"].is_null(),
        "{}",
        slot(&r, "Weapon 1 Set 3")
    );
    assert!(slot(&r, "Weapon 2 Set 3")["locked"].is_null());

    // Huntress: a third ring with Ritualist's Unfurled Finger; a ring then fits there too.
    let r = pick(&mut e, "Huntress", "Ritualist");
    assert_eq!(slot(&r, "Ring 3")["locked"], true);
    let r = call(
        &mut e,
        "toggle_node",
        json!({ "node": node("Unfurled Finger") }),
    );
    assert!(
        slot(&r, "Ring 3")["locked"].is_null(),
        "{}",
        slot(&r, "Ring 3")
    );
    let text = "Rarity: Rare\nGale Loop\nRuby Ring\n+40 to maximum Life\n";
    let checked = call(&mut e, "check_item", json!({ "text": text }));
    let fits: Vec<&str> = checked["slots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["slot"].as_str().unwrap())
        .collect();
    assert_eq!(fits, vec!["Ring 1", "Ring 2", "Ring 3"], "{checked}");
    for _ in 0..3 {
        call(&mut e, "equip_item", json!({ "text": text }));
    }
    let r = call(&mut e, "get_state", json!({}));
    assert_eq!(slot(&r, "Ring 3")["item"]["base"], "Ruby Ring");
    // Charm slots come from the belt: none yet.
    assert_eq!(
        r["editor"]["items"]["charm_slots"], 0,
        "{}",
        r["editor"]["items"]
    );
    e.quit();
}

/// Transcendent Limbs (Arm/Leg slots) list the limb bases that fit them,
/// and one goes in as a plain item: PoB has no modifiers for limbs.
#[test]
fn limb_slots_list_their_items() {
    let mut e = engine();
    call(&mut e, "new_build", json!({}));
    for (slot, want) in [("Arm 1", "Transcendent Arm"), ("Leg 2", "Transcendent Leg")] {
        let r = call(&mut e, "search_items", json!({ "query": "", "slot": slot, "limit": 500 }));
        let items = r["items"].as_array().unwrap();
        assert!(!items.is_empty(), "nothing fits {slot}");
        assert!(items.iter().all(|i| i["type"].as_str().unwrap().ends_with(want)), "{r}");
        let r = call(&mut e, "equip_item", json!({ "base_id": items[0]["base_id"], "slot": slot }));
        let entry = r["editor"]["items"]["slots"].as_array().unwrap().iter().find(|s| s["slot"] == slot).unwrap().clone();
        assert_eq!(entry["item"]["base"], items[0]["base"], "{entry}");
    }
}
