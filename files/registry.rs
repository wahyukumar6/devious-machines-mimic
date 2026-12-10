//! Windows registry read helpers for Devious Machines Mimic.

pub const APP_KEY: &str = "Software\\Devious\\Devious Machines Mimic";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Devious Machines Mimic";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Devious Machines Mimic") },
        RegValue { name: "Version",     value: String::from("v3.6.20") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Devious Machines Mimic") },
        RegValue { name: "Publisher",       value: String::from("Devious") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Devious Machines Mimic\\uninstall.exe\"") },
    ]
}
