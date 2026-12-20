//! Command-line import, for testing:
//!   poe2-gamedata <game folder | --find> <out dir> [--schema schema.json]
//!   poe2-gamedata --export <art-export/files or atlas-export/files> <out dir> [--schema ...]
//!   poe2-gamedata --tables <files dir> <out.json> [--schema ...]   (dump tables like tables.json)
//!   poe2-gamedata --inventory <game folder> <out dir>   (only the inventory panel art, e.g. into public/)
use std::path::PathBuf;

use poe2_gamedata::{
    bundle::Bundles, detect, ExportDir, GameFiles, Reader, Schema, BUNDLED_SCHEMA, TABLES,
};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let schema_text = match args.iter().position(|a| a == "--schema") {
        Some(i) => std::fs::read_to_string(&args[i + 1]).expect("schema file"),
        None => BUNDLED_SCHEMA.to_string(),
    };
    let schema = Schema::from_json(&schema_text).expect("schema");
    let pos: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let mode = args.first().map(String::as_str).unwrap_or("");
    let mut files: Box<dyn GameFiles> = match mode {
        "--tables" if PathBuf::from(pos[0]).join("Bundles2").is_dir() => {
            Box::new(Bundles::open(&PathBuf::from(pos[0])).unwrap())
        }
        "--export" | "--tables" => Box::new(ExportDir(PathBuf::from(pos[0]))),
        "--find" => {
            let dir = detect::find(std::env::var_os("HOME").map(PathBuf::from).as_deref())
                .expect("no install found");
            eprintln!("found {}", dir.display());
            Box::new(Bundles::open(&dir).unwrap())
        }
        "--compare" => {
            // Every file of an export folder that's in a staged bundle must match.
            let mut b = Bundles::open(&PathBuf::from(pos[0])).unwrap();
            b.missing = Some(Default::default());
            let root = PathBuf::from(pos[1]);
            let (mut same, mut diff, mut skipped) = (0, 0, 0);
            let mut stack = vec![root.clone()];
            while let Some(d) = stack.pop() {
                for e in std::fs::read_dir(&d).unwrap().flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        stack.push(p);
                        continue;
                    }
                    let rel = p
                        .strip_prefix(&root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    match b.read(&rel) {
                        Ok(Some(bytes)) if bytes == std::fs::read(&p).unwrap() => same += 1,
                        Ok(Some(_)) => {
                            diff += 1;
                            eprintln!("differs: {rel}");
                        }
                        _ => skipped += 1,
                    }
                }
            }
            println!("same {same}, differ {diff}, not staged {skipped}");
            return;
        }
        "--inventory" => {
            let mut b = Bundles::open(&PathBuf::from(pos[0])).unwrap();
            let mut r = Reader::new(&mut b, &schema);
            let n = poe2_gamedata::inventory::convert(&mut r, &PathBuf::from(pos[1])).unwrap();
            println!("{n} pictures");
            for p in r.problems {
                eprintln!("{p}");
            }
            return;
        }
        "--missing" => {
            let mut b = Bundles::open(&PathBuf::from(pos[0])).unwrap();
            b.missing = Some(Default::default());
            let schema2 = Schema::from_json(&schema_text).unwrap();
            let tmp = std::env::temp_dir().join("poe2gd-missing");
            let _ = poe2_gamedata::import(&mut b, &schema2, &tmp, &mut |_, _| {});
            for m in b.missing.unwrap() {
                println!("{m}");
            }
            return;
        }
        _ => {
            let b = Bundles::open(&PathBuf::from(pos[0])).unwrap();
            eprintln!("{} files in the index", b.file_count());
            Box::new(b)
        }
    };
    let out = PathBuf::from(pos[if mode == "--find" { 0 } else { 1 }]);
    if mode == "--tables" {
        let mut r = Reader::new(files.as_mut(), &schema);
        let t = r.tables(TABLES);
        let map: serde_json::Map<String, serde_json::Value> = TABLES
            .iter()
            .map(|n| (n.to_string(), serde_json::json!(t.get(n))))
            .collect();
        std::fs::write(&out, serde_json::to_string(&map).unwrap()).unwrap();
        eprintln!("problems: {:?}", r.problems);
        return;
    }
    let started = std::time::Instant::now();
    let mut last = String::new();
    let summary = poe2_gamedata::import(files.as_mut(), &schema, &out, &mut |step, f| {
        let line = format!("{step} {:.0}%", f * 100.0);
        if line != last {
            eprintln!("{line}");
            last = line;
        }
    })
    .unwrap();
    println!("{}", serde_json::to_string_pretty(&summary).unwrap());
    eprintln!("took {:.1}s", started.elapsed().as_secs_f32());
}
