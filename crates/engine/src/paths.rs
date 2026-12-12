use std::path::{Path, PathBuf};

/// Where the engine's pieces live on disk.
#[derive(Debug, Clone)]
pub struct EnginePaths {
    /// The `pob-engine-host` executable.
    pub host_exe: PathBuf,
    /// `engine/bridge.lua`.
    pub bridge: PathBuf,
    /// The pinned PoB2 checkout (`engine/pob2`), containing `src/` and `runtime/`.
    pub pob_dir: PathBuf,
    /// Our extra Lua modules (`engine/lua`).
    pub lua_dir: PathBuf,
}

pub const HOST_EXE_NAME: &str = if cfg!(windows) {
    "pob-engine-host.exe"
} else {
    "pob-engine-host"
};

impl EnginePaths {
    /// Paths inside a source checkout: `<repo>/engine/...`, with the host
    /// executable next to `exe_dir` (normally `target/debug`).
    pub fn for_repo(repo_root: &Path, exe_dir: &Path) -> Self {
        let engine = repo_root.join("engine");
        Self {
            host_exe: exe_dir.join(HOST_EXE_NAME),
            bridge: engine.join("bridge.lua"),
            pob_dir: engine.join("pob2"),
            lua_dir: engine.join("lua"),
        }
    }

    /// Finds the engine for a development run: walks up from `start` until it
    /// finds a folder with `engine/bridge.lua`. Environment variables override
    /// each piece: `POB_ENGINE_HOST`, `POB_BRIDGE`, `POB2_DIR`, `POB_LUA_DIR`.
    pub fn discover(start: &Path, exe_dir: &Path) -> Option<Self> {
        let mut dir = Some(start);
        let mut found = None;
        while let Some(d) = dir {
            if d.join("engine").join("bridge.lua").is_file() {
                found = Some(Self::for_repo(d, exe_dir));
                break;
            }
            dir = d.parent();
        }
        let mut paths = found?;
        if let Some(v) = std::env::var_os("POB_ENGINE_HOST") {
            paths.host_exe = v.into();
        }
        if let Some(v) = std::env::var_os("POB_BRIDGE") {
            paths.bridge = v.into();
        }
        if let Some(v) = std::env::var_os("POB2_DIR") {
            paths.pob_dir = v.into();
        }
        if let Some(v) = std::env::var_os("POB_LUA_DIR") {
            paths.lua_dir = v.into();
        }
        Some(paths)
    }

    /// Explains what is missing, in words a developer can act on.
    pub fn check(&self) -> Result<(), String> {
        if !self.host_exe.is_file() {
            return Err(format!(
                "The engine host isn't built yet ({}). Run `npm run build:engine`.",
                self.host_exe.display()
            ));
        }
        if !self.bridge.is_file() {
            return Err(format!(
                "bridge.lua not found at {}.",
                self.bridge.display()
            ));
        }
        if !self.pob_dir.join("src").join("Launch.lua").is_file() {
            return Err(format!(
                "Path of Building 2 isn't downloaded yet ({}). Run `npm run fetch-pob2`.",
                self.pob_dir.display()
            ));
        }
        Ok(())
    }
}
