use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use plist::Value;

use crate::{
    error::{AppError, AppResult},
    types::InstalledApp,
};

const MAX_SCAN_DEPTH: usize = 4;

pub fn list_installed_apps() -> AppResult<Vec<InstalledApp>> {
    let mut apps = HashMap::<String, InstalledApp>::new();

    for root in app_roots() {
        if root.exists() {
            scan_app_dir(&root, 0, &mut apps)?;
        }
    }

    let mut result = apps.into_values().collect::<Vec<_>>();
    result.sort_by(|left, right| left.app_name.cmp(&right.app_name));
    Ok(result)
}

fn app_roots() -> Vec<PathBuf> {
    let mut roots = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/System/Applications"),
    ];

    if let Some(home) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(home).join("Applications"));
    }

    roots
}

fn scan_app_dir(
    dir: &Path,
    depth: usize,
    apps: &mut HashMap<String, InstalledApp>,
) -> AppResult<()> {
    if depth > MAX_SCAN_DEPTH {
        return Ok(());
    }

    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => return Ok(()),
        Err(error) => return Err(AppError::Io(error)),
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        if is_app_bundle(&path) {
            if let Some(app) = read_app_bundle(&path) {
                apps.entry(app.bundle_id.clone()).or_insert(app);
            }
            continue;
        }

        scan_app_dir(&path, depth + 1, apps)?;
    }

    Ok(())
}

fn is_app_bundle(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("app"))
}

fn read_app_bundle(path: &Path) -> Option<InstalledApp> {
    let info_path = path.join("Contents/Info.plist");
    let plist = Value::from_file(info_path).ok()?;
    let dict = plist.as_dictionary()?;
    let bundle_id = dict
        .get("CFBundleIdentifier")
        .and_then(Value::as_string)?
        .to_string();
    let fallback_name = dict
        .get("CFBundleDisplayName")
        .or_else(|| dict.get("CFBundleName"))
        .and_then(Value::as_string)
        .map(ToOwned::to_owned);
    let app_name = localized_app_name(path)
        .or(fallback_name)
        .or_else(|| {
            path.file_stem()
                .and_then(|name| name.to_str())
                .map(ToOwned::to_owned)
        })
        .unwrap_or_else(|| bundle_id.clone());

    Some(InstalledApp {
        bundle_id,
        app_name,
        path: path.display().to_string(),
    })
}

fn localized_app_name(app_path: &Path) -> Option<String> {
    const LOCALE_DIRS: [&str; 7] = [
        "zh-Hans.lproj",
        "zh_CN.lproj",
        "zh-Hant.lproj",
        "zh_TW.lproj",
        "zh.lproj",
        "Base.lproj",
        "en.lproj",
    ];

    LOCALE_DIRS.into_iter().find_map(|locale_dir| {
        let strings_path = app_path
            .join("Contents/Resources")
            .join(locale_dir)
            .join("InfoPlist.strings");
        read_localized_name_from_strings(&strings_path)
    })
}

fn read_localized_name_from_strings(path: &Path) -> Option<String> {
    if !path.exists() {
        return None;
    }

    if let Ok(value) = Value::from_file(path) {
        if let Some(dict) = value.as_dictionary() {
            return dict
                .get("CFBundleDisplayName")
                .or_else(|| dict.get("CFBundleName"))
                .and_then(Value::as_string)
                .map(ToOwned::to_owned);
        }
    }

    let content = fs::read_to_string(path).ok()?;
    parse_strings_value(&content, "CFBundleDisplayName")
        .or_else(|| parse_strings_value(&content, "CFBundleName"))
}

fn parse_strings_value(content: &str, key: &str) -> Option<String> {
    let key_marker = format!("\"{key}\"");
    let key_index = content.find(&key_marker)?;
    let after_key = &content[key_index + key_marker.len()..];
    let equals_index = after_key.find('=')?;
    let after_equals = after_key[equals_index + 1..].trim_start();
    let value_start = after_equals.find('"')?;
    let mut value = String::new();
    let mut escaped = false;

    for character in after_equals[value_start + 1..].chars() {
        if escaped {
            value.push(character);
            escaped = false;
            continue;
        }

        if character == '\\' {
            escaped = true;
            continue;
        }

        if character == '"' {
            return Some(value);
        }

        value.push(character);
    }

    None
}
