//! Windows registry read helpers for Lost Marble Moho Debut 14.

pub const APP_KEY: &str = "Software\\Lost\\Lost Marble Moho Debut 14";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Lost Marble Moho Debut 14";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Lost Marble Moho Debut 14") },
        RegValue { name: "Version",     value: String::from("v2.5.1") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Lost Marble Moho Debut 14") },
        RegValue { name: "Publisher",       value: String::from("Lost") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Lost Marble Moho Debut 14\\uninstall.exe\"") },
    ]
}
