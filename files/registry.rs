//! Windows registry read helpers for Redgiant Vfx Reflection.

pub const APP_KEY: &str = "Software\\Redgiant\\Redgiant Vfx Reflection";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Redgiant Vfx Reflection";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Redgiant Vfx Reflection") },
        RegValue { name: "Version",     value: String::from("v1.5.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Redgiant Vfx Reflection") },
        RegValue { name: "Publisher",       value: String::from("Redgiant") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Redgiant Vfx Reflection\\uninstall.exe\"") },
    ]
}
