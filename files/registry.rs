//! Windows registry read helpers for Oeksound Bloom.

pub const APP_KEY: &str = "Software\\Oeksound\\Oeksound Bloom";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Oeksound Bloom";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Oeksound Bloom") },
        RegValue { name: "Version",     value: String::from("v3.6.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Oeksound Bloom") },
        RegValue { name: "Publisher",       value: String::from("Oeksound") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Oeksound Bloom\\uninstall.exe\"") },
    ]
}
