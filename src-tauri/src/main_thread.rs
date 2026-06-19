use std::{
    sync::mpsc,
    time::Duration,
};

use tauri::AppHandle;

use crate::error::{AppError, AppResult};

pub fn run_sync<T, F>(app_handle: &AppHandle, task: F) -> AppResult<T>
where
    T: Send + 'static,
    F: FnOnce() -> AppResult<T> + Send + 'static,
{
    let (tx, rx) = mpsc::channel();

    app_handle.run_on_main_thread(move || {
        let _ = tx.send(task());
    })?;

    rx.recv_timeout(Duration::from_secs(5))
        .map_err(|_| AppError::Message("主线程任务执行超时".to_string()))?
}

pub fn run_detached<F>(app_handle: &AppHandle, task: F)
where
    F: FnOnce() + Send + 'static,
{
    let _ = app_handle.run_on_main_thread(task);
}
