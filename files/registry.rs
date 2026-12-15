//! Windows registry read helpers for Native Instruments Vari Comp.

pub const APP_KEY: &str = "Software\\Native\\Native Instruments Vari Comp";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Native Instruments Vari Comp";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Native Instruments Vari Comp") },
        RegValue { name: "Version",     value: String::from("v3.0.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Native Instruments Vari Comp") },
        RegValue { name: "Publisher",       value: String::from("Native") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Native Instruments Vari Comp\\uninstall.exe\"") },
    ]
}
