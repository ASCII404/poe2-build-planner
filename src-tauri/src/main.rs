// Hide the extra console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(code) = poe2_build_planner_lib::headless(&args) {
        std::process::exit(code);
    }
    poe2_build_planner_lib::run()
}
