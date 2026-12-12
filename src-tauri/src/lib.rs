//! Desktop app: hosts the UI and owns the local Path of Building 2 engine.
//!
//! The engine runs as a child process (see crates/engine). It is started in
//! the background when the app opens, so the first calculation is quick.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use pob_engine::{CalcResult, EnginePaths, EngineService};
use serde::Serialize;
use tauri::{Emitter, Manager, State};

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum EngineStatus {
    Starting,
    Ready { pob_version: String },
    Failed { error: String },
}

struct AppState {
    engine: Arc<Mutex<Option<EngineService>>>,
    status: Arc<Mutex<EngineStatus>>,
}

/// Where the engine files are. For now the app runs from a source checkout
/// (`npm run dev`); bundling the engine into an installer comes later.
fn find_engine() -> Result<EnginePaths, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_dir = exe.parent().map(PathBuf::from).unwrap_or_default();
    let cwd = std::env::current_dir().unwrap_or_default();
    EnginePaths::discover(&cwd, &exe_dir)
        .or_else(|| EnginePaths::discover(&exe_dir, &exe_dir))
        .ok_or_else(|| {
            "Couldn't find the engine folder (engine/bridge.lua). Run the app from the repository with `npm run dev`."
                .to_string()
        })
}

fn set_status(app: &tauri::AppHandle, status: &Arc<Mutex<EngineStatus>>, new: EngineStatus) {
    *status.lock().unwrap() = new.clone();
    let _ = app.emit("engine-status", new);
}

/// Starts (or restarts) the engine on a background thread.
fn start_engine(app: tauri::AppHandle) {
    let state = app.state::<AppState>();
    let engine = state.engine.clone();
    let status = state.status.clone();
    set_status(&app, &status, EngineStatus::Starting);
    std::thread::spawn(move || {
        let result = find_engine().and_then(|paths| {
            let mut svc = EngineService::new(paths);
            let info = svc.ensure_started().map_err(|e| e.to_string())?;
            Ok((svc, info))
        });
        match result {
            Ok((svc, info)) => {
                *engine.lock().unwrap() = Some(svc);
                set_status(
                    &app,
                    &status,
                    EngineStatus::Ready {
                        pob_version: info.pob_version,
                    },
                );
            }
            Err(error) => set_status(&app, &status, EngineStatus::Failed { error }),
        }
    });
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
    start_engine(app);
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
    if code.starts_with("http://") || code.starts_with("https://") {
        return Err(
            "Links aren't supported yet. In Path of Building or on the build site, copy the build code itself (Import/Export Build > Generate)."
                .into(),
        );
    }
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState {
            engine: Arc::new(Mutex::new(None)),
            status: Arc::new(Mutex::new(EngineStatus::Starting)),
        })
        .setup(|app| {
            start_engine(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            engine_status,
            restart_engine,
            load_pob_code,
            export_pob_code,
            engine_call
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
