//! Windows registry read helpers for One Commander Free.

pub const APP_KEY: &str = "Software\\One\\One Commander Free";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\One Commander Free";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\One Commander Free") },
        RegValue { name: "Version",     value: String::from("v4.3.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("One Commander Free") },
        RegValue { name: "Publisher",       value: String::from("One") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\One Commander Free\\uninstall.exe\"") },
    ]
}
