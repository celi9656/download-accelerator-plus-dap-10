//! Windows registry read helpers for Download Accelerator Plus Dap 10.

pub const APP_KEY: &str = "Software\\Download\\Download Accelerator Plus Dap 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Download Accelerator Plus Dap 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Download Accelerator Plus Dap 10") },
        RegValue { name: "Version",     value: String::from("v4.0.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Download Accelerator Plus Dap 10") },
        RegValue { name: "Publisher",       value: String::from("Download") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Download Accelerator Plus Dap 10\\uninstall.exe\"") },
    ]
}
