use std::{collections::HashSet, ffi::c_void, ptr};

use core_foundation::{
    array::{CFArrayGetCount, CFArrayGetValueAtIndex, CFArrayRef},
    base::{Boolean, CFRelease, CFTypeRef, TCFType},
    boolean::CFBoolean,
    dictionary::CFDictionaryRef,
    string::{CFString, CFStringRef},
};

use crate::{
    error::{AppError, AppResult},
    types::InputSource,
};

type TisInputSourceRef = *const c_void;
type OsStatus = i32;

#[link(name = "Carbon", kind = "framework")]
extern "C" {
    static kTISPropertyInputSourceID: CFStringRef;
    static kTISPropertyLocalizedName: CFStringRef;
    static kTISPropertyInputSourceCategory: CFStringRef;
    static kTISPropertyInputSourceIsEnabled: CFStringRef;
    static kTISPropertyInputSourceIsSelectCapable: CFStringRef;
    static kTISCategoryKeyboardInputSource: CFStringRef;

    fn TISCreateInputSourceList(
        properties: CFDictionaryRef,
        include_all_installed: Boolean,
    ) -> CFArrayRef;
    fn TISGetInputSourceProperty(
        input_source: TisInputSourceRef,
        property_key: CFStringRef,
    ) -> CFTypeRef;
    fn TISCopyCurrentKeyboardInputSource() -> TisInputSourceRef;
    fn TISSelectInputSource(input_source: TisInputSourceRef) -> OsStatus;
}

pub fn list_input_sources() -> AppResult<Vec<InputSource>> {
    let sources = unsafe { TISCreateInputSourceList(ptr::null(), 0) };
    if sources.is_null() {
        return Err(AppError::MacOs("无法读取系统输入法列表".to_string()));
    }

    let count = unsafe { CFArrayGetCount(sources) };
    let mut result = Vec::new();
    let mut seen_ids = HashSet::new();
    let mut seen_names = HashSet::new();

    for index in 0..count {
        let source = unsafe { CFArrayGetValueAtIndex(sources, index) as TisInputSourceRef };
        if source.is_null() {
            continue;
        }

        // 只展示用户在系统输入法设置中启用、并且可以被 TISSelectInputSource 选中的键盘输入源。
        // 这会过滤掉 PressAndHold、未启用输入法、以及系统返回的不可选辅助输入源。
        if !is_enabled_keyboard_input_source(source) {
            continue;
        }

        let Some(id) = get_string_property(source, unsafe { kTISPropertyInputSourceID }) else {
            continue;
        };
        let name = get_string_property(source, unsafe { kTISPropertyLocalizedName })
            .unwrap_or_else(|| id.clone());
        if !seen_ids.insert(id.clone()) || !seen_names.insert(name.clone()) {
            continue;
        }

        result.push(InputSource {
            id,
            name,
            enabled: true,
        });
    }

    unsafe { CFRelease(sources as CFTypeRef) };
    result.sort_by(|left, right| left.name.cmp(&right.name));

    Ok(result)
}

pub fn select_input_source(input_source_id: &str) -> AppResult<()> {
    if current_input_source_id()?.as_deref() == Some(input_source_id) {
        return Ok(());
    }

    let sources = unsafe { TISCreateInputSourceList(ptr::null(), 1) };
    if sources.is_null() {
        return Err(AppError::MacOs("无法读取系统输入法列表".to_string()));
    }

    let count = unsafe { CFArrayGetCount(sources) };
    let mut matched_source: Option<TisInputSourceRef> = None;

    for index in 0..count {
        let source = unsafe { CFArrayGetValueAtIndex(sources, index) as TisInputSourceRef };
        if source.is_null() {
            continue;
        }

        if !is_enabled_keyboard_input_source(source) {
            continue;
        }

        if get_string_property(source, unsafe { kTISPropertyInputSourceID }).as_deref()
            == Some(input_source_id)
        {
            matched_source = Some(source);
            break;
        }
    }

    let Some(source) = matched_source else {
        unsafe { CFRelease(sources as CFTypeRef) };
        return Err(AppError::InputSourceNotFound(input_source_id.to_string()));
    };

    let status = unsafe { TISSelectInputSource(source) };
    unsafe { CFRelease(sources as CFTypeRef) };

    if status == 0 {
        Ok(())
    } else {
        Err(AppError::MacOs(format!(
            "切换输入法失败，OSStatus={status}"
        )))
    }
}

pub fn current_input_source_id() -> AppResult<Option<String>> {
    let source = unsafe { TISCopyCurrentKeyboardInputSource() };
    if source.is_null() {
        return Ok(None);
    }

    let id = get_string_property(source, unsafe { kTISPropertyInputSourceID });
    unsafe { CFRelease(source as CFTypeRef) };
    Ok(id)
}

fn is_enabled_keyboard_input_source(input_source: TisInputSourceRef) -> bool {
    let category = get_string_property(input_source, unsafe { kTISPropertyInputSourceCategory });
    let keyboard_category =
        unsafe { CFString::wrap_under_get_rule(kTISCategoryKeyboardInputSource) }.to_string();

    category.as_deref() == Some(keyboard_category.as_str())
        && get_bool_property(input_source, unsafe { kTISPropertyInputSourceIsEnabled })
            .unwrap_or(false)
        && get_bool_property(input_source, unsafe {
            kTISPropertyInputSourceIsSelectCapable
        })
        .unwrap_or(false)
}

fn get_string_property(input_source: TisInputSourceRef, key: CFStringRef) -> Option<String> {
    if key.is_null() {
        return None;
    }

    let value = unsafe { TISGetInputSourceProperty(input_source, key) };
    if value.is_null() {
        return None;
    }

    let text = unsafe { CFString::wrap_under_get_rule(value as CFStringRef) };
    Some(text.to_string())
}

fn get_bool_property(input_source: TisInputSourceRef, key: CFStringRef) -> Option<bool> {
    if key.is_null() {
        return None;
    }

    let value = unsafe { TISGetInputSourceProperty(input_source, key) };
    if value.is_null() {
        return None;
    }

    let boolean =
        unsafe { CFBoolean::wrap_under_get_rule(value as core_foundation::boolean::CFBooleanRef) };
    Some(bool::from(boolean))
}
