//! Windows registry read helpers for Skyvern.

pub const APP_KEY: &str = "Software\\Skyvern\\Skyvern";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Skyvern";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Skyvern") },
        RegValue { name: "Version",     value: String::from("v2.4.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Skyvern") },
        RegValue { name: "Publisher",       value: String::from("Skyvern") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Skyvern\\uninstall.exe\"") },
    ]
}
