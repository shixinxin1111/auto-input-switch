use crate::types::{AppConfig, RunningApp};

pub fn resolve_target_input_source(config: &AppConfig, app: &RunningApp) -> Option<String> {
    if !config.enabled {
        return None;
    }

    config
        .app_rules
        .iter()
        .find(|rule| rule.enabled && rule.bundle_id == app.bundle_id)
        .map(|rule| rule.input_source_id.clone())
        .or_else(|| config.default_input_source_id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{AppRule, RecoveryConfig};

    fn safari() -> RunningApp {
        RunningApp {
            bundle_id: "com.apple.Safari".to_string(),
            app_name: "Safari".to_string(),
            pid: 100,
        }
    }

    #[test]
    fn app_rule_wins_over_default() {
        let config = AppConfig {
            enabled: true,
            default_input_source_id: Some("default".to_string()),
            app_rules: vec![AppRule {
                bundle_id: "com.apple.Safari".to_string(),
                app_name: "Safari".to_string(),
                input_source_id: "safari".to_string(),
                enabled: true,
            }],
            recovery: RecoveryConfig::default(),
        };

        assert_eq!(
            resolve_target_input_source(&config, &safari()),
            Some("safari".to_string())
        );
    }

    #[test]
    fn disabled_rule_falls_back_to_default() {
        let config = AppConfig {
            enabled: true,
            default_input_source_id: Some("default".to_string()),
            app_rules: vec![AppRule {
                bundle_id: "com.apple.Safari".to_string(),
                app_name: "Safari".to_string(),
                input_source_id: "safari".to_string(),
                enabled: false,
            }],
            recovery: RecoveryConfig::default(),
        };

        assert_eq!(
            resolve_target_input_source(&config, &safari()),
            Some("default".to_string())
        );
    }

    #[test]
    fn disabled_global_switch_returns_none() {
        let config = AppConfig {
            enabled: false,
            default_input_source_id: Some("default".to_string()),
            app_rules: Vec::new(),
            recovery: RecoveryConfig::default(),
        };

        assert_eq!(resolve_target_input_source(&config, &safari()), None);
    }
}
