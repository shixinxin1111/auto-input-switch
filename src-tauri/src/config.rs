use std::{fs, path::Path};

use crate::{
    error::AppResult,
    types::{AppConfig, RecoveryConfig},
};

pub fn load_config(path: &Path) -> AppResult<AppConfig> {
    if !path.exists() {
        return Ok(AppConfig::default());
    }

    let text = fs::read_to_string(path)?;
    let mut config: AppConfig = serde_json::from_str(&text)?;

    // 旧配置或手写配置可能缺失恢复参数，这里统一补齐最小可用默认值。
    if config.recovery.retry_interval_ms == 0 || config.recovery.retry_duration_ms == 0 {
        config.recovery = RecoveryConfig::default();
    }

    Ok(config)
}

pub fn save_config(path: &Path, config: &AppConfig) -> AppResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let text = serde_json::to_string_pretty(config)?;
    fs::write(path, text)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::AppRule;

    #[test]
    fn default_config_is_enabled_and_empty() {
        let config = AppConfig::default();

        assert!(config.enabled);
        assert_eq!(config.default_input_source_id, None);
        assert!(config.app_rules.is_empty());
        assert_eq!(config.recovery.retry_interval_ms, 150);
        assert_eq!(config.recovery.retry_duration_ms, 2_000);
    }

    #[test]
    fn config_json_round_trip_is_stable() {
        let config = AppConfig {
            enabled: true,
            default_input_source_id: Some("com.apple.keylayout.ABC".to_string()),
            app_rules: vec![AppRule {
                bundle_id: "com.apple.Safari".to_string(),
                app_name: "Safari".to_string(),
                input_source_id: "com.apple.keylayout.ABC".to_string(),
                enabled: true,
            }],
            recovery: RecoveryConfig::default(),
        };

        let text = serde_json::to_string(&config).expect("config should serialize");
        let parsed: AppConfig = serde_json::from_str(&text).expect("config should deserialize");

        assert_eq!(parsed, config);
    }
}
