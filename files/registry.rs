//! Windows registry read helpers for Stellar Converter For Ost.

pub const APP_KEY: &str = "Software\\Stellar\\Stellar Converter For Ost";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Stellar Converter For Ost";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Stellar Converter For Ost") },
        RegValue { name: "Version",     value: String::from("v1.0.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Stellar Converter For Ost") },
        RegValue { name: "Publisher",       value: String::from("Stellar") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Stellar Converter For Ost\\uninstall.exe\"") },
    ]
}
