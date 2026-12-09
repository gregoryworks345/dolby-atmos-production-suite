//! Windows registry read helpers for Dolby Atmos Production Suite.

pub const APP_KEY: &str = "Software\\Dolby\\Dolby Atmos Production Suite";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dolby Atmos Production Suite";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dolby Atmos Production Suite") },
        RegValue { name: "Version",     value: String::from("v4.7.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dolby Atmos Production Suite") },
        RegValue { name: "Publisher",       value: String::from("Dolby") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dolby Atmos Production Suite\\uninstall.exe\"") },
    ]
}
