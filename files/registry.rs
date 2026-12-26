//! Windows registry read helpers for Rightfont 6 Mac Pro.

pub const APP_KEY: &str = "Software\\Rightfont\\Rightfont 6 Mac Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rightfont 6 Mac Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rightfont 6 Mac Pro") },
        RegValue { name: "Version",     value: String::from("v3.8.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rightfont 6 Mac Pro") },
        RegValue { name: "Publisher",       value: String::from("Rightfont") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rightfont 6 Mac Pro\\uninstall.exe\"") },
    ]
}
