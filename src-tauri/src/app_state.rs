use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use crate::{
    config,
    error::AppResult,
    recovery::RecoveryTracker,
    types::{AppConfig, RunningApp},
};

pub type SharedAppState = Arc<AppState>;

pub struct AppState {
    pub config_path: PathBuf,
    pub config: Mutex<AppConfig>,
    pub current_app: Mutex<Option<RunningApp>>,
    pub last_target_input_source_id: Mutex<Option<String>>,
    pub recovery: Mutex<RecoveryTracker>,
}

impl AppState {
    pub fn load(config_path: PathBuf) -> AppResult<SharedAppState> {
        let config = config::load_config(&config_path)?;
        let recovery = RecoveryTracker::new(&config.recovery);

        Ok(Arc::new(Self {
            config_path,
            config: Mutex::new(config),
            current_app: Mutex::new(None),
            last_target_input_source_id: Mutex::new(None),
            recovery: Mutex::new(recovery),
        }))
    }
}
