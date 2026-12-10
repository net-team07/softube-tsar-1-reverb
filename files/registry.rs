//! Windows registry read helpers for Softube Tsar 1 Reverb.

pub const APP_KEY: &str = "Software\\Softube\\Softube Tsar 1 Reverb";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Tsar 1 Reverb";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Tsar 1 Reverb") },
        RegValue { name: "Version",     value: String::from("v3.1.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Tsar 1 Reverb") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Tsar 1 Reverb\\uninstall.exe\"") },
    ]
}
