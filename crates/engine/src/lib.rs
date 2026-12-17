//! Client for the Path of Building 2 engine.
//!
//! The engine runs as a child process (`pob-engine-host`, which embeds LuaJIT
//! and runs `engine/bridge.lua`). We talk to it with one JSON object per line
//! over stdin/stdout. See docs/SPEC.md section 6.
//!
//! [`Engine`] is the low-level process handle. [`EngineService`] wraps it with
//! the restart rules: if the process crashes or a request times out, the next
//! request starts a fresh process (and the build is reloaded if one was loaded).

mod paths;
mod process;
mod types;

pub use paths::{Channel, EnginePaths};
pub use process::{Engine, EngineError};
pub use types::{BuildSummary, CalcResult, ExportResult, ReadyInfo, SidebarLine};

use std::time::Duration;

/// Startup can take several seconds (PoB loads its tree and item data).
pub const STARTUP_TIMEOUT: Duration = Duration::from_secs(90);
/// Most requests take well under a second; big builds can take a few.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

/// The one interface the app uses: `calculate(build) -> stats`.
/// Restarts the engine process when it crashes or hangs.
pub struct EngineService {
    paths: EnginePaths,
    engine: Option<Engine>,
    /// The last build successfully loaded, replayed after a restart.
    loaded_code: Option<String>,
}

impl EngineService {
    pub fn new(paths: EnginePaths) -> Self {
        Self {
            paths,
            engine: None,
            loaded_code: None,
        }
    }

    pub fn paths(&self) -> &EnginePaths {
        &self.paths
    }

    /// Starts the engine now if it isn't running, and returns its version info.
    pub fn ensure_started(&mut self) -> Result<ReadyInfo, EngineError> {
        if let Some(e) = &mut self.engine {
            if e.is_alive() {
                return Ok(e.ready().clone());
            }
        }
        self.engine = None;
        let mut engine = Engine::start(&self.paths, STARTUP_TIMEOUT)?;
        if let Some(code) = &self.loaded_code {
            // Best effort: the build was valid before the restart.
            let _ = engine.load_pob_code(code, REQUEST_TIMEOUT);
        }
        let info = engine.ready().clone();
        self.engine = Some(engine);
        Ok(info)
    }

    fn with_engine<T>(
        &mut self,
        mut f: impl FnMut(&mut Engine) -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        for attempt in 0..2 {
            self.ensure_started()?;
            let engine = self.engine.as_mut().expect("engine started");
            match f(engine) {
                Err(e) if e.needs_restart() && attempt == 0 => {
                    // Kill the broken process; the loop starts a fresh one.
                    if let Some(mut dead) = self.engine.take() {
                        dead.kill();
                    }
                }
                Err(e) if e.needs_restart() => {
                    if let Some(mut dead) = self.engine.take() {
                        dead.kill();
                    }
                    return Err(e);
                }
                other => return other,
            }
        }
        unreachable!()
    }

    /// Loads a PoB code (the text PoB's Import/Export tab produces) and
    /// returns the calculated stats.
    pub fn load_pob_code(&mut self, code: &str) -> Result<CalcResult, EngineError> {
        let code = code.trim().to_string();
        let result = self.with_engine(|e| e.load_pob_code(&code, REQUEST_TIMEOUT))?;
        self.loaded_code = Some(code);
        Ok(result)
    }

    /// Sends any bridge command (see engine/README.md) and returns its raw
    /// JSON result. Editing commands change the build, so afterwards the
    /// service keeps a PoB-code snapshot to restore after a crash.
    pub fn call(
        &mut self,
        cmd: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, EngineError> {
        let result = self.with_engine(|e| e.request(cmd, body.clone(), REQUEST_TIMEOUT))?;
        if is_editing_command(cmd) {
            if let Ok(snapshot) = self.with_engine(|e| e.export_pob_code(REQUEST_TIMEOUT)) {
                self.loaded_code = Some(snapshot.pob_code);
            }
        }
        Ok(result)
    }

    /// Recalculates the loaded build.
    pub fn calculate(&mut self) -> Result<CalcResult, EngineError> {
        self.with_engine(|e| e.calculate(REQUEST_TIMEOUT))
    }

    /// Exports the loaded build as a PoB code.
    pub fn export_pob_code(&mut self) -> Result<ExportResult, EngineError> {
        self.with_engine(|e| e.export_pob_code(REQUEST_TIMEOUT))
    }

    /// Kills the process without telling the service, to test restarts.
    #[doc(hidden)]
    pub fn kill_for_test(&mut self) {
        if let Some(e) = &mut self.engine {
            e.kill();
        }
    }

    /// Stops the engine process.
    pub fn shutdown(&mut self) {
        if let Some(mut e) = self.engine.take() {
            e.quit();
        }
    }
}

/// Commands that change the build (as opposed to reading it).
pub fn is_editing_command(cmd: &str) -> bool {
    matches!(
        cmd,
        "new_build"
            | "set_class"
            | "set_ascendancy"
            | "toggle_node"
            | "set_attribute"
            | "reset_tree"
            | "set_skills"
            | "set_main_skill"
            | "set_full_dps"
            | "equip_item"
            | "unequip_item"
            | "import_build_file"
            | "set_config"
    )
}

/// Commands that only read the build.
pub fn is_reading_command(cmd: &str) -> bool {
    matches!(
        cmd,
        "ping"
            | "calculate"
            | "get_tree"
            | "get_state"
            | "preview_node"
            | "list_gems"
            | "search_uniques"
            | "search_items"
            | "filter_info"
            | "check_item"
            | "support_fit"
            | "item_impact"
            | "skill_damage"
            | "stat_breakdown"
            | "gem_details"
            | "craft_options"
            | "craft_preview"
            | "config_options"
            | "export_build_file"
    )
}

impl Drop for EngineService {
    fn drop(&mut self) {
        self.shutdown();
    }
}
