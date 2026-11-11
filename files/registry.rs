//! Windows registry read helpers for Sketch 93 Windows.

pub const APP_KEY: &str = "Software\\Sketch\\Sketch 93 Windows";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sketch 93 Windows";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sketch 93 Windows") },
        RegValue { name: "Version",     value: String::from("v2.9.19") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sketch 93 Windows") },
        RegValue { name: "Publisher",       value: String::from("Sketch") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sketch 93 Windows\\uninstall.exe\"") },
    ]
}
