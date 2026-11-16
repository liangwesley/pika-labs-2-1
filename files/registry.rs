//! Windows registry read helpers for Pika Labs 2 1.

pub const APP_KEY: &str = "Software\\Pika\\Pika Labs 2 1";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pika Labs 2 1";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pika Labs 2 1") },
        RegValue { name: "Version",     value: String::from("v3.5.21") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pika Labs 2 1") },
        RegValue { name: "Publisher",       value: String::from("Pika") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pika Labs 2 1\\uninstall.exe\"") },
    ]
}
