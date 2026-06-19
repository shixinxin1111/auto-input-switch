use std::{ffi::CStr, os::raw::c_char};

use objc::{
    class, msg_send, sel, sel_impl,
    runtime::Object,
};

use crate::{
    error::{AppError, AppResult},
    types::RunningApp,
};

pub fn frontmost_application() -> AppResult<Option<RunningApp>> {
    unsafe {
        let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
        if workspace.is_null() {
            return Err(AppError::MacOs("无法访问 NSWorkspace".to_string()));
        }

        let app: *mut Object = msg_send![workspace, frontmostApplication];
        if app.is_null() {
            return Ok(None);
        }

        running_app_from_ns_application(app).map(Some)
    }
}

pub fn list_running_apps() -> AppResult<Vec<RunningApp>> {
    unsafe {
        let workspace: *mut Object = msg_send![class!(NSWorkspace), sharedWorkspace];
        if workspace.is_null() {
            return Err(AppError::MacOs("无法访问 NSWorkspace".to_string()));
        }

        let apps: *mut Object = msg_send![workspace, runningApplications];
        if apps.is_null() {
            return Ok(Vec::new());
        }

        let count: usize = msg_send![apps, count];
        let mut result = Vec::new();

        for index in 0..count {
            let app: *mut Object = msg_send![apps, objectAtIndex: index];
            if app.is_null() {
                continue;
            }

            if let Ok(item) = running_app_from_ns_application(app) {
                if !item.bundle_id.is_empty() {
                    result.push(item);
                }
            }
        }

        result.sort_by(|left, right| left.app_name.cmp(&right.app_name));
        result.dedup_by(|left, right| left.bundle_id == right.bundle_id);
        Ok(result)
    }
}

unsafe fn running_app_from_ns_application(app: *mut Object) -> AppResult<RunningApp> {
    let bundle_id_obj: *mut Object = msg_send![app, bundleIdentifier];
    let name_obj: *mut Object = msg_send![app, localizedName];
    let pid: i32 = msg_send![app, processIdentifier];

    let bundle_id = ns_string_to_string(bundle_id_obj).unwrap_or_default();
    let app_name = ns_string_to_string(name_obj).unwrap_or_else(|| bundle_id.clone());

    Ok(RunningApp {
        bundle_id,
        app_name,
        pid,
    })
}

unsafe fn ns_string_to_string(value: *mut Object) -> Option<String> {
    if value.is_null() {
        return None;
    }

    let utf8: *const c_char = msg_send![value, UTF8String];
    if utf8.is_null() {
        return None;
    }

    CStr::from_ptr(utf8).to_str().ok().map(ToOwned::to_owned)
}
