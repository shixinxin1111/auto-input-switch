export interface InputSource {
  id: string;
  name: string;
  enabled: boolean;
}

export interface RunningApp {
  bundleId: string;
  appName: string;
  pid: number;
}

export interface InstalledApp {
  bundleId: string;
  appName: string;
  path: string;
}

export interface AppRule {
  bundleId: string;
  appName: string;
  inputSourceId: string;
  enabled: boolean;
}

export interface RecoveryConfig {
  retryIntervalMs: number;
  retryDurationMs: number;
}

export interface AppConfig {
  enabled: boolean;
  defaultInputSourceId?: string | null;
  appRules: AppRule[];
  recovery: RecoveryConfig;
}

export interface AccessibilityStatus {
  trusted: boolean;
  message: string;
  executablePath: string;
  appBundlePath?: string | null;
}
