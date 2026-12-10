//! Windows registry read helpers for X64Dbg.

pub const APP_KEY: &str = "Software\\X64Dbg\\X64Dbg";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\X64Dbg";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\X64Dbg") },
        RegValue { name: "Version",     value: String::from("v4.0.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("X64Dbg") },
        RegValue { name: "Publisher",       value: String::from("X64Dbg") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\X64Dbg\\uninstall.exe\"") },
    ]
}
