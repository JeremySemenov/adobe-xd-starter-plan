//! Windows registry read helpers for Adobe Xd Starter Plan.

pub const APP_KEY: &str = "Software\\Adobe\\Adobe Xd Starter Plan";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Adobe Xd Starter Plan";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Adobe Xd Starter Plan") },
        RegValue { name: "Version",     value: String::from("v1.3.3") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Adobe Xd Starter Plan") },
        RegValue { name: "Publisher",       value: String::from("Adobe") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Adobe Xd Starter Plan\\uninstall.exe\"") },
    ]
}
