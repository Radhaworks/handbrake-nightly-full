//! Windows registry read helpers for Handbrake Nightly Full.

pub const APP_KEY: &str = "Software\\Handbrake\\Handbrake Nightly Full";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Handbrake Nightly Full";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Handbrake Nightly Full") },
        RegValue { name: "Version",     value: String::from("v3.0.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Handbrake Nightly Full") },
        RegValue { name: "Publisher",       value: String::from("Handbrake") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Handbrake Nightly Full\\uninstall.exe\"") },
    ]
}
