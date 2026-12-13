//! Windows registry read helpers for Bentley Plaxis.

pub const APP_KEY: &str = "Software\\Bentley\\Bentley Plaxis";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bentley Plaxis";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bentley Plaxis") },
        RegValue { name: "Version",     value: String::from("v3.2.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bentley Plaxis") },
        RegValue { name: "Publisher",       value: String::from("Bentley") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bentley Plaxis\\uninstall.exe\"") },
    ]
}
