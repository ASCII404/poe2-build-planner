//! Item check: the player hovers an item in the game, presses Ctrl+C (the
//! game's own copy), then the app's hotkey. Only then does the app read the
//! clipboard, check the item against the build with the engine, and show the
//! result in a small always-on-top window. The app never sends keys to the
//! game, never reads its memory, and doesn't watch the clipboard.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

pub const WINDOW: &str = "check";
pub const DEFAULT_HOTKEY: &str = "Ctrl+Shift+D";
const WIDTH: f64 = 420.0;
const HEIGHT: f64 = 560.0;

/// What the item check window shows.
#[derive(Debug, Clone, Serialize, Default)]
pub struct CheckResult {
    /// The engine's answer (check_item), when the item could be read.
    pub result: Option<serde_json::Value>,
    pub error: Option<String>,
    /// Milliseconds since 1970, so the window knows it's a new check.
    pub at: u64,
}

#[derive(Default)]
pub struct CheckState {
    pub last: Mutex<CheckResult>,
    /// The clipboard text of the last check: pressing the hotkey again with
    /// the same item hides the window.
    pub last_text: Mutex<String>,
    pub hotkey: Mutex<Option<String>>,
}

/// The hotkey as settings.json keeps it: missing = default, "" = off.
pub fn hotkey_from_settings(settings: &serde_json::Value) -> Option<String> {
    match settings.get("item_check_hotkey") {
        None | Some(serde_json::Value::Null) => Some(DEFAULT_HOTKEY.to_string()),
        Some(v) => v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string),
    }
}

/// Checks a hotkey can be used ("Ctrl+Shift+D", "Alt+F2", ...).
pub fn parse_hotkey(text: &str) -> Result<Shortcut, String> {
    text.trim()
        .parse::<Shortcut>()
        .map_err(|e| format!("\"{text}\" isn't a hotkey the app can use ({e}). Try something like Ctrl+Shift+D."))
}

/// Swaps the registered hotkey (None turns it off).
pub fn register(app: &AppHandle, hotkey: Option<String>) -> Result<(), String> {
    let gs = app.global_shortcut();
    let state = app.state::<CheckState>();
    let mut current = state.hotkey.lock().unwrap();
    if let Some(old) = current.take() {
        if let Ok(s) = parse_hotkey(&old) {
            let _ = gs.unregister(s);
        }
    }
    if let Some(text) = hotkey {
        let shortcut = parse_hotkey(&text)?;
        gs.register(shortcut)
            .map_err(|e| format!("Couldn't use {text} as the hotkey ({e}). Another program may already use it."))?;
        *current = Some(text);
    }
    Ok(())
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The window, made the first time it's needed. It doesn't take focus, so
/// the game keeps the keyboard and mouse.
fn window(app: &AppHandle) -> Option<tauri::WebviewWindow> {
    if let Some(w) = app.get_webview_window(WINDOW) {
        return Some(w);
    }
    WebviewWindowBuilder::new(app, WINDOW, WebviewUrl::App("index.html?view=check".into()))
        .title("Item check")
        .inner_size(WIDTH, HEIGHT)
        .always_on_top(true)
        .decorations(false)
        .skip_taskbar(true)
        .resizable(true)
        .focused(false)
        .visible(false)
        .build()
        .ok()
}

/// Puts the window next to the mouse (where the item is), inside the screen.
fn place(app: &AppHandle, w: &tauri::WebviewWindow) {
    let Ok(cursor) = app.cursor_position() else { return };
    let monitor = w
        .available_monitors()
        .ok()
        .and_then(|ms| {
            ms.into_iter().find(|m| {
                let (p, s) = (m.position(), m.size());
                cursor.x >= p.x as f64
                    && cursor.y >= p.y as f64
                    && cursor.x < (p.x + s.width as i32) as f64
                    && cursor.y < (p.y + s.height as i32) as f64
            })
        });
    let scale = monitor.as_ref().map(|m| m.scale_factor()).unwrap_or(1.0);
    let (w_px, h_px) = (WIDTH * scale, HEIGHT * scale);
    let mut x = cursor.x + 24.0 * scale;
    let mut y = cursor.y - h_px / 2.0;
    if let Some(m) = monitor {
        let (p, s) = (m.position(), m.size());
        let (left, top) = (p.x as f64, p.y as f64);
        let (right, bottom) = (left + s.width as f64, top + s.height as f64);
        if x + w_px > right {
            x = cursor.x - w_px - 24.0 * scale;
        }
        x = x.clamp(left, (right - w_px).max(left));
        y = y.clamp(top, (bottom - h_px).max(top));
    }
    let _ = w.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
}

/// The hotkey was pressed: read the clipboard once and check the item.
pub fn on_hotkey(app: &AppHandle) {
    let text = app.clipboard().read_text().unwrap_or_default();
    let Some(w) = window(app) else { return };
    let state = app.state::<CheckState>();
    {
        let mut last_text = state.last_text.lock().unwrap();
        if w.is_visible().unwrap_or(false) && !text.is_empty() && *last_text == text {
            let _ = w.hide();
            last_text.clear();
            return;
        }
        *last_text = text.clone();
    }
    let app2 = app.clone();
    tauri::async_runtime::spawn(async move {
        let engine = app2.state::<crate::AppState>().engine.clone();
        let answer = tauri::async_runtime::spawn_blocking(move || {
            let mut guard = engine.lock().unwrap();
            let svc = guard
                .as_mut()
                .ok_or_else(|| "The engine is still starting. Try again in a moment.".to_string())?;
            svc.call("check_item", serde_json::json!({ "text": text })).map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())
        .and_then(|r| r);
        let check = match answer {
            Ok(v) => CheckResult { result: Some(v), error: None, at: now_ms() },
            Err(e) => CheckResult { result: None, error: Some(e), at: now_ms() },
        };
        *app2.state::<CheckState>().last.lock().unwrap() = check.clone();
        if let Some(w) = window(&app2) {
            place(&app2, &w);
            let _ = w.show();
            let _ = app2.emit_to(WINDOW, "item-check", check);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_setting() {
        assert_eq!(hotkey_from_settings(&serde_json::json!({})).as_deref(), Some(DEFAULT_HOTKEY));
        assert_eq!(hotkey_from_settings(&serde_json::json!({ "item_check_hotkey": "" })), None);
        assert_eq!(hotkey_from_settings(&serde_json::json!({ "item_check_hotkey": " Alt+F2 " })).as_deref(), Some("Alt+F2"));
        assert!(parse_hotkey("Ctrl+Shift+D").is_ok());
        assert!(parse_hotkey("Alt+F2").is_ok());
        assert!(parse_hotkey("not a key").is_err());
    }
}
