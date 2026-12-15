//! Windows registry read helpers for Xsplit Presenter.

pub const APP_KEY: &str = "Software\\Xsplit\\Xsplit Presenter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Xsplit Presenter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Xsplit Presenter") },
        RegValue { name: "Version",     value: String::from("v2.7.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Xsplit Presenter") },
        RegValue { name: "Publisher",       value: String::from("Xsplit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Xsplit Presenter\\uninstall.exe\"") },
    ]
}
