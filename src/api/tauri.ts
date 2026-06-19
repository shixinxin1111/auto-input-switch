import { invoke } from "@tauri-apps/api/core";
import type {
  AccessibilityStatus,
  AppConfig,
  InputSource,
  InstalledApp,
  RunningApp,
} from "../types";

export const getConfig = () => invoke<AppConfig>("get_config");

export const saveConfig = (nextConfig: AppConfig) =>
  invoke<void>("save_config", { nextConfig });

export const setEnabled = (enabled: boolean) =>
  invoke<void>("set_enabled", { enabled });

export const listInputSources = () =>
  invoke<InputSource[]>("list_input_sources");

export const listRunningApps = () => invoke<RunningApp[]>("list_running_apps");

export const listInstalledApps = () =>
  invoke<InstalledApp[]>("list_installed_apps");

export const getAccessibilityStatus = () =>
  invoke<AccessibilityStatus>("get_accessibility_status");

export const openAccessibilitySettings = () =>
  invoke<void>("open_accessibility_settings");

export const resetAccessibilityPermission = () =>
  invoke<void>("reset_accessibility_permission");
