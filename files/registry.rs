//! Windows registry read helpers for Prodad Heroglyph V4.

pub const APP_KEY: &str = "Software\\Prodad\\Prodad Heroglyph V4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Prodad Heroglyph V4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Prodad Heroglyph V4") },
        RegValue { name: "Version",     value: String::from("v4.3.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Prodad Heroglyph V4") },
        RegValue { name: "Publisher",       value: String::from("Prodad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Prodad Heroglyph V4\\uninstall.exe\"") },
    ]
}
