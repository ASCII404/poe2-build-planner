//! End-to-end tests: start the real engine (pob-engine-host + bridge.lua +
//! pinned PoB2) and check what it returns.
//!
//! Run with `npm run test:engine` (or `cargo test -p pob-engine --features host`).
//! Needs `npm run fetch-pob2` first.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use pob_engine::{
    Engine, EngineError, EnginePaths, EngineService, REQUEST_TIMEOUT, STARTUP_TIMEOUT,
};

// One engine at a time keeps memory use and startup noise down.
static SERIAL: Mutex<()> = Mutex::new(());

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn paths() -> EnginePaths {
    let root = repo_root();
    let host = PathBuf::from(env!("CARGO_BIN_EXE_pob-engine-host"));
    let mut p = EnginePaths::for_repo(&root, host.parent().unwrap());
    p.host_exe = host;
    if let Err(e) = p.check() {
        panic!("{e}");
    }
    p
}

fn fixture() -> String {
    std::fs::read_to_string(repo_root().join("engine/tests/fixtures/fireball-sorceress.pob"))
        .unwrap()
        .trim()
        .to_string()
}

#[test]
fn starts_and_reports_pinned_version() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut engine = Engine::start(&paths(), STARTUP_TIMEOUT).expect("engine starts");
    let pin: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(repo_root().join("engine/pob2.json")).unwrap(),
    )
    .unwrap();
    // `version` is what PoB reports about itself (its manifest), which can
    // differ from the tag when the pin is a commit past a release.
    let version = pin["channels"][pob_engine::Channel::from_env().id()]["version"].as_str().unwrap();
    assert_eq!(engine.ready().pob_version, version);
    // The newest passive tree version PoB knows: what "Your builds" compares against.
    assert!(engine.ready().game_version.as_deref().is_some_and(|v| v.contains('_')), "{:?}", engine.ready().game_version);
    assert_eq!(engine.ready().bridge_version, 1);
    engine.ping(REQUEST_TIMEOUT).expect("ping");
    engine.quit();
}

#[test]
fn loads_pob_code_and_returns_stats() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut engine = Engine::start(&paths(), STARTUP_TIMEOUT).unwrap();
    let r = engine
        .load_pob_code(&fixture(), REQUEST_TIMEOUT)
        .expect("loads");

    assert_eq!(r.build.class.as_deref(), Some("Sorceress"));
    // The fixture says level 60 but allocates no passives; the level follows
    // the passives, like a new character's.
    assert_eq!(r.build.level, Some(1));
    assert_eq!(r.build.main_skill.as_deref(), Some("Fireball"));

    // The fixture's helmet gives +60 life and +30% fire / +25% cold resistance.
    // Stable (v0.26.0) adds the campaign's +10% from its Quest Rewards options
    // to the -60% base; newer PoB2 makes those quest passives you allocate,
    // and the fixture has none.
    let quests = if pob_engine::Channel::from_env() == pob_engine::Channel::Stable { 10.0 } else { 0.0 };
    assert_eq!(r.stat("FireResist"), Some(-30.0 + quests));
    assert_eq!(r.stat("ColdResist"), Some(-35.0 + quests));
    assert_eq!(r.stat("LightningResist"), Some(-60.0 + quests));
    assert!(r.stat("Life").unwrap() > 100.0, "life {:?}", r.stat("Life"));
    assert!(
        r.stat("TotalDPS").unwrap() > 0.0,
        "a Fireball build has hit DPS"
    );
    assert!(r.stat("TotalEHP").unwrap() > 0.0);

    // The sidebar is PoB's own formatting.
    let labels: Vec<_> = r
        .sidebar
        .iter()
        .filter_map(|l| l.label.as_deref())
        .collect();
    assert!(labels.contains(&"Total Life"), "sidebar labels: {labels:?}");
    assert!(
        labels.contains(&"Fire Resistance"),
        "sidebar labels: {labels:?}"
    );

    // calculate() on the loaded build gives the same numbers.
    let again = engine.calculate(REQUEST_TIMEOUT).unwrap();
    assert_eq!(again.stat("Life"), r.stat("Life"));
    assert_eq!(again.stat("TotalDPS"), r.stat("TotalDPS"));
    engine.quit();
}

#[test]
fn export_round_trips() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut engine = Engine::start(&paths(), STARTUP_TIMEOUT).unwrap();
    let first = engine.load_pob_code(&fixture(), REQUEST_TIMEOUT).unwrap();
    let exported = engine.export_pob_code(REQUEST_TIMEOUT).unwrap();
    assert!(
        exported.pob_xml.contains("<PathOfBuilding2"),
        "xml starts: {}",
        &exported.pob_xml[..80.min(exported.pob_xml.len())]
    );
    let second = engine
        .load_pob_code(&exported.pob_code, REQUEST_TIMEOUT)
        .unwrap();
    assert_eq!(first.stats, second.stats);
    engine.quit();
}

#[test]
fn bad_input_is_a_request_error_not_a_crash() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut engine = Engine::start(&paths(), STARTUP_TIMEOUT).unwrap();

    for bad in ["", "not a pob code!!", "eJzLSM3JyVcozy/KSQEAGgQEXQ"] {
        let err = engine.load_pob_code(bad, REQUEST_TIMEOUT).unwrap_err();
        assert!(
            matches!(err, EngineError::Request(_)),
            "{bad:?} gave {err:?}"
        );
    }
    // Still alive and usable afterwards.
    engine.ping(REQUEST_TIMEOUT).unwrap();
    engine.load_pob_code(&fixture(), REQUEST_TIMEOUT).unwrap();
    engine.quit();
}

#[test]
fn service_restarts_a_dead_engine() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut svc = EngineService::new(paths());
    let r1 = svc.load_pob_code(&fixture()).unwrap();
    svc.kill_for_test();
    // The next call starts a new process and reloads the build first.
    let r2 = svc.calculate().unwrap();
    assert_eq!(r1.stats, r2.stats);
}

#[test]
fn poe1_codes_get_a_plain_explanation() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut engine = Engine::start(&paths(), STARTUP_TIMEOUT).unwrap();

    // A Path of Building (PoE 1) code, as poe.ninja's PoE 1 builds give:
    // Chieftain, targetVersion 3_0, tree 3_30.
    let poe1 = "eNpdT0FuAjEMPMMrIt_pbrUXDhuQWFEJIdqq3XJFJjFgKWSrJGzb39cpVCBu9sx4xlNPv49O9RQid17D40MJirzpLPu9ho_2aTSG6WRYv2I6vOxmJ3aZmQwH9d-sMBrytnEY4zMeSUNzYNolZA9qi95y0rAMyOlHAHOVrTDgyVIA5agnJ8mlJCcMe0rr_2-qjWA909eqs3LTvs3nUOTsNhApNIl7ev8kI9cg8KDOi0pC3lhU5SV4YbPu9uOMVKC8uEcNZ-sie0vh4r7xL6EvXxU";
    let err = engine.load_pob_code(poe1, REQUEST_TIMEOUT).unwrap_err();
    let msg = format!("{err:?}");
    assert!(msg.contains("Path of Exile 1 build"), "{msg}");
    assert!(msg.contains("Chieftain, passive tree 3.30"), "{msg}");

    // PoE 2 codes still load.
    engine.load_pob_code(&fixture(), REQUEST_TIMEOUT).unwrap();
    engine.quit();
}
