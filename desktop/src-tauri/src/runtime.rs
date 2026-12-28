//! Overlay runtime: persisted configuration, global-hotkey lifecycle and single-window modes.

use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread;

use overlay_shared::OverlayConfig;
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, Runtime, WebviewWindow,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

const CONFIG_FILE_NAME: &str = "overlay-config.json";
const MAX_HOTKEY_LENGTH: usize = 64;
const OVERLAY_WINDOW_LABEL: &str = "overlay";
const MODE_EVENT: &str = "overlay-mode";
const SETTINGS_WIDTH: f64 = 560.0;
const SETTINGS_HEIGHT: f64 = 520.0;

/// Which view the single overlay window is currently presenting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OverlayMode {
    Hud,
    Settings,
}

/// Tauri-managed state shared by commands, the tray and the hotkey callback.
pub struct AppState {
    runtime: Mutex<RuntimeState>,
    hotkey_gate: Mutex<()>,
    window_gate: Mutex<()>,
    exiting: AtomicBool,
}

struct RuntimeState {
    config: OverlayConfig,
    registered: Option<Shortcut>,
    overlay_visible: bool,
    settings_open: bool,
    message: Option<String>,
}

/// Status snapshot rendered by the settings view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayStatus {
    pub overlay_visible: bool,
    pub settings_open: bool,
    pub hotkey_registered: bool,
    pub message: Option<String>,
}

impl AppState {
    pub fn new(config: OverlayConfig, initial_message: Option<String>) -> Self {
        Self {
            runtime: Mutex::new(RuntimeState {
                config,
                registered: None,
                overlay_visible: false,
                settings_open: false,
                message: initial_message,
            }),
            hotkey_gate: Mutex::new(()),
            window_gate: Mutex::new(()),
            exiting: AtomicBool::new(false),
        }
    }

    pub fn is_exiting(&self) -> bool {
        self.exiting.load(Ordering::SeqCst)
    }

    pub fn begin_exit(&self) {
        self.exiting.store(true, Ordering::SeqCst);
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn spawn_worker<F>(name: &'static str, job: F) -> std::io::Result<()>
where
    F: FnOnce() + Send + 'static,
{
    thread::Builder::new()
        .name(name.to_owned())
        .spawn(job)
        .map(|_| ())
}

/// Returns the current overlay configuration.
pub fn current_config(state: &AppState) -> OverlayConfig {
    lock(&state.runtime).config.clone()
}

/// Returns a snapshot of the current overlay state.
pub fn status(state: &AppState) -> OverlayStatus {
    let runtime = lock(&state.runtime);
    OverlayStatus {
        overlay_visible: runtime.overlay_visible,
        settings_open: runtime.settings_open,
        hotkey_registered: runtime.registered.is_some(),
        message: runtime.message.clone(),
    }
}

/// Loads the persisted configuration, falling back to defaults and reporting recoverable
/// problems as a user-facing message.
pub fn load_config<R: Runtime>(app: &AppHandle<R>) -> (OverlayConfig, Option<String>) {
    let path = match config_path(app) {
        Ok(path) => path,
        Err(error) => {
            return (
                OverlayConfig::default(),
                Some(format!("{error}. Using default settings.")),
            );
        }
    };

    let contents = match fs::read_to_string(&path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (OverlayConfig::default(), None);
        }
        Err(error) => {
            return (
                OverlayConfig::default(),
                Some(format!(
                    "Could not read saved settings ({error}). Using defaults."
                )),
            );
        }
    };

    let mut config: OverlayConfig = match serde_json::from_str(&contents) {
        Ok(config) => config,
        Err(error) => {
            return (
                OverlayConfig::default(),
                Some(format!(
                    "Could not parse saved settings ({error}). Using defaults."
                )),
            );
        }
    };

    if let Err(error) = parse_hotkey(&config.hotkey) {
        let fallback = OverlayConfig::default();
        config.hotkey = fallback.hotkey.clone();
        return (
            config,
            Some(format!(
                "Saved hotkey is invalid ({error}). Using {} instead.",
                fallback.hotkey
            )),
        );
    }

    (config, None)
}

/// Registers the persisted hotkey on a background thread so the shortcut-manager round trip
/// does not run on Tauri's main thread.
pub fn register_initial_hotkey<R: Runtime>(app: AppHandle<R>) -> std::io::Result<()> {
    spawn_worker("hotkey-init", move || initialize_hotkey(&app))
}

fn initialize_hotkey<R: Runtime>(app: &AppHandle<R>) {
    let state = app.state::<AppState>();
    let _gate = lock(&state.hotkey_gate);
    let raw_hotkey = lock(&state.runtime).config.hotkey.clone();
    let result = parse_hotkey(&raw_hotkey)
        .and_then(|shortcut| register_hotkey(app, shortcut).map(|()| shortcut));
    let mut runtime = lock(&state.runtime);
    match result {
        Ok(shortcut) => runtime.registered = Some(shortcut),
        Err(error) => {
            runtime.message = Some(registration_error_message(&raw_hotkey, &error, None));
        }
    }
}

/// Validates and applies a new hotkey, updating the persisted configuration.
///
/// The previous hotkey is unregistered and the new one registered immediately; if the new
/// hotkey cannot be registered or saved, the previous one is restored and the configuration
/// is left unchanged.
pub fn update_hotkey<R: Runtime>(
    app: &AppHandle<R>,
    raw_hotkey: &str,
) -> Result<OverlayConfig, String> {
    let trimmed = raw_hotkey.trim();
    let new_shortcut = parse_hotkey(trimmed)?;

    let state = app.state::<AppState>();
    let _gate = lock(&state.hotkey_gate);
    let (previous_registered, new_config) = {
        let runtime = lock(&state.runtime);
        (
            runtime.registered,
            OverlayConfig {
                hotkey: trimmed.to_owned(),
                ..runtime.config.clone()
            },
        )
    };

    if let Some(previous) = previous_registered {
        unregister_hotkey(app, previous)
            .map_err(|error| format!("Could not release the current hotkey: {error}"))?;
        lock(&state.runtime).registered = None;
    }

    if let Err(register_error) = register_hotkey(app, new_shortcut) {
        let rollback_error = restore_previous_hotkey(app, &state, previous_registered).err();
        let message =
            registration_error_message(trimmed, &register_error, rollback_error.as_deref());
        lock(&state.runtime).message = Some(message.clone());
        return Err(message);
    }
    lock(&state.runtime).registered = Some(new_shortcut);

    if let Err(save_error) = save_config(app, &new_config) {
        let _ = unregister_hotkey(app, new_shortcut);
        let rollback_error = restore_previous_hotkey(app, &state, previous_registered).err();
        let message = match rollback_error {
            Some(error) => format!(
                "Could not save the new hotkey ({save_error}). The previous hotkey could not be restored either: {error}"
            ),
            None => format!(
                "Could not save the new hotkey ({save_error}). The previous hotkey was restored."
            ),
        };
        lock(&state.runtime).message = Some(message.clone());
        return Err(message);
    }

    {
        let mut runtime = lock(&state.runtime);
        runtime.config = new_config.clone();
        runtime.message = None;
    }

    Ok(new_config)
}

/// Opens the settings view in the overlay window from a background thread so monitor queries do
/// not wait on Tauri's main thread.
pub fn request_open_settings<R: Runtime>(app: AppHandle<R>) -> std::io::Result<()> {
    spawn_worker("open-settings", move || {
        if let Err(error) = open_settings(&app) {
            store_worker_error(&app, error);
        }
    })
}

fn open_settings<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let state = app.state::<AppState>();
    let _gate = lock(&state.window_gate);
    if state.is_exiting() {
        return Ok(());
    }

    let window = overlay_window(app)?;
    fit_settings_window(&window)?;

    let (previous_visible, previous_settings_open) = {
        let mut runtime = lock(&state.runtime);
        let previous = (runtime.overlay_visible, runtime.settings_open);
        runtime.overlay_visible = false;
        runtime.settings_open = true;
        previous
    };

    if let Err(error) = emit_mode(app, OverlayMode::Settings) {
        rollback_settings_state(&state, previous_visible, previous_settings_open, &error);
        return Err(error);
    }

    let show_result = window
        .show()
        .and_then(|()| window.set_focus())
        .map_err(|error| format!("Could not show the settings view: {error}"));
    if let Err(error) = show_result {
        rollback_settings_state(&state, previous_visible, previous_settings_open, &error);
        return Err(error);
    }

    Ok(())
}

fn rollback_settings_state(
    state: &AppState,
    previous_visible: bool,
    previous_settings_open: bool,
    error: &str,
) {
    let mut runtime = lock(&state.runtime);
    runtime.overlay_visible = previous_visible;
    runtime.settings_open = previous_settings_open;
    runtime.message = Some(error.to_owned());
}

/// Closes the settings view and returns the window to hidden overlay mode.
pub fn close_settings<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let state = app.state::<AppState>();
    let _gate = lock(&state.window_gate);
    if state.is_exiting() {
        return Ok(());
    }

    let window = overlay_window(app)?;
    fit_overlay_window(&window)?;
    window
        .hide()
        .map_err(|error| format!("Could not hide the settings view: {error}"))?;

    {
        let mut runtime = lock(&state.runtime);
        runtime.settings_open = false;
        runtime.overlay_visible = false;
    }

    emit_mode(app, OverlayMode::Hud)
}

/// Closes the settings view from a background thread (used for close requests from the OS).
pub fn request_close_settings<R: Runtime>(app: AppHandle<R>) -> std::io::Result<()> {
    spawn_worker("close-settings", move || {
        if let Err(error) = close_settings(&app) {
            store_worker_error(&app, error);
        }
    })
}

/// Toggles the overlay from a background thread when the global hotkey is pressed.
pub fn request_toggle_overlay<R: Runtime>(app: AppHandle<R>) -> std::io::Result<()> {
    spawn_worker("toggle-overlay", move || {
        if let Err(error) = toggle_overlay(&app) {
            store_worker_error(&app, error);
        }
    })
}

fn toggle_overlay<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let state = app.state::<AppState>();
    let _gate = lock(&state.window_gate);
    if state.is_exiting() {
        return Ok(());
    }

    let (settings_open, overlay_visible) = {
        let runtime = lock(&state.runtime);
        (runtime.settings_open, runtime.overlay_visible)
    };
    // The single window is currently presenting settings; do not overwrite the form.
    if settings_open {
        return Ok(());
    }

    let window = overlay_window(app)?;
    if overlay_visible {
        window
            .hide()
            .map_err(|error| format!("Could not hide the overlay: {error}"))?;
        let mut runtime = lock(&state.runtime);
        runtime.overlay_visible = false;
        runtime.message = None;
    } else {
        fit_overlay_window(&window)?;
        window
            .show()
            .and_then(|()| window.set_focus())
            .map_err(|error| format!("Could not show the overlay: {error}"))?;
        let mut runtime = lock(&state.runtime);
        runtime.overlay_visible = true;
        runtime.message = None;
    }
    Ok(())
}

/// Re-fits the visible overlay after a display scale change (from a background thread).
pub fn request_refit_overlay<R: Runtime>(app: AppHandle<R>) -> std::io::Result<()> {
    spawn_worker("refit-overlay", move || {
        if let Err(error) = refit_overlay(&app) {
            store_worker_error(&app, error);
        }
    })
}

fn refit_overlay<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let state = app.state::<AppState>();
    let _gate = lock(&state.window_gate);
    if state.is_exiting() {
        return Ok(());
    }

    let (overlay_visible, settings_open) = {
        let runtime = lock(&state.runtime);
        (runtime.overlay_visible, runtime.settings_open)
    };
    if !overlay_visible || settings_open {
        return Ok(());
    }

    let window = overlay_window(app)?;
    fit_overlay_window(&window)
}

fn store_worker_error<R: Runtime>(app: &AppHandle<R>, error: String) {
    if let Some(state) = app.try_state::<AppState>() {
        lock(&state.runtime).message = Some(error);
    }
}

fn overlay_window<R: Runtime>(app: &AppHandle<R>) -> Result<WebviewWindow<R>, String> {
    app.get_webview_window(OVERLAY_WINDOW_LABEL)
        .ok_or_else(|| format!("The overlay window \"{OVERLAY_WINDOW_LABEL}\" is not available."))
}

fn target_monitor<R: Runtime>(window: &WebviewWindow<R>) -> Result<Monitor, String> {
    if let Ok(Some(monitor)) = window.primary_monitor() {
        return Ok(monitor);
    }
    if let Ok(Some(monitor)) = window.current_monitor() {
        return Ok(monitor);
    }
    if let Ok(mut monitors) = window.available_monitors()
        && !monitors.is_empty()
    {
        return Ok(monitors.swap_remove(0));
    }
    Err("No monitor is available for the overlay window.".to_owned())
}

/// Makes the window a full-monitor, interactive, focusable topmost overlay that captures
/// mouse input instead of letting clicks reach the application underneath.
fn fit_overlay_window<R: Runtime>(window: &WebviewWindow<R>) -> Result<(), String> {
    let monitor = target_monitor(window)?;
    let position = monitor.position();
    let size = monitor.size();

    window
        .set_ignore_cursor_events(false)
        .map_err(|error| format!("Could not enable mouse input for the overlay: {error}"))?;
    window
        .set_focusable(true)
        .map_err(|error| format!("Could not enable focus for the overlay: {error}"))?;
    window
        .set_always_on_top(true)
        .map_err(|error| format!("Could not keep the overlay on top: {error}"))?;
    window
        .set_size(PhysicalSize::new(size.width, size.height))
        .map_err(|error| format!("Could not resize the overlay to the screen: {error}"))?;
    window
        .set_position(PhysicalPosition::new(position.x, position.y))
        .map_err(|error| format!("Could not position the overlay: {error}"))?;
    Ok(())
}

/// Makes the same window an interactive, centered settings panel on the primary monitor.
fn fit_settings_window<R: Runtime>(window: &WebviewWindow<R>) -> Result<(), String> {
    let monitor = target_monitor(window)?;
    let scale = monitor.scale_factor();
    let monitor_size = monitor.size();
    let monitor_position = monitor.position();
    let width = (SETTINGS_WIDTH * scale).round().max(1.0) as u32;
    let height = (SETTINGS_HEIGHT * scale).round().max(1.0) as u32;
    let x = monitor_position.x + (monitor_size.width.saturating_sub(width) / 2) as i32;
    let y = monitor_position.y + (monitor_size.height.saturating_sub(height) / 2) as i32;

    window
        .set_always_on_top(true)
        .map_err(|error| format!("Could not keep the settings view on top: {error}"))?;
    window
        .set_ignore_cursor_events(false)
        .map_err(|error| format!("Could not enable mouse input for settings: {error}"))?;
    window
        .set_focusable(true)
        .map_err(|error| format!("Could not enable focus for settings: {error}"))?;
    window
        .set_size(PhysicalSize::new(width, height))
        .map_err(|error| format!("Could not size the settings view: {error}"))?;
    window
        .set_position(PhysicalPosition::new(x, y))
        .map_err(|error| format!("Could not position the settings view: {error}"))?;
    Ok(())
}

fn emit_mode<R: Runtime>(app: &AppHandle<R>, mode: OverlayMode) -> Result<(), String> {
    app.emit(MODE_EVENT, mode)
        .map_err(|error| format!("Could not switch the overlay view: {error}"))
}

fn parse_hotkey(raw: &str) -> Result<Shortcut, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Hotkey cannot be empty.".to_owned());
    }
    if trimmed.len() > MAX_HOTKEY_LENGTH {
        return Err(format!(
            "Hotkey is too long (maximum {MAX_HOTKEY_LENGTH} characters)."
        ));
    }
    Shortcut::from_str(trimmed).map_err(|error| format!("Invalid hotkey \"{trimmed}\": {error}"))
}

fn registration_error_message(hotkey: &str, error: &str, rollback_error: Option<&str>) -> String {
    let mut message = format!(
        "Could not register hotkey \"{hotkey}\": {error}. It may already be used by another application."
    );
    if let Some(rollback_error) = rollback_error {
        message.push_str(&format!(
            " The previous hotkey could not be restored either: {rollback_error}"
        ));
    }
    message
}

fn register_hotkey<R: Runtime>(app: &AppHandle<R>, shortcut: Shortcut) -> Result<(), String> {
    app.global_shortcut()
        .on_shortcut(shortcut, |app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let _ = request_toggle_overlay(app.clone());
            }
        })
        .map_err(|error| error.to_string())
}

fn unregister_hotkey<R: Runtime>(app: &AppHandle<R>, shortcut: Shortcut) -> Result<(), String> {
    app.global_shortcut()
        .unregister(shortcut)
        .map_err(|error| error.to_string())
}

fn restore_previous_hotkey<R: Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
    previous: Option<Shortcut>,
) -> Result<(), String> {
    let Some(previous) = previous else {
        lock(&state.runtime).registered = None;
        return Ok(());
    };

    match register_hotkey(app, previous) {
        Ok(()) => {
            lock(&state.runtime).registered = Some(previous);
            Ok(())
        }
        Err(error) => {
            lock(&state.runtime).registered = None;
            Err(error)
        }
    }
}

fn config_path<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|directory| directory.join(CONFIG_FILE_NAME))
        .map_err(|error| format!("Could not resolve the config directory: {error}"))
}

fn save_config<R: Runtime>(app: &AppHandle<R>, config: &OverlayConfig) -> Result<(), String> {
    let path = config_path(app)?;
    let json = serde_json::to_string_pretty(config)
        .map_err(|error| format!("Could not serialize settings: {error}"))?;
    let parent = path
        .parent()
        .ok_or_else(|| "The settings path has no parent directory.".to_owned())?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("Could not create {}: {error}", parent.display()))?;

    let temporary = path.with_extension("json.tmp");
    fs::write(&temporary, json)
        .map_err(|error| format!("Could not write {}: {error}", temporary.display()))?;
    fs::rename(&temporary, &path).map_err(|error| {
        let _ = fs::remove_file(&temporary);
        format!("Could not replace {}: {error}", path.display())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_hotkey_parses() {
        let shortcut = parse_hotkey(&OverlayConfig::default().hotkey);
        assert!(
            shortcut.is_ok(),
            "default hotkey should parse: {shortcut:?}"
        );
    }

    #[test]
    fn surrounding_whitespace_is_ignored() {
        assert!(parse_hotkey("  Ctrl+Shift+O  ").is_ok());
    }

    #[test]
    fn empty_and_malformed_hotkeys_are_rejected() {
        assert!(parse_hotkey("").is_err());
        assert!(parse_hotkey("   ").is_err());
        assert!(parse_hotkey("Ctrl+Shift+DefinitelyNotAKey").is_err());
        assert!(parse_hotkey(&"A".repeat(MAX_HOTKEY_LENGTH + 1)).is_err());
    }

    #[test]
    fn status_serializes_with_camel_case_fields() {
        let status = OverlayStatus {
            overlay_visible: true,
            settings_open: false,
            hotkey_registered: true,
            message: Some("example".to_owned()),
        };
        let value = serde_json::to_value(&status).expect("serialize status");
        assert_eq!(value["overlayVisible"], true);
        assert_eq!(value["settingsOpen"], false);
        assert_eq!(value["hotkeyRegistered"], true);
        assert_eq!(value["message"], "example");
        assert!(value.get("overlay_visible").is_none());
        assert!(value.get("settings_open").is_none());
    }

    #[test]
    fn modes_serialize_lowercase() {
        assert_eq!(
            serde_json::to_string(&OverlayMode::Hud).expect("serialize hud mode"),
            "\"hud\""
        );
        assert_eq!(
            serde_json::to_string(&OverlayMode::Settings).expect("serialize settings mode"),
            "\"settings\""
        );
    }
}
