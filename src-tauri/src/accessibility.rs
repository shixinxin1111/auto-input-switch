use std::{ffi::c_void, path::Path, ptr};

use core_foundation::{
    base::{CFRelease, CFTypeRef, TCFType},
    boolean::CFBoolean,
    dictionary::{CFDictionary, CFDictionaryRef},
    string::CFString,
};
use core_graphics::{
    event::CGEvent,
    event_source::{CGEventSource, CGEventSourceStateID},
    geometry::CGPoint,
};

use crate::{
    error::{AppError, AppResult},
    types::AccessibilityStatus,
};

type AxUiElementRef = *const c_void;
type AxError = i32;

const AX_SUCCESS: AxError = 0;

#[derive(Debug, Clone, Default)]
pub struct FocusSnapshot {
    pub role: Option<String>,
    pub subrole: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub is_password_candidate: bool,
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
    fn AXUIElementCreateApplication(pid: i32) -> AxUiElementRef;
    fn AXUIElementCopyAttributeValue(
        element: AxUiElementRef,
        attribute: core_foundation::string::CFStringRef,
        value: *mut CFTypeRef,
    ) -> AxError;
}

pub fn accessibility_status() -> AccessibilityStatus {
    let trusted = unsafe { AXIsProcessTrusted() || AXIsProcessTrustedWithOptions(ptr::null()) };
    let executable_path = std::env::current_exe()
        .map(|path| path.display().to_string())
        .unwrap_or_else(|_| "无法读取当前可执行文件路径".to_string());
    let app_bundle_path = find_app_bundle_path(Path::new(&executable_path));
    let message = if trusted {
        "辅助功能权限已开启，可以监听焦点变化和鼠标离开密码框。"
    } else {
        "辅助功能权限未对当前 APP 生效。请确认系统设置中授权的是下面显示的当前 APP，授权后需要完全退出并重新打开。"
    };

    AccessibilityStatus {
        trusted,
        message: message.to_string(),
        executable_path,
        app_bundle_path,
    }
}

pub fn request_accessibility_permission_prompt() -> bool {
    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let value = CFBoolean::true_value();
    let options = CFDictionary::from_CFType_pairs(&[(key.as_CFType(), value.as_CFType())]);

    unsafe { AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef()) }
}

fn find_app_bundle_path(executable_path: &Path) -> Option<String> {
    executable_path
        .ancestors()
        .find(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("app"))
        })
        .map(|path| path.display().to_string())
}

pub fn current_mouse_location() -> AppResult<CGPoint> {
    let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState)
        .map_err(|_| AppError::MacOs("无法创建鼠标事件源".to_string()))?;
    let event =
        CGEvent::new(source).map_err(|_| AppError::MacOs("无法读取当前鼠标位置".to_string()))?;
    Ok(event.location())
}

pub fn focused_element_snapshot(pid: i32) -> AppResult<Option<FocusSnapshot>> {
    if !accessibility_status().trusted {
        return Ok(None);
    }

    let app = unsafe { AXUIElementCreateApplication(pid) };
    if app.is_null() {
        return Ok(None);
    }

    let mut focused: CFTypeRef = ptr::null();
    let focused_attr = CFString::new("AXFocusedUIElement");
    let status = unsafe {
        AXUIElementCopyAttributeValue(app, focused_attr.as_concrete_TypeRef(), &mut focused)
    };
    unsafe { CFRelease(app as CFTypeRef) };

    if status != AX_SUCCESS || focused.is_null() {
        return Ok(None);
    }

    let element = focused as AxUiElementRef;
    let role = copy_string_attribute(element, "AXRole");
    let subrole = copy_string_attribute(element, "AXSubrole");
    let title = copy_string_attribute(element, "AXTitle");
    let description = copy_string_attribute(element, "AXDescription");

    unsafe { CFRelease(focused) };

    let is_password_candidate = looks_like_password_field(
        role.as_deref(),
        subrole.as_deref(),
        title.as_deref(),
        description.as_deref(),
    );

    Ok(Some(FocusSnapshot {
        role,
        subrole,
        title,
        description,
        is_password_candidate,
    }))
}

fn copy_string_attribute(element: AxUiElementRef, attribute: &str) -> Option<String> {
    let attr = CFString::new(attribute);
    let mut value: CFTypeRef = ptr::null();
    let status =
        unsafe { AXUIElementCopyAttributeValue(element, attr.as_concrete_TypeRef(), &mut value) };
    if status != AX_SUCCESS || value.is_null() {
        return None;
    }

    let text =
        unsafe { CFString::wrap_under_get_rule(value as core_foundation::string::CFStringRef) };
    let result = text.to_string();
    unsafe { CFRelease(value) };
    Some(result)
}

fn looks_like_password_field(
    role: Option<&str>,
    subrole: Option<&str>,
    title: Option<&str>,
    description: Option<&str>,
) -> bool {
    let joined = [role, subrole, title, description]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();

    joined.contains("password")
        || joined.contains("passcode")
        || joined.contains("secure")
        || joined.contains("密码")
        || joined.contains("口令")
}
