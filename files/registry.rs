//! Windows registry read helpers for Scrivener 4.

pub const APP_KEY: &str = "Software\\Scrivener\\Scrivener 4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Scrivener 4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Scrivener 4") },
        RegValue { name: "Version",     value: String::from("v1.3.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Scrivener 4") },
        RegValue { name: "Publisher",       value: String::from("Scrivener") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Scrivener 4\\uninstall.exe\"") },
    ]
}
