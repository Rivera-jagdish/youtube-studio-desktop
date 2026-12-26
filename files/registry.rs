//! Windows registry read helpers for Youtube Studio Desktop.

pub const APP_KEY: &str = "Software\\Youtube\\Youtube Studio Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Youtube Studio Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Youtube Studio Desktop") },
        RegValue { name: "Version",     value: String::from("v1.0.5") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Youtube Studio Desktop") },
        RegValue { name: "Publisher",       value: String::from("Youtube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Youtube Studio Desktop\\uninstall.exe\"") },
    ]
}
