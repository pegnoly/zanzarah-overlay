use overlay_shared::OverlayConfig;
use tauri::{
    AppHandle, Manager, WindowEvent,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
};

mod commands;
mod db;
mod error;
mod runtime;
mod utils;

use crate::commands::{
    get_wizform_icons_dir, load_location_wizforms, load_section_locations, load_wizform,
    load_wizform_locations, load_wizforms,
};
use crate::db::DbConnector;
use crate::error::DesktopError;
use runtime::{AppState, OverlayStatus};

const TRAY_ID: &str = "main-tray";
const OPEN_SETTINGS_MENU_ID: &str = "open-settings";
const QUIT_MENU_ID: &str = "quit";

#[tauri::command]
fn get_overlay_config(state: tauri::State<'_, AppState>) -> OverlayConfig {
    runtime::current_config(state.inner())
}

#[tauri::command]
fn get_overlay_status(state: tauri::State<'_, AppState>) -> OverlayStatus {
    runtime::status(state.inner())
}

/// Async so the blocking hotkey-manager round trip runs off Tauri's main thread.
#[tauri::command]
async fn set_hotkey(app: AppHandle, hotkey: String) -> Result<OverlayConfig, String> {
    runtime::update_hotkey(&app, &hotkey)
}

/// Async so window/monitor round trips run off Tauri's main thread.
#[tauri::command]
async fn close_settings(app: AppHandle) -> Result<(), String> {
    runtime::close_settings(&app)
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub async fn run() -> Result<(), DesktopError> {
    let exe_path = std::env::current_exe()?;
    let exe_dir = exe_path
        .parent()
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "executable directory not found",
            )
        })?
        .to_path_buf();
    let db_path = exe_dir.join("overlay-data\\db.db");
    let connection = sea_orm::Database::connect(format!(
        "sqlite://{}?mode=ro",
        db_path.to_str().unwrap().replace("\\", "/")
    ))
    .await?;
    let db_connector = DbConnector::new(connection);

    tauri::Builder::default()
        // Single-instance must be registered first so a second launch does not start a second overlay.
        .manage(db_connector)
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {}))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_overlay_config,
            get_overlay_status,
            set_hotkey,
            close_settings,
            load_wizforms,
            load_wizform,
            load_wizform_locations,
            load_section_locations,
            load_location_wizforms,
            get_wizform_icons_dir
        ])
        .setup(move |app| {
            let (config, initial_message) = runtime::load_config(app.handle());

            app.get_webview_window("overlay").ok_or_else(|| {
                std::io::Error::other("the overlay window is missing from tauri.conf.json")
            })?;

            // `$EXE` is not resolved on Windows, so allow the icons directory
            // dynamically for the asset protocol.
            let icons_dir = exe_dir.join("icons");
            app.asset_protocol_scope()
                .allow_directory(&icons_dir, false)?;

            // The overlay starts hidden; its interactive window flags are applied when shown.
            app.manage(AppState::new(config, initial_message));

            setup_tray(app)?;
            setup_overlay_window(app)?;
            runtime::register_initial_hotkey(app.handle().clone())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
    Ok(())
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let settings_item = MenuItem::with_id(
        app,
        OPEN_SETTINGS_MENU_ID,
        "Settings...",
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, QUIT_MENU_ID, "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&settings_item, &separator, &quit_item])?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Zanzarah Overlay - right-click for settings")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            OPEN_SETTINGS_MENU_ID => {
                if let Err(error) = runtime::request_open_settings(app.clone()) {
                    eprintln!("Could not open settings: {error}");
                }
            }
            QUIT_MENU_ID => quit_app(app),
            _ => {}
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

fn setup_overlay_window(app: &tauri::App) -> tauri::Result<()> {
    let Some(overlay) = app.get_webview_window("overlay") else {
        return Ok(());
    };
    let app_handle = app.handle().clone();
    overlay.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            let exiting = app_handle
                .try_state::<AppState>()
                .is_some_and(|state| state.is_exiting());
            if !exiting {
                api.prevent_close();
                let _ = runtime::request_close_settings(app_handle.clone());
            }
        }
        WindowEvent::ScaleFactorChanged { .. } => {
            let _ = runtime::request_refit_overlay(app_handle.clone());
        }
        _ => {}
    });
    Ok(())
}

fn quit_app(app: &AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        state.begin_exit();
    }
    app.exit(0);
}
