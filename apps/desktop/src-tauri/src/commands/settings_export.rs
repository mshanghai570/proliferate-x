use std::fs;
use std::path::{Path, PathBuf};

use rfd::FileDialog;
use serde::Serialize;

const MAX_SETTINGS_EXPORT_BYTES: usize = 256 * 1024;

pub(crate) const DIALOG_FAILED: &str = "SETTINGS_EXPORT_DIALOG_FAILED";
pub(crate) const READ_FAILED: &str = "SETTINGS_EXPORT_READ_FAILED";
pub(crate) const WRITE_FAILED: &str = "SETTINGS_EXPORT_WRITE_FAILED";
pub(crate) const INVALID_UTF8: &str = "SETTINGS_EXPORT_INVALID_UTF8";
pub(crate) const TOO_LARGE: &str = "SETTINGS_EXPORT_TOO_LARGE";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsExportFile {
    pub file_name: String,
    pub contents: String,
}

fn file_name(path: &Path) -> Result<String, String> {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .ok_or_else(|| READ_FAILED.to_string())
}

pub(crate) fn read_settings_export(path: &Path) -> Result<SettingsExportFile, String> {
    let bytes = fs::read(path).map_err(|_| READ_FAILED.to_string())?;
    if bytes.len() > MAX_SETTINGS_EXPORT_BYTES {
        return Err(TOO_LARGE.to_string());
    }
    let contents = String::from_utf8(bytes).map_err(|_| INVALID_UTF8.to_string())?;
    Ok(SettingsExportFile {
        file_name: file_name(path)?,
        contents,
    })
}

pub(crate) fn write_settings_export(path: &Path, contents: &str) -> Result<String, String> {
    if contents.as_bytes().len() > MAX_SETTINGS_EXPORT_BYTES {
        return Err(TOO_LARGE.to_string());
    }
    fs::write(path, contents).map_err(|_| WRITE_FAILED.to_string())?;
    file_name(path)
}

fn valid_suggested_file_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value == value.trim()
        && !value.contains(['/', '\\'])
        && !value.contains("..")
}

#[tauri::command]
pub fn open_settings_export() -> Result<Option<SettingsExportFile>, String> {
    let Some(path) = FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    else {
        return Ok(None);
    };
    read_settings_export(&path).map(Some)
}

#[tauri::command]
pub fn save_settings_export(
    suggested_file_name: String,
    contents: String,
) -> Result<Option<String>, String> {
    if !valid_suggested_file_name(&suggested_file_name) {
        return Err(DIALOG_FAILED.to_string());
    }
    if contents.as_bytes().len() > MAX_SETTINGS_EXPORT_BYTES {
        return Err(TOO_LARGE.to_string());
    }
    let Some(path) = FileDialog::new()
        .add_filter("JSON", &["json"])
        .set_file_name(&suggested_file_name)
        .save_file()
    else {
        return Ok(None);
    };
    write_settings_export(&path, &contents).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "proliferate-settings-export-{}-{name}",
            uuid::Uuid::new_v4()
        ))
    }

    #[test]
    fn read_write_round_trip_returns_only_the_file_name() {
        let path = temp_path("round-trip.json");
        write_settings_export(&path, "{\"version\":1}").expect("write succeeds");
        let read = read_settings_export(&path).expect("read succeeds");
        assert_eq!(read.file_name, path.file_name().unwrap().to_str().unwrap());
        assert_eq!(read.contents, "{\"version\":1}");
        assert!(!read.file_name.contains("/"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn oversized_contents_are_rejected_before_writing() {
        let path = temp_path("oversized.json");
        let contents = "a".repeat(MAX_SETTINGS_EXPORT_BYTES + 1);
        let error = write_settings_export(&path, &contents).expect_err("oversized write fails");
        assert_eq!(error, TOO_LARGE);
        assert!(!path.exists());
    }

    #[test]
    fn invalid_utf8_is_bounded() {
        let path = temp_path("invalid-utf8.json");
        fs::write(&path, [0xff, 0xfe]).expect("write bytes");
        let error = read_settings_export(&path).expect_err("invalid text fails");
        assert_eq!(error, INVALID_UTF8);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn suggested_file_names_cannot_carry_paths() {
        assert!(!valid_suggested_file_name("../secrets.json"));
        assert!(!valid_suggested_file_name("/tmp/secrets.json"));
        assert!(valid_suggested_file_name("proliferate-x-preferences.json"));
    }
}
