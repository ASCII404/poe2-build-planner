//! In-app updates from the project's GitHub releases.
//!
//! - Installed on Windows (NSIS) and the Linux AppImage: Tauri's updater
//!   downloads the new installer / AppImage named in the release's
//!   `latest.json` and installs it.
//! - Portable zip / tar.gz: the new archive is downloaded, its signature
//!   checked, and the files next to the app are swapped, then the app restarts.
//! - The .deb (and builds without an update key): a link to the release page.
//!
//! Every download is checked against the release signing key compiled in
//! (`POE2BP_UPDATER_PUBKEY`, set by the release workflow), so only builds
//! from the project's release workflow are installed.

use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::UpdaterExt;

use crate::build_links::USER_AGENT;

const REPO: &str = "ASCII404/poe2-build-planner";
/// The release workflow sets this when it builds with a signing key.
const PUBKEY: Option<&str> = option_env!("POE2BP_UPDATER_PUBKEY");
const OLD_DIR: &str = ".update-old";
const NEW_DIR: &str = ".update-new";

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: Option<String>,
    pub available: bool,
    /// installer, appimage, portable, deb, dev or other
    pub kind: &'static str,
    /// Whether "Update now" can install it; otherwise the page link is shown.
    pub can_install: bool,
    pub page: String,
    pub notes: Option<String>,
    /// This copy's build number (0 for local builds).
    pub build: u64,
    /// The latest release's build number, from its latest.json (0 if unknown).
    pub latest_build: u64,
    /// The update is a republished patch of the same version.
    pub patch: bool,
}

/// Build number of this copy: the release workflow's run number, so a
/// version republished with fixes (same number, later build) counts as an
/// update too.
pub fn own_build() -> u64 {
    option_env!("POE2BP_BUILD")
        .and_then(|b| b.trim().parse().ok())
        .unwrap_or(0)
}

/// Whether a release (version + build) is an update for this copy.
pub fn is_update(latest: &str, latest_build: u64, current: &str, build: u64) -> bool {
    is_newer(latest, current)
        || (parse_version(latest).is_some()
            && parse_version(latest) == parse_version(current)
            && latest_build > build)
}

/// The build number in a release's latest.json (0 when it has none).
fn release_build(release: &serde_json::Value) -> u64 {
    let Some(url) = release["assets"].as_array().and_then(|a| {
        a.iter()
            .find(|x| x["name"] == "latest.json")
            .and_then(|x| x["browser_download_url"].as_str())
    }) else {
        return 0;
    };
    agent()
        .get(url)
        .header("User-Agent", USER_AGENT)
        .call()
        .ok()
        .and_then(|mut r| {
            r.body_mut()
                .with_config()
                .limit(1024 * 1024)
                .read_to_string()
                .ok()
        })
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|j| j["build"].as_u64())
        .unwrap_or(0)
}

#[derive(Clone, Serialize)]
struct Progress {
    step: String,
    fraction: Option<f64>,
}

fn emit(app: &AppHandle, step: &str, fraction: Option<f64>) {
    let _ = app.emit(
        "update-progress",
        Progress {
            step: step.into(),
            fraction,
        },
    );
}

fn exe_dir() -> Option<PathBuf> {
    std::env::current_exe().ok()?.parent().map(PathBuf::from)
}

/// How this copy of the app was installed.
pub fn kind() -> &'static str {
    if cfg!(debug_assertions) {
        return "dev";
    }
    let Some(dir) = exe_dir() else { return "other" };
    if cfg!(target_os = "windows") {
        // The NSIS installer puts its uninstaller next to the app.
        if dir.join("uninstall.exe").is_file() {
            "installer"
        } else {
            "portable"
        }
    } else if cfg!(target_os = "linux") {
        if std::env::var_os("APPIMAGE").is_some() {
            "appimage"
        } else if dir.starts_with("/usr") {
            "deb"
        } else {
            "portable"
        }
    } else {
        "other"
    }
}

fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let v = v.trim().trim_start_matches('v');
    let core = v.split(['-', '+']).next()?;
    let mut it = core.split('.').map(|p| p.parse::<u64>().ok());
    Some((
        it.next()??,
        it.next().flatten().unwrap_or(0),
        it.next().flatten().unwrap_or(0),
    ))
}

/// True when `latest` is a newer version than `current`.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(30)))
        .build()
        .into()
}

fn latest_release() -> Result<serde_json::Value, String> {
    // The override is for testing the update flow against a local copy of a
    // release; downloads still need the compiled-in signing key.
    let url = std::env::var("POE2BP_UPDATE_RELEASE_URL")
        .unwrap_or_else(|_| format!("https://api.github.com/repos/{REPO}/releases/latest"));
    let mut res = agent()
        .get(&url)
        .header("User-Agent", USER_AGENT)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Couldn't reach GitHub to check for updates: {e}"))?;
    let text = res
        .body_mut()
        .with_config()
        .limit(4 * 1024 * 1024)
        .read_to_string()
        .map_err(|e| format!("GitHub sent an unexpected answer: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("GitHub sent an unexpected answer: {e}"))
}

pub fn check(app: &AppHandle) -> Result<UpdateInfo, String> {
    let current = app.package_info().version.to_string();
    let kind = kind();
    let release = latest_release()?;
    let latest = release["tag_name"]
        .as_str()
        .map(|t| t.trim_start_matches('v').to_string());
    let build = own_build();
    let latest_build = release_build(&release);
    let available = latest
        .as_deref()
        .is_some_and(|l| is_update(l, latest_build, &current, build));
    let patch = available && latest.as_deref().is_some_and(|l| !is_newer(l, &current));
    let page = release["html_url"]
        .as_str()
        .map(String::from)
        .unwrap_or_else(|| format!("https://github.com/{REPO}/releases/latest"));
    let has_asset = |suffix: &str| {
        release["assets"].as_array().is_some_and(|a| {
            a.iter()
                .any(|x| x["name"].as_str().is_some_and(|n| n.ends_with(suffix)))
        })
    };
    let can_install = available
        && PUBKEY.is_some_and(|k| !k.is_empty())
        && match kind {
            "installer" | "appimage" => has_asset("latest.json"),
            "portable" => portable_suffix().is_some_and(|s| has_asset(&format!("{s}.sig"))),
            _ => false,
        };
    Ok(UpdateInfo {
        current,
        latest,
        available,
        kind,
        can_install,
        page,
        notes: release["body"].as_str().map(String::from),
        build,
        latest_build,
        patch,
    })
}

/// Downloads and installs the newest release, then restarts the app.
pub async fn install(app: AppHandle) -> Result<(), String> {
    let pubkey = PUBKEY
        .filter(|k| !k.is_empty())
        .ok_or("This build can't install updates by itself.")?;
    match kind() {
        "installer" | "appimage" => install_with_tauri(&app, pubkey).await,
        "portable" => {
            let app2 = app.clone();
            let launch =
                tauri::async_runtime::spawn_blocking(move || install_portable(&app2, pubkey))
                    .await
                    .map_err(|e| e.to_string())??;
            emit(&app, "Restarting…", Some(1.0));
            crate::stop_engine(&app);
            std::process::Command::new(&launch)
                .current_dir(launch.parent().unwrap_or(Path::new(".")))
                .spawn()
                .map_err(|e| format!("The update is installed, but the app couldn't restart: {e}. Start it again by hand."))?;
            app.exit(0);
            Ok(())
        }
        _ => Err("Download the new version from the release page.".into()),
    }
}

async fn install_with_tauri(app: &AppHandle, pubkey: &str) -> Result<(), String> {
    emit(app, "Checking…", None);
    let endpoint = format!("https://github.com/{REPO}/releases/latest/download/latest.json");
    // Same version with a later build (a republished patch) counts too.
    let latest_build = {
        let release = tauri::async_runtime::spawn_blocking(latest_release)
            .await
            .map_err(|e| e.to_string())??;
        tauri::async_runtime::spawn_blocking(move || release_build(&release))
            .await
            .map_err(|e| e.to_string())?
    };
    let build = own_build();
    let update = app
        .updater_builder()
        .pubkey(pubkey)
        .version_comparator(move |current, remote| {
            remote.version > current
                || (remote.version.major == current.major
                    && remote.version.minor == current.minor
                    && remote.version.patch == current.patch
                    && latest_build > build)
        })
        .endpoints(vec![endpoint.parse().map_err(|e| format!("{e}"))?])
        .map_err(|e| e.to_string())?
        .build()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| format!("Couldn't check for updates: {e}"))?
        .ok_or("You already have the newest version.")?;
    let mut done = 0usize;
    let app2 = app.clone();
    let bytes = update
        .download(
            move |chunk, total| {
                done += chunk;
                emit(&app2, "Downloading…", total.map(|t| done as f64 / t as f64));
            },
            || {},
        )
        .await
        .map_err(|e| format!("Couldn't download the update: {e}"))?;
    emit(app, "Installing…", Some(1.0));
    // On Windows the installer takes over from here (the app closes itself).
    crate::stop_engine(app);
    update
        .install(bytes)
        .map_err(|e| format!("Couldn't install the update: {e}"))?;
    app.restart();
}

fn portable_suffix() -> Option<&'static str> {
    if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        Some("_windows-x64-portable.zip")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("_linux-x64-portable.tar.gz")
    } else {
        None
    }
}

fn download(app: &AppHandle, url: &str, step: &str) -> Result<Vec<u8>, String> {
    let mut res = agent()
        .get(url)
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("Couldn't download the update: {e}"))?;
    let total = res.body().content_length();
    let mut reader = res
        .body_mut()
        .with_config()
        .limit(1024 * 1024 * 1024)
        .reader();
    let mut out = Vec::with_capacity(total.unwrap_or(0) as usize);
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("The download stopped: {e}"))?;
        if n == 0 {
            break;
        }
        out.extend_from_slice(&buf[..n]);
        emit(app, step, total.map(|t| out.len() as f64 / t as f64));
    }
    Ok(out)
}

/// Checks a Tauri / minisign signature (`.sig` file contents, base64) with
/// the release key (base64, as `tauri signer generate` prints it).
pub fn verify(data: &[u8], sig_b64: &str, pubkey_b64: &str) -> Result<(), String> {
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD;
    let decode = |s: &str| {
        b64.decode(s.trim())
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .ok_or_else(|| "The update's signature is damaged.".to_string())
    };
    let key = minisign_verify::PublicKey::decode(&decode(pubkey_b64)?)
        .map_err(|e| format!("Bad update key: {e}"))?;
    let sig = minisign_verify::Signature::decode(&decode(sig_b64)?)
        .map_err(|e| format!("Bad update signature: {e}"))?;
    key.verify(data, &sig, true)
        .map_err(|_| "The update's signature doesn't match, so it wasn't installed.".to_string())
}

/// Downloads, checks and unpacks the portable archive, then swaps it in.
/// Returns the new app executable to start.
fn install_portable(app: &AppHandle, pubkey: &str) -> Result<PathBuf, String> {
    let suffix = portable_suffix().ok_or("No portable version for this system.")?;
    emit(app, "Checking…", None);
    let release = latest_release()?;
    let asset = |name_suffix: &str| {
        release["assets"].as_array().and_then(|a| {
            a.iter()
                .find(|x| x["name"].as_str().is_some_and(|n| n.ends_with(name_suffix)))
                .and_then(|x| x["browser_download_url"].as_str().map(String::from))
        })
    };
    let url = asset(suffix).ok_or("The newest release has no portable download.")?;
    let sig_url = asset(&format!("{suffix}.sig")).ok_or("The newest release isn't signed.")?;
    let sig =
        String::from_utf8(download(app, &sig_url, "Downloading…")?).map_err(|e| e.to_string())?;
    let data = download(app, &url, "Downloading…")?;
    emit(app, "Checking the signature…", Some(1.0));
    verify(&data, &sig, pubkey)?;

    let dir = exe_dir().ok_or("Couldn't find the app's folder.")?;
    let new_root = dir.join(NEW_DIR);
    let _ = std::fs::remove_dir_all(&new_root);
    std::fs::create_dir_all(&new_root)
        .map_err(|e| format!("Can't write to {} ({e}). Move the app to a folder you can write to, or download the update by hand.", dir.display()))?;
    emit(app, "Unpacking…", None);
    if suffix.ends_with(".zip") {
        let mut zip =
            zip::ZipArchive::new(std::io::Cursor::new(data)).map_err(|e| e.to_string())?;
        zip.extract(&new_root)
            .map_err(|e| format!("Couldn't unpack the update: {e}"))?;
    } else {
        let gz = flate2::read::GzDecoder::new(std::io::Cursor::new(data));
        let mut tar = tar::Archive::new(gz);
        tar.set_preserve_permissions(true);
        tar.unpack(&new_root)
            .map_err(|e| format!("Couldn't unpack the update: {e}"))?;
    }
    // The archive holds one folder (Exile-Atlas_<v>_<os>-x64-portable; before
    // the rename, PoE2-Build-Planner_...).
    let top = std::fs::read_dir(&new_root)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| p.is_dir())
        .ok_or("The update archive is empty.")?;
    // The app's file, by its current name first, then its name before the
    // rename to Exile Atlas (older archives).
    let names: &[&str] = if cfg!(target_os = "windows") {
        &["Exile Atlas.exe", "PoE2 Build Planner.exe"]
    } else {
        &["exile-atlas", "poe2-build-planner"]
    };
    let app_name = names
        .iter()
        .copied()
        .find(|n| top.join(n).is_file())
        .ok_or("The update archive doesn't contain the app.")?;

    emit(app, "Installing…", Some(1.0));
    crate::stop_engine(app);
    swap_in(&top, &dir)?;
    let _ = std::fs::remove_dir_all(&new_root);
    Ok(dir.join(app_name))
}

/// Moves every entry of `from` into `to`; what it replaces goes to
/// `to/.update-old` first (a running exe can be renamed, not overwritten).
/// On failure, the old files are put back.
fn swap_in(from: &Path, to: &Path) -> Result<(), String> {
    let old = to.join(OLD_DIR);
    let _ = std::fs::remove_dir_all(&old);
    std::fs::create_dir_all(&old).map_err(|e| e.to_string())?;
    let mut done: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let entries: Vec<PathBuf> = std::fs::read_dir(from)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    let result = (|| {
        for src in &entries {
            let name = src.file_name().ok_or("bad file name")?;
            let dest = to.join(name);
            let backup = if dest.exists() {
                let b = old.join(name);
                std::fs::rename(&dest, &b)
                    .map_err(|e| format!("Couldn't replace {}: {e}", dest.display()))?;
                Some(b)
            } else {
                None
            };
            done.push((dest.clone(), backup));
            std::fs::rename(src, &dest)
                .map_err(|e| format!("Couldn't write {}: {e}", dest.display()))?;
        }
        Ok::<(), String>(())
    })();
    if let Err(e) = result {
        for (dest, backup) in done.into_iter().rev() {
            if let Some(b) = backup {
                let _ = if dest.is_dir() {
                    std::fs::remove_dir_all(&dest)
                } else {
                    std::fs::remove_file(&dest)
                };
                let _ = std::fs::rename(&b, &dest);
            }
        }
        return Err(e);
    }
    Ok(())
}

/// Removes what a previous portable update left behind.
pub fn cleanup() {
    if let Some(dir) = exe_dir() {
        let _ = std::fs::remove_dir_all(dir.join(OLD_DIR));
        let _ = std::fs::remove_dir_all(dir.join(NEW_DIR));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare() {
        assert!(is_newer("v0.1.3", "0.1.2"));
        assert!(is_newer("0.2.0", "0.1.9"));
        assert!(is_newer("1.0", "0.9.9"));
        assert!(!is_newer("v0.1.2", "0.1.2"));
        assert!(!is_newer("0.1.1", "0.1.2"));
        assert!(!is_newer("junk", "0.1.2"));
    }

    #[test]
    fn patches_of_the_same_version_count() {
        assert!(is_update("0.1.4", 12, "0.1.4", 11));
        assert!(!is_update("0.1.4", 11, "0.1.4", 11));
        assert!(!is_update("0.1.4", 0, "0.1.4", 11));
        assert!(is_update("0.1.5", 0, "0.1.4", 11));
        assert!(!is_update("0.1.3", 99, "0.1.4", 11));
    }

    #[test]
    fn checks_tauri_signatures() {
        // A throwaway key made with `tauri signer generate` for this test only.
        let key = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDg3M0Q0MkJCNTY3OUFCQzEKUldUQnEzbFd1MEk5aHlDa0s4SXFRSExhdGwvMjkyQkYrYk5LRVFJcXZDemQ1eEo1R2RmV3hKeWEK";
        let sig = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVUQnEzbFd1MEk5aDZJcUszOWkwS2llRGpkT3dpVUlPWU14QmVDQ01BZkdobklmS0ppeTRHZFZZSVZNdlFwY2U3ekdqdXY4Z2o0cVFvTzlsN085MVZ5VGU5eEJLdnVGdVFRPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDoxNzk3MTMxOTQ2CWZpbGU6Zi50eHQKMjI0MEtDYUtWWEVQVUZnOFRCTjN6VXVzenM2MkM5SFVlVGlILy92V3N2bmFjQWhEN3NFRG5IL3lxZ09QUkppam4wRjNKaE9FRlhLd1lyczFVM1BKQ1E9PQo=";
        assert!(verify(b"hello update\n", sig, key).is_ok());
        assert!(verify(b"hello updatE\n", sig, key).is_err());
    }

    #[test]
    fn swap_moves_files_and_keeps_old_ones() {
        let base = std::env::temp_dir().join(format!("poe2bp-swap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (from, to) = (base.join("new"), base.join("app"));
        std::fs::create_dir_all(from.join("engine")).unwrap();
        std::fs::create_dir_all(to.join("engine")).unwrap();
        std::fs::write(from.join("app"), "new").unwrap();
        std::fs::write(from.join("engine/a.lua"), "new").unwrap();
        std::fs::write(to.join("app"), "old").unwrap();
        std::fs::write(to.join("engine/b.lua"), "old").unwrap();
        std::fs::write(to.join("keep.txt"), "mine").unwrap();
        swap_in(&from, &to).unwrap();
        assert_eq!(std::fs::read_to_string(to.join("app")).unwrap(), "new");
        assert!(to.join("engine/a.lua").is_file() && !to.join("engine/b.lua").exists());
        assert_eq!(
            std::fs::read_to_string(to.join("keep.txt")).unwrap(),
            "mine"
        );
        assert_eq!(
            std::fs::read_to_string(to.join(OLD_DIR).join("app")).unwrap(),
            "old"
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
