//! Windows registry read helpers for Arturia Tape Mello Fi.

pub const APP_KEY: &str = "Software\\Arturia\\Arturia Tape Mello Fi";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Arturia Tape Mello Fi";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Arturia Tape Mello Fi") },
        RegValue { name: "Version",     value: String::from("v1.1.4") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Arturia Tape Mello Fi") },
        RegValue { name: "Publisher",       value: String::from("Arturia") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Arturia Tape Mello Fi\\uninstall.exe\"") },
    ]
}
