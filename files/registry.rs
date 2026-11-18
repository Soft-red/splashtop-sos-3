//! Windows registry read helpers for Splashtop Sos 3.

pub const APP_KEY: &str = "Software\\Splashtop\\Splashtop Sos 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Splashtop Sos 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Splashtop Sos 3") },
        RegValue { name: "Version",     value: String::from("v1.2.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Splashtop Sos 3") },
        RegValue { name: "Publisher",       value: String::from("Splashtop") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Splashtop Sos 3\\uninstall.exe\"") },
    ]
}
