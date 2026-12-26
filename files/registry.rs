//! Windows registry read helpers for Imhex Nightly.

pub const APP_KEY: &str = "Software\\Imhex\\Imhex Nightly";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Imhex Nightly";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Imhex Nightly") },
        RegValue { name: "Version",     value: String::from("v2.5.10") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Imhex Nightly") },
        RegValue { name: "Publisher",       value: String::from("Imhex") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Imhex Nightly\\uninstall.exe\"") },
    ]
}
