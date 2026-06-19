use std::process::Command;

use tauri::{AppHandle, State};

use crate::{
    accessibility,
    app_monitor,
    app_state::SharedAppState,
    config,
    error::{AppError, AppResult},
    input_source,
    installed_apps,
    main_thread,
    types::{AccessibilityStatus, AppConfig, InputSource, InstalledApp, RunningApp},
};

#[tauri::command]
pub fn get_config(state: State<'_, SharedAppState>) -> AppResult<AppConfig> {
    let config = state
        .config
        .lock()
        .map_err(|_| AppError::Message("配置状态锁已损坏".to_string()))?;
    Ok(config.clone())
}

#[tauri::command]
pub fn save_config(state: State<'_, SharedAppState>, next_config: AppConfig) -> AppResult<()> {
    config::save_config(&state.config_path, &next_config)?;

    {
        let mut config = state
            .config
            .lock()
            .map_err(|_| AppError::Message("配置状态锁已损坏".to_string()))?;
        *config = next_config.clone();
    }

    let mut recovery = state
        .recovery
        .lock()
        .map_err(|_| AppError::Message("恢复状态锁已损坏".to_string()))?;
    recovery.update_config(&next_config.recovery);

    Ok(())
}

#[tauri::command]
pub fn list_input_sources(app_handle: AppHandle) -> AppResult<Vec<InputSource>> {
    main_thread::run_sync(&app_handle, input_source::list_input_sources)
}

#[tauri::command]
pub fn list_running_apps() -> AppResult<Vec<RunningApp>> {
    app_monitor::list_running_apps()
}

#[tauri::command]
pub fn list_installed_apps() -> AppResult<Vec<InstalledApp>> {
    installed_apps::list_installed_apps()
}

#[tauri::command]
pub fn get_accessibility_status() -> AppResult<AccessibilityStatus> {
    Ok(accessibility::accessibility_status())
}

#[tauri::command]
pub fn open_accessibility_settings() -> AppResult<()> {
    let status = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .status()?;

    if status.success() {
        Ok(())
    } else {
        Err(AppError::MacOs("无法打开辅助功能设置，请手动进入系统设置。".to_string()))
    }
}

#[tauri::command]
pub fn set_enabled(state: State<'_, SharedAppState>, enabled: bool) -> AppResult<()> {
    let next_config = {
        let mut config = state
            .config
            .lock()
            .map_err(|_| AppError::Message("配置状态锁已损坏".to_string()))?;
        config.enabled = enabled;
        config.clone()
    };

    config::save_config(&state.config_path, &next_config)?;
    Ok(())
}
