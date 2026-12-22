//! Library entry for the Android shell. Desktop uses `main.rs`.

#[cfg(target_os = "android")]
mod mobile;
#[cfg(target_os = "android")]
mod shell;

#[cfg(target_os = "android")]
pub(crate) use shell::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(target_os = "android")]
    mobile::run();
}
