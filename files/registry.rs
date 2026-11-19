//! Windows registry read helpers for Fabfilter One 4.

pub const APP_KEY: &str = "Software\\Fabfilter\\Fabfilter One 4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fabfilter One 4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fabfilter One 4") },
        RegValue { name: "Version",     value: String::from("v1.6.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fabfilter One 4") },
        RegValue { name: "Publisher",       value: String::from("Fabfilter") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fabfilter One 4\\uninstall.exe\"") },
    ]
}
