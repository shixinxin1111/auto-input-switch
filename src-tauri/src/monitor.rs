use std::{
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use tauri::AppHandle;

use crate::{
    accessibility, app_monitor, app_state::AppState, input_source, main_thread,
    recovery::RecoveryTrigger, rule_engine,
};

pub fn start_monitor_loop(state: Arc<AppState>, app_handle: AppHandle) {
    thread::spawn(move || {
        let mut last_app_check = Instant::now() - Duration::from_secs(1);
        let mut last_focus_check = Instant::now() - Duration::from_secs(1);
        let mut last_focus_signature: Option<String> = None;
        let mut last_mouse_point = accessibility::current_mouse_location().ok();

        loop {
            let now = Instant::now();

            if now.duration_since(last_app_check) >= Duration::from_millis(400) {
                last_app_check = now;
                handle_frontmost_app_change(&state, &app_handle, now);
            }

            if now.duration_since(last_focus_check) >= Duration::from_millis(250) {
                last_focus_check = now;
                last_focus_signature = handle_focus_probe(&state, now, last_focus_signature);
            }

            handle_mouse_leave_probe(&state, now, &mut last_mouse_point);
            handle_recovery_tick(&state, &app_handle, now);

            thread::sleep(Duration::from_millis(80));
        }
    });
}

fn handle_frontmost_app_change(state: &Arc<AppState>, app_handle: &AppHandle, now: Instant) {
    let Ok(Some(app)) = app_monitor::frontmost_application() else {
        return;
    };

    let app_changed = {
        let mut current = match state.current_app.lock() {
            Ok(current) => current,
            Err(_) => return,
        };
        let changed = current.as_ref().is_none_or(|current_app| {
            current_app.bundle_id != app.bundle_id || current_app.pid != app.pid
        });
        if changed {
            *current = Some(app.clone());
        }
        changed
    };

    if !app_changed {
        return;
    }

    if let Some(target) = resolve_target_for_app(state, &app) {
        apply_target_input_source(state, app_handle, target);
    }

    if let Ok(mut recovery) = state.recovery.lock() {
        recovery.trigger(RecoveryTrigger::ForegroundAppChanged, now);
    }
}

fn handle_focus_probe(
    state: &Arc<AppState>,
    now: Instant,
    last_signature: Option<String>,
) -> Option<String> {
    let app = state.current_app.lock().ok()?.clone()?;
    let snapshot = accessibility::focused_element_snapshot(app.pid)
        .ok()
        .flatten()?;
    let signature = format!(
        "{:?}|{:?}|{:?}|{:?}",
        snapshot.role, snapshot.subrole, snapshot.title, snapshot.description
    );

    let changed = last_signature.as_ref() != Some(&signature);
    if changed {
        if let Ok(mut recovery) = state.recovery.lock() {
            if snapshot.is_password_candidate {
                // 进入密码框时不主动恢复输入法，避免和 macOS 的安全强制切换互相抢。
                // 只记录鼠标位置，等鼠标离开密码框或焦点切到普通输入区后再恢复。
                if let Ok(point) = accessibility::current_mouse_location() {
                    recovery.remember_password_mouse_origin(point);
                }
            } else {
                recovery.clear_password_mouse_origin();
                recovery.trigger(RecoveryTrigger::FocusChanged, now);
            }
        }
    }

    Some(signature)
}

fn handle_mouse_leave_probe(
    state: &Arc<AppState>,
    now: Instant,
    last_mouse_point: &mut Option<core_graphics::geometry::CGPoint>,
) {
    let Ok(point) = accessibility::current_mouse_location() else {
        return;
    };

    let Ok(mut recovery) = state.recovery.lock() else {
        return;
    };

    if recovery.should_trigger_mouse_leave(point, now) {
        return;
    }

    let moved_far_enough = last_mouse_point
        .map(|last_point| {
            let dx = point.x - last_point.x;
            let dy = point.y - last_point.y;
            (dx * dx + dy * dy).sqrt() >= 96.0
        })
        .unwrap_or(false);
    *last_mouse_point = Some(point);

    if moved_far_enough
        && state
            .last_target_input_source_id
            .lock()
            .ok()
            .and_then(|target| target.clone())
            .is_some()
    {
        recovery.trigger(RecoveryTrigger::MouseLeftPasswordField, now);
    }
}

fn handle_recovery_tick(state: &Arc<AppState>, app_handle: &AppHandle, now: Instant) {
    let should_tick = state
        .recovery
        .lock()
        .map(|mut recovery| recovery.should_tick(now))
        .unwrap_or(false);
    if !should_tick {
        return;
    }

    let target = state
        .last_target_input_source_id
        .lock()
        .ok()
        .and_then(|target| target.clone());
    if let Some(target) = target {
        main_thread::run_detached(app_handle, move || {
            let _ = input_source::select_input_source(&target);
        });
    }
}

fn resolve_target_for_app(state: &Arc<AppState>, app: &crate::types::RunningApp) -> Option<String> {
    let config = state.config.lock().ok()?.clone();
    rule_engine::resolve_target_input_source(&config, app)
}

fn apply_target_input_source(state: &Arc<AppState>, app_handle: &AppHandle, target: String) {
    if let Ok(mut last_target) = state.last_target_input_source_id.lock() {
        *last_target = Some(target.clone());
    }

    main_thread::run_detached(app_handle, move || {
        let _ = input_source::select_input_source(&target);
    });
}
