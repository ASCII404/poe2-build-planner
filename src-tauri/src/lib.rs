//! Desktop app: hosts the UI and owns the local Path of Building 2 engine.
//!
//! The engine runs as a child process (see crates/engine). It is started in
//! the background when the app opens, so the first calculation is quick.

mod build_links;
mod game_data;
mod library;
mod game_folder;
mod item_check;
mod item_filter;
mod updater;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use pob_engine::{CalcResult, Channel, EnginePaths, EngineService};
use serde::Serialize;
use tauri::{Emitter, Manager, State};

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum EngineStatus {
    Starting,
    Ready {
        pob_version: String,
        game_version: Option<String>,
        /// Which PoB2 is running: "stable" or "beta".
        channel: Channel,
        /// Set after a switch when the build couldn't be carried over.
        #[serde(skip_serializing_if = "Option::is_none")]
        note: Option<String>,
    },
    Failed { error: String, channel: Channel },
}

pub(crate) struct AppState {
    pub(crate) engine: Arc<Mutex<Option<EngineService>>>,
    status: Arc<Mutex<EngineStatus>>,
    /// The PoB2 the engine runs (Stable or Beta), kept in settings.json.
    channel: Arc<Mutex<Channel>>,
}

/// Where the engine files are. An installed or portable copy keeps them next
/// to the app (`engine/` in Tauri's resource folder, or beside the executable);
/// a source checkout (`npm run dev`) has them in the repository.
fn find_engine(app: &tauri::AppHandle, channel: Channel) -> Result<EnginePaths, String> {
    find_engine_files(app).map(|p| p.with_channel(channel))
}

fn find_engine_files(app: &tauri::AppHandle) -> Result<EnginePaths, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_dir = exe.parent().map(PathBuf::from).unwrap_or_default();
    let cwd = std::env::current_dir().unwrap_or_default();
    let bundled = |dir: &std::path::Path| {
        dir.join("engine").join("bridge.lua").is_file().then(|| EnginePaths::discover(dir, &exe_dir)).flatten()
    };
    app.path()
        .resource_dir()
        .ok()
        .and_then(|dir| bundled(&dir))
        .or_else(|| bundled(&exe_dir))
        .or_else(|| EnginePaths::discover(&cwd, &exe_dir))
        .or_else(|| EnginePaths::discover(&exe_dir, &exe_dir))
        .ok_or_else(|| {
            "Couldn't find the engine folder (engine/bridge.lua). Reinstall the app, or run it from the repository with `npm run dev`."
                .to_string()
        })
}

fn set_status(app: &tauri::AppHandle, status: &Arc<Mutex<EngineStatus>>, new: EngineStatus) {
    *status.lock().unwrap() = new.clone();
    let _ = app.emit("engine-status", new);
}

/// Starts (or restarts) the engine on a background thread, with the PoB2
/// picked in settings. `carry` is a build (PoB code) to load into it, so a
/// switch between Stable and Beta keeps the build.
fn start_engine(app: tauri::AppHandle, carry: Option<String>) {
    let state = app.state::<AppState>();
    let engine = state.engine.clone();
    let status = state.status.clone();
    let channel = *state.channel.lock().unwrap();
    set_status(&app, &status, EngineStatus::Starting);
    std::thread::spawn(move || {
        let result = find_engine(&app, channel).and_then(|paths| {
            let mut svc = EngineService::new(paths);
            let info = svc.ensure_started().map_err(|e| e.to_string())?;
            Ok((svc, info))
        });
        match result {
            Ok((mut svc, info)) => {
                let note = carry.and_then(|code| {
                    svc.load_pob_code(&code).err().map(|e| {
                        format!("Couldn't carry your build over to this engine ({e}). It starts empty; switch back to get it again.")
                    })
                });
                *engine.lock().unwrap() = Some(svc);
                set_status(
                    &app,
                    &status,
                    EngineStatus::Ready {
                        pob_version: info.pob_version,
                        game_version: info.game_version,
                        channel,
                        note,
                    },
                );
            }
            Err(error) => set_status(&app, &status, EngineStatus::Failed { error, channel }),
        }
    });
}

/// One of the two PoB2 versions, as the engine buttons show it.
#[derive(Debug, Clone, Serialize)]
struct ChannelInfo {
    id: Channel,
    label: String,
    tag: String,
    version: String,
    note: String,
    /// Its PoB2 is on disk (bundled, or downloaded by `npm run fetch-pob2`).
    available: bool,
    active: bool,
}

#[tauri::command]
fn engine_channels(app: tauri::AppHandle, state: State<'_, AppState>) -> Vec<ChannelInfo> {
    let active = *state.channel.lock().unwrap();
    let files = find_engine_files(&app).ok();
    // engine/pob2.json sits next to bridge.lua, in a checkout and in releases.
    let pins: serde_json::Value = files
        .as_ref()
        .and_then(|p| p.bridge.parent().map(|d| d.join("pob2.json")))
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    Channel::ALL
        .iter()
        .map(|&ch| {
            let pin = &pins["channels"][ch.id()];
            let text = |k: &str| pin[k].as_str().unwrap_or_default().to_string();
            let label = text("label");
            ChannelInfo {
                id: ch,
                label: if label.is_empty() { ch.id().to_string() } else { label },
                tag: text("tag"),
                version: text("version"),
                note: text("note"),
                available: files
                    .clone()
                    .map(|p| p.with_channel(ch).pob_dir.join("src").join("Launch.lua").is_file())
                    .unwrap_or(false),
                active: ch == active,
            }
        })
        .collect()
}

/// Switches the engine to the other PoB2 (Stable or Beta), keeps the choice,
/// and carries the current build over.
#[tauri::command]
async fn set_engine_channel(app: tauri::AppHandle, channel: String) -> Result<(), String> {
    let channel = Channel::parse(&channel).ok_or_else(|| format!("unknown engine: {channel}"))?;
    let state = app.state::<AppState>();
    let running = matches!(*state.status.lock().unwrap(), EngineStatus::Ready { channel: c, .. } if c == channel);
    if running {
        return Ok(());
    }
    let engine = state.engine.clone();
    let carry = tauri::async_runtime::spawn_blocking(move || {
        let mut svc = engine.lock().unwrap().take()?;
        let code = svc.export_pob_code().ok().map(|r| r.pob_code);
        svc.shutdown();
        code
    })
    .await
    .map_err(|e| e.to_string())?;
    *state.channel.lock().unwrap() = channel;
    let mut settings = read_settings(&app);
    settings["engine_channel"] = serde_json::json!(channel.id());
    // The switch works for this session even if the choice can't be saved.
    let _ = write_settings(&app, &settings);
    start_engine(app.clone(), carry);
    Ok(())
}

#[tauri::command]
fn engine_status(state: State<'_, AppState>) -> EngineStatus {
    state.status.lock().unwrap().clone()
}

#[tauri::command]
fn restart_engine(app: tauri::AppHandle, state: State<'_, AppState>) {
    if let Some(mut svc) = state.engine.lock().unwrap().take() {
        svc.shutdown();
    }
    start_engine(app, None);
}

/// Stops the engine process (before an update replaces its files).
pub(crate) fn stop_engine(app: &tauri::AppHandle) {
    if let Some(mut svc) = app.state::<AppState>().engine.lock().unwrap().take() {
        svc.shutdown();
    }
}

/// Runs `f` with the engine on a worker thread, so the UI stays responsive.
async fn with_engine<T: Send + 'static>(
    state: State<'_, AppState>,
    f: impl FnOnce(&mut EngineService) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let engine = state.engine.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = engine.lock().unwrap();
        let svc = guard
            .as_mut()
            .ok_or_else(|| "The engine is still starting. Try again in a moment.".to_string())?;
        f(svc)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Loads a PoB code that the user pasted and returns the calculated stats.
#[tauri::command]
async fn load_pob_code(state: State<'_, AppState>, code: String) -> Result<CalcResult, String> {
    let code = code.trim().to_string();
    if code.is_empty() {
        return Err("Paste a Path of Building code first.".into());
    }
    // A link from a build site: download the code behind it (only from the
    // sites Path of Building itself imports from).
    let code = if code.starts_with("http://") || code.starts_with("https://") {
        tauri::async_runtime::spawn_blocking(move || build_links::fetch_code(&code))
            .await
            .map_err(|e| e.to_string())??
    } else {
        code
    };
    with_engine(state, move |svc| {
        svc.load_pob_code(&code).map_err(|e| e.to_string())
    })
    .await
}

/// Runs a build-editor command on the engine (get_tree, toggle_node,
/// set_skills, equip_item, ...). See engine/README.md for the list.
#[tauri::command]
async fn engine_call(
    state: State<'_, AppState>,
    cmd: String,
    args: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    if !pob_engine::is_editing_command(&cmd) && !pob_engine::is_reading_command(&cmd) {
        return Err(format!("unknown engine command: {cmd}"));
    }
    let args = args.unwrap_or_else(|| serde_json::json!({}));
    with_engine(state, move |svc| {
        svc.call(&cmd, args).map_err(|e| e.to_string())
    })
    .await
}

/// Exports the loaded build as a PoB code.
#[tauri::command]
async fn export_pob_code(state: State<'_, AppState>) -> Result<String, String> {
    with_engine(state, |svc| {
        svc.export_pob_code()
            .map(|r| r.pob_code)
            .map_err(|e| e.to_string())
    })
    .await
}

/// The app's own settings file (in the OS's app config folder).
fn settings_path(app: &tauri::AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("settings.json"))
}

fn read_settings(app: &tauri::AppHandle) -> serde_json::Value {
    settings_path(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .filter(|v: &serde_json::Value| v.is_object())
        .unwrap_or_else(|| serde_json::json!({}))
}

fn write_settings(app: &tauri::AppHandle, settings: &serde_json::Value) -> Result<(), String> {
    let path = settings_path(app).ok_or("Couldn't find the app's settings folder.")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Couldn't create {}: {e}", dir.display()))?;
    }
    std::fs::write(&path, serde_json::to_string_pretty(settings).unwrap_or_default())
        .map_err(|e| format!("Couldn't save settings: {e}"))
}

/// Where Build Planner files go: a folder picked with "Change folder", else
/// the game's folder found in Documents (or a Steam Proton prefix on Linux).
fn build_folder(app: &tauri::AppHandle) -> game_folder::FolderInfo {
    let custom = read_settings(app)["build_folder"].as_str().map(PathBuf::from);
    game_folder::resolve(custom, app.path().document_dir().ok(), app.path().home_dir().ok())
}

/// The BuildPlanner folder, or a message saying it wasn't found.
fn build_planner_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let info = build_folder(app);
    match (info.found, info.path) {
        (true, Some(path)) => Ok(PathBuf::from(path)),
        _ => Err(format!(
            "Couldn't find Path of Exile 2's folder (looked in {}). Start the game once so it makes its folder, or pick it with Change folder.",
            if info.looked_in.is_empty() { "your Documents folder".to_string() } else { info.looked_in.join(", ") }
        )),
    }
}

#[tauri::command]
fn build_folder_info(app: tauri::AppHandle) -> game_folder::FolderInfo {
    build_folder(&app)
}

/// Remembers a folder picked by hand (the game's folder or its BuildPlanner
/// folder), or forgets it with no path so the folder is found again.
#[tauri::command]
fn set_build_folder(app: tauri::AppHandle, path: Option<String>) -> Result<game_folder::FolderInfo, String> {
    let mut settings = read_settings(&app);
    match path.filter(|p| !p.trim().is_empty()) {
        Some(p) => {
            let dir = game_folder::normalize_choice(std::path::Path::new(&p));
            settings["build_folder"] = serde_json::json!(dir.display().to_string());
        }
        None => {
            settings.as_object_mut().map(|o| o.remove("build_folder"));
        }
    }
    write_settings(&app, &settings)?;
    Ok(build_folder(&app))
}

/// Keeps a file name inside the target folder.
fn safe_build_file_name(name: &str) -> String {
    let mut clean: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "\\/:*?\"<>|".contains(c) {
                '-'
            } else {
                c
            }
        })
        .collect();
    clean = clean.trim().trim_matches('.').to_string();
    if clean.is_empty() {
        clean = "Build".into();
    }
    if !clean.to_lowercase().ends_with(".build") {
        clean.push_str(".build");
    }
    clean
}

#[derive(Serialize)]
struct SavedBuildFile {
    path: String,
    file_name: String,
    folder: String,
    replaced: bool,
}

/// Exports the current build with PoB's .build exporter and writes it to the
/// game's BuildPlanner folder. Only runs when the user clicks Export.
#[tauri::command]
async fn save_build_file(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    name: Option<String>,
) -> Result<SavedBuildFile, String> {
    let args = serde_json::json!({ "name": name });
    let exported = with_engine(state, move |svc| {
        svc.call("export_build_file", args)
            .map_err(|e| e.to_string())
    })
    .await?;
    let json = exported["json"]
        .as_str()
        .ok_or("The engine returned no .build data.")?;
    let file_name = safe_build_file_name(exported["file_name"].as_str().unwrap_or("Build"));
    let dir = build_planner_dir(&app)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Couldn't create {}: {e}", dir.display()))?;
    let path = dir.join(&file_name);
    let replaced = path.exists();
    std::fs::write(&path, json).map_err(|e| format!("Couldn't write {}: {e}", path.display()))?;
    Ok(SavedBuildFile {
        path: path.display().to_string(),
        file_name,
        folder: dir.display().to_string(),
        replaced,
    })
}

/// Opens the game's BuildPlanner folder in the system file manager (made
/// first if needed). Only runs when the user clicks "Open folder".
#[tauri::command]
fn open_build_folder(app: tauri::AppHandle) -> Result<(), String> {
    let dir = build_planner_dir(&app)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("Couldn't create {}: {e}", dir.display()))?;
    open_in_file_manager(&dir)
}

fn open_in_file_manager(dir: &std::path::Path) -> Result<(), String> {
    let opener = if cfg!(target_os = "windows") {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::process::Command::new(opener)
        .arg(dir)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't open {}: {e}", dir.display()))
}

/// The game's item filter folder and the filters in it (its own and the
/// ones followed on the website).
#[derive(Serialize)]
struct FilterFolder {
    folder: Option<String>,
    found: bool,
    files: Vec<item_filter::FilterFile>,
    error: Option<String>,
}

#[tauri::command]
fn filter_folder(app: tauri::AppHandle) -> FilterFolder {
    match build_planner_dir(&app) {
        Ok(bp) => {
            let game = item_filter::game_dir(&bp);
            FilterFolder {
                folder: Some(game.display().to_string()),
                found: game.is_dir(),
                files: item_filter::list(&game),
                error: None,
            }
        }
        Err(e) => FilterFolder { folder: None, found: false, files: vec![], error: Some(e) },
    }
}

/// Reads one listed filter, to put the build's rules on top of it.
#[tauri::command]
fn read_filter(app: tauri::AppHandle, name: String) -> Result<String, String> {
    let game = item_filter::game_dir(&build_planner_dir(&app)?);
    item_filter::read(&game, &name)
}

/// Writes the made filter into the game's folder. Only runs when the player
/// clicks Save; a file this app didn't make is never replaced.
#[tauri::command]
fn save_filter(app: tauri::AppHandle, name: String, text: String) -> Result<item_filter::WrittenFilter, String> {
    let game = item_filter::game_dir(&build_planner_dir(&app)?);
    item_filter::write(&game, &name, &text)
}

/// Opens the game's filter folder. Only runs when the player clicks it.
#[tauri::command]
fn open_filter_folder(app: tauri::AppHandle) -> Result<(), String> {
    let dir = item_filter::game_dir(&build_planner_dir(&app)?);
    open_in_file_manager(&dir)
}

#[derive(Serialize)]
struct ItemCheckSettings {
    /// The hotkey in use, None when it's off.
    hotkey: Option<String>,
    default_hotkey: &'static str,
    /// Why the saved hotkey couldn't be used, if it couldn't.
    error: Option<String>,
}

fn item_check_settings_now(app: &tauri::AppHandle, error: Option<String>) -> ItemCheckSettings {
    ItemCheckSettings {
        hotkey: app.state::<item_check::CheckState>().hotkey.lock().unwrap().clone(),
        default_hotkey: item_check::DEFAULT_HOTKEY,
        error,
    }
}

#[tauri::command]
fn item_check_settings(app: tauri::AppHandle) -> ItemCheckSettings {
    let wanted = item_check::hotkey_from_settings(&read_settings(&app));
    let active = app.state::<item_check::CheckState>().hotkey.lock().unwrap().clone();
    let error = match (&wanted, &active) {
        (Some(w), None) => Some(format!("{w} couldn't be used as the hotkey. Another program may already use it; pick another.")),
        _ => None,
    };
    item_check_settings_now(&app, error)
}

/// Sets the item check hotkey ("" or none turns it off) and keeps it.
#[tauri::command]
fn set_item_check_hotkey(app: tauri::AppHandle, hotkey: Option<String>) -> Result<ItemCheckSettings, String> {
    let hotkey = hotkey.map(|h| h.trim().to_string()).filter(|h| !h.is_empty());
    if let Some(h) = &hotkey {
        item_check::parse_hotkey(h)?;
    }
    item_check::register(&app, hotkey.clone())?;
    let mut settings = read_settings(&app);
    settings["item_check_hotkey"] = serde_json::json!(hotkey.unwrap_or_default());
    write_settings(&app, &settings)?;
    Ok(item_check_settings_now(&app, None))
}

/// The last item check, for the item check window when it opens.
#[tauri::command]
fn last_item_check(app: tauri::AppHandle) -> item_check::CheckResult {
    app.state::<item_check::CheckState>().last.lock().unwrap().clone()
}

/// Same as pressing the hotkey: checks the item on the clipboard now.
#[tauri::command]
fn run_item_check(app: tauri::AppHandle) {
    item_check::on_hotkey(&app);
}

#[tauri::command]
fn hide_item_check(app: tauri::AppHandle) {
    if let Some(w) = app.get_webview_window(item_check::WINDOW) {
        let _ = w.hide();
    }
}

/// Whether game data (item pictures, Atlas tree, keywords) was imported, and
/// the install it comes from or would come from.
#[tauri::command]
async fn game_data_status(app: tauri::AppHandle) -> game_data::GameDataStatus {
    let saved = read_settings(&app)["game_install"].as_str().map(String::from);
    tauri::async_runtime::spawn_blocking(move || game_data::status(&app, saved))
        .await
        .unwrap_or(game_data::GameDataStatus { imported: false, game_dir: None, summary: None, imported_at: None, stale: false })
}

/// Reads item pictures, the Atlas tree and keyword texts from the player's
/// Path of Exile 2 install (read-only). Only runs when the player asks.
#[tauri::command]
async fn import_game_data(app: tauri::AppHandle, game_dir: String) -> Result<poe2_gamedata::Summary, String> {
    let dir = PathBuf::from(game_dir.trim());
    let app2 = app.clone();
    let summary = tauri::async_runtime::spawn_blocking(move || game_data::import(&app2, &dir))
        .await
        .map_err(|e| e.to_string())??;
    let mut settings = read_settings(&app);
    if let Some(dir) = poe2_gamedata::detect::normalize(std::path::Path::new(game_dir.trim())) {
        settings["game_install"] = serde_json::json!(dir.display().to_string());
    }
    let _ = write_settings(&app, &settings);
    Ok(summary)
}

/// Looks for a newer release on GitHub.
#[tauri::command]
async fn check_update(app: tauri::AppHandle) -> Result<updater::UpdateInfo, String> {
    tauri::async_runtime::spawn_blocking(move || updater::check(&app))
        .await
        .map_err(|e| e.to_string())?
}

/// Downloads and installs the newest release, then restarts. Only runs when
/// the user presses "Update now".
#[tauri::command]
async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    updater::install(app).await
}

/// Opens the project's release page in the browser.
#[tauri::command]
fn open_release_page(url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/ASCII404/poe2-build-planner/") {
        return Err("Not a release page of this app.".into());
    }
    let (opener, args): (&str, Vec<&str>) = if cfg!(target_os = "windows") {
        ("rundll32", vec!["url.dll,FileProtocolHandler", &url])
    } else if cfg!(target_os = "macos") {
        ("open", vec![&url])
    } else {
        ("xdg-open", vec![&url])
    };
    std::process::Command::new(opener)
        .args(args)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't open the browser: {e}"))
}

// --- Your builds (saved in the app) -------------------------------------------

#[tauri::command]
fn list_saved_builds(app: tauri::AppHandle) -> Result<Vec<library::SavedBuildInfo>, String> {
    Ok(library::list(&library::library_dir(&app)?))
}

#[tauri::command]
fn save_to_library(app: tauri::AppHandle, build: library::SaveRequest) -> Result<library::SavedBuildInfo, String> {
    let version = app.package_info().version.to_string();
    library::save(&library::library_dir(&app)?, build, &version)
}

#[tauri::command]
fn load_saved_build(app: tauri::AppHandle, id: String) -> Result<library::SavedBuild, String> {
    library::load(&library::library_dir(&app)?, &id)
}

#[tauri::command]
fn rename_saved_build(app: tauri::AppHandle, id: String, name: String) -> Result<library::SavedBuildInfo, String> {
    library::rename(&library::library_dir(&app)?, &id, &name)
}

#[tauri::command]
fn delete_saved_build(app: tauri::AppHandle, id: String) -> Result<(), String> {
    library::delete(&library::library_dir(&app)?, &id)
}

/// Command-line modes that run without a window (the Windows installer
/// imports game data this way). Returns the exit code, or None to start the app.
pub fn headless(args: &[String]) -> Option<i32> {
    (args.first().map(String::as_str) == Some("--import-game-data")).then(|| game_data::headless(&args[1..]))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        item_check::on_hotkey(app);
                    }
                })
                .build(),
        )
        .manage(item_check::CheckState::default())
        .register_uri_scheme_protocol("gamedata", |ctx, request| game_data::serve(ctx.app_handle(), &request))
        .manage(AppState {
            engine: Arc::new(Mutex::new(None)),
            status: Arc::new(Mutex::new(EngineStatus::Starting)),
            channel: Arc::new(Mutex::new(Channel::default())),
        })
        .setup(|app| {
            updater::cleanup();
            // The engine picked last time; POB2_CHANNEL (stable/beta) wins in development.
            let saved = read_settings(app.handle())["engine_channel"].as_str().and_then(Channel::parse);
            let channel = std::env::var("POB2_CHANNEL").ok().and_then(|v| Channel::parse(&v)).or(saved).unwrap_or_default();
            *app.state::<AppState>().channel.lock().unwrap() = channel;
            start_engine(app.handle().clone(), None);
            // The item check hotkey; if another program has it, the app
            // still starts and the setting says so.
            let hotkey = item_check::hotkey_from_settings(&read_settings(app.handle()));
            let _ = item_check::register(app.handle(), hotkey);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            engine_status,
            restart_engine,
            engine_channels,
            set_engine_channel,
            load_pob_code,
            export_pob_code,
            engine_call,
            save_build_file,
            open_build_folder,
            filter_folder,
            read_filter,
            save_filter,
            open_filter_folder,
            item_check_settings,
            set_item_check_hotkey,
            last_item_check,
            run_item_check,
            hide_item_check,
            build_folder_info,
            set_build_folder,
            game_data_status,
            import_game_data,
            check_update,
            install_update,
            open_release_page,
            list_saved_builds,
            save_to_library,
            load_saved_build,
            rename_saved_build,
            delete_saved_build
        ])
        .build(tauri::generate_context!())
        .expect("error while building the app")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(mut svc) = app.state::<AppState>().engine.lock().unwrap().take() {
                    svc.shutdown();
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::safe_build_file_name;

    #[test]
    fn build_file_names_stay_in_the_folder() {
        assert_eq!(
            safe_build_file_name("My Build [1.0].build"),
            "My Build [1.0].build"
        );
        assert_eq!(safe_build_file_name("../../evil"), "-..-evil.build");
        assert_eq!(safe_build_file_name("a\\b:c"), "a-b-c.build");
        assert_eq!(safe_build_file_name(""), "Build.build");
    }
}
