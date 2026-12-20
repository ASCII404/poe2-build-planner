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

/// Which Path of Building 2 the engine runs. Both are pinned in
/// `engine/pob2.json` and downloaded side by side by `npm run fetch-pob2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Channel {
    /// The latest PoB2 release (a v0.x tag), in `engine/pob2-stable`.
    Stable,
    /// A newer PoB2 development commit, in `engine/pob2`.
    #[default]
    Beta,
}

impl Channel {
    pub const ALL: [Channel; 2] = [Channel::Stable, Channel::Beta];

    pub fn id(self) -> &'static str {
        match self {
            Channel::Stable => "stable",
            Channel::Beta => "beta",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "stable" => Some(Channel::Stable),
            "beta" => Some(Channel::Beta),
            _ => None,
        }
    }

    /// The folder inside `engine/` that holds this channel's PoB2.
    pub fn pob_folder(self) -> &'static str {
        match self {
            Channel::Stable => "pob2-stable",
            Channel::Beta => "pob2",
        }
    }

    /// `POB2_CHANNEL` (stable or beta), else Beta. Lets tests and
    /// `npm run dev` run against either PoB2.
    pub fn from_env() -> Self {
        std::env::var("POB2_CHANNEL").ok().and_then(|v| Self::parse(&v)).unwrap_or_default()
    }
}

pub const HOST_EXE_NAME: &str = if cfg!(windows) {
    "pob-engine-host.exe"
} else {
    "pob-engine-host"
};

impl EnginePaths {
    /// Paths inside a source checkout: `<repo>/engine/...`, with the host
    /// executable next to `exe_dir` (normally `target/debug`). The PoB2 is
    /// the one `POB2_CHANNEL` names (Beta when unset).
    pub fn for_repo(repo_root: &Path, exe_dir: &Path) -> Self {
        let engine = repo_root.join("engine");
        Self {
            host_exe: exe_dir.join(HOST_EXE_NAME),
            bridge: engine.join("bridge.lua"),
            pob_dir: engine.join(Channel::from_env().pob_folder()),
            lua_dir: engine.join("lua"),
        }
    }

    /// The same engine with the other PoB2 (`engine/pob2` or
    /// `engine/pob2-stable`, next to bridge.lua). `POB2_DIR` still wins.
    pub fn with_channel(mut self, channel: Channel) -> Self {
        if std::env::var_os("POB2_DIR").is_none() {
            if let Some(engine) = self.bridge.parent() {
                self.pob_dir = engine.join(channel.pob_folder());
            }
        }
        self
    }

    /// Which engine `pob_dir` is: Stable when it is the `pob2-stable`
    /// folder, Beta otherwise. `POB_ENGINE_CHANNEL` (stable or beta) wins,
    /// for a PoB2 kept somewhere else (`POB2_DIR`).
    pub fn channel(&self) -> Channel {
        if let Some(c) = std::env::var("POB_ENGINE_CHANNEL").ok().and_then(|v| Channel::parse(&v)) {
            return c;
        }
        if self.pob_dir.file_name().and_then(|n| n.to_str()) == Some(Channel::Stable.pob_folder()) {
            Channel::Stable
        } else {
            Channel::Beta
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
                "This Path of Building 2 isn't downloaded yet ({}). Run `npm run fetch-pob2`.",
                self.pob_dir.display()
            ));
        }
        Ok(())
    }
}
