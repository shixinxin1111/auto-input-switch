#![allow(unexpected_cfgs)]

mod accessibility;
mod app_monitor;
mod app_state;
mod commands;
mod config;
mod error;
mod input_source;
mod installed_apps;
mod main_thread;
mod monitor;
mod recovery;
mod rule_engine;
mod types;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WindowEvent,
};

use app_state::{AppState, SharedAppState};

fn show_settings_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

#[cfg(target_os = "macos")]
fn setup_menu_bar_mode(app: &tauri::AppHandle) -> tauri::Result<()> {
    app.set_activation_policy(tauri::ActivationPolicy::Accessory)?;
    app.set_dock_visibility(false)?;
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn setup_menu_bar_mode(_app: &tauri::AppHandle) -> tauri::Result<()> {
    Ok(())
}

fn toggle_enabled(app: &tauri::AppHandle) {
    let state = app.state::<SharedAppState>();
    let next_config = {
        let Ok(mut config) = state.config.lock() else {
            return;
        };
        config.enabled = !config.enabled;
        config.clone()
    };

    let _ = config::save_config(&state.config_path, &next_config);
}

fn setup_tray(app: &mut tauri::App) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "打开设置", true, None::<&str>)?;
    let toggle_item = MenuItem::with_id(app, "toggle", "启用/暂停自动切换", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &toggle_item, &quit_item])?;
    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| tauri::Error::AssetNotFound("default window icon".into()))?;

    TrayIconBuilder::new()
        .menu(&menu)
        .show_menu_on_left_click(false)
        .icon(icon)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_settings_window(app),
            "toggle" => toggle_enabled(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show_settings_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }

            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            setup_menu_bar_mode(app.handle())?;

            let config_dir = app
                .path()
                .app_config_dir()
                .map_err(|error| tauri::Error::Anyhow(error.into()))?;
            let state = AppState::load(config_dir.join("config.json"))
                .map_err(|error| tauri::Error::Anyhow(error.into()))?;

            app.manage(state.clone());
            setup_tray(app)?;
            monitor::start_monitor_loop(state, app.handle().clone());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::save_config,
            commands::list_input_sources,
            commands::list_running_apps,
            commands::list_installed_apps,
            commands::get_accessibility_status,
            commands::open_accessibility_settings,
            commands::reset_accessibility_permission,
            commands::set_enabled
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
