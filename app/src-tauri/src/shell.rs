//! Android stand-ins for the desktop shell pieces `commands.rs` calls.
//! Everything here is a no-op or an `Unsupported` error; the real work
//! (foreground service, share intent, SAF picker) comes through JNI later.

use std::sync::atomic::AtomicBool;

pub(crate) static STARTED_IN_BACKGROUND: AtomicBool = AtomicBool::new(false);

pub(crate) fn apply_shell_settings(_app: &tauri::AppHandle, _s: &prism_core::settings::Settings) {}

pub(crate) fn native_material_supported() -> bool {
    false
}

/// Opens a downloaded file with the system's default app. The opener plugin's mobile path
/// passes a bare string to its Android `open` command (which expects `{url, with}`), so
/// Prism opens the file itself through a FileProvider content URI.
pub(crate) fn open_path_native(path: &std::path::Path) -> Result<(), String> {
    let path_str = path.to_string_lossy().to_string();
    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) };
    let raw_ctx = ctx.context();
    let res = vm.attach_current_thread(|env| -> Result<bool, jni::errors::Error> {
        use jni::objects::{JClass, JObject, JValue};
        use jni::{jni_sig, jni_str};
        let context = unsafe { JObject::from_raw(env, raw_ctx.cast()) };
        let loader = env
            .call_method(
                &context,
                jni_str!("getClassLoader"),
                jni_sig!("()Ljava/lang/ClassLoader;"),
                &[],
            )?
            .l()?;
        let class_name = env.new_string("dev.prism.manager.OpenBridge")?;
        let cls_obj = env
            .call_method(
                &loader,
                jni_str!("loadClass"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Class;"),
                &[JValue::Object(class_name.as_ref())],
            )?
            .l()?;
        let class = env.cast_local::<JClass>(cls_obj)?;
        let jpath = env.new_string(&path_str)?;
        let ok = env
            .call_static_method(
                &class,
                jni_str!("open"),
                jni_sig!("(Landroid/content/Context;Ljava/lang/String;)Z"),
                &[JValue::Object(&context), JValue::Object(jpath.as_ref())],
            )?
            .z()?;
        Ok(ok)
    });
    match res {
        Ok(true) => Ok(()),
        Ok(false) => Err("No app can open this file".into()),
        Err(e) => Err(format!("Could not open the file: {e}")),
    }
}

pub(crate) async fn quit(app: &tauri::AppHandle) {
    app.exit(0);
}

#[path = "i18n.rs"]
pub(crate) mod i18n;

pub(crate) mod tray {
    use tauri::AppHandle;
    pub fn refresh(_app: &AppHandle) {}
    pub fn relabel(_app: &AppHandle) {}
}

pub(crate) mod windows {
    use std::sync::atomic::AtomicBool;
    use tauri::{AppHandle, Emitter, WebviewWindow};

    pub static MAIN_WANTED: AtomicBool = AtomicBool::new(true);

    /// Android has one webview: the UI opens the route as an overlay (see `lib/overlay.ts`).
    pub fn open(app: &AppHandle, kind: &str, id: Option<&str>) -> tauri::Result<()> {
        let route = match id {
            Some(id) => format!("/{kind}/{id}"),
            None => format!("/{kind}"),
        };
        let _ = app.emit("open-window", route);
        Ok(())
    }
    pub fn open_tools(app: &AppHandle, request: &serde_json::Value) -> tauri::Result<()> {
        let tab = match request.get("tab").and_then(|t| t.as_str()) {
            Some("shrink") => "shrink",
            _ => "convert",
        };
        let has_files = request
            .get("paths")
            .and_then(|p| p.as_array())
            .is_some_and(|p| !p.is_empty());
        let route = if has_files {
            let hex: String = request
                .to_string()
                .bytes()
                .map(|b| format!("{b:02x}"))
                .collect();
            format!("/tools/{tab}/{hex}")
        } else {
            format!("/tools/{tab}")
        };
        let _ = app.emit("open-window", route);
        Ok(())
    }
    pub fn open_details(app: &AppHandle, id: &str) -> tauri::Result<()> {
        open(app, "details", Some(id))
    }
    pub fn dispose(_w: &WebviewWindow) {}
    pub fn toggle_mini(_app: &AppHandle) -> tauri::Result<bool> {
        Ok(false)
    }
    pub fn toggle_dropzone(_app: &AppHandle) -> tauri::Result<bool> {
        Ok(false)
    }
    pub fn show_main(_app: &AppHandle) {}
}

pub(crate) mod integration {
    use std::path::PathBuf;
    use tauri::AppHandle;

    pub fn status() -> serde_json::Value {
        serde_json::json!({ "installed": false, "browsers": [] })
    }
    pub fn register() -> Result<serde_json::Value, String> {
        Ok(status())
    }
    pub fn extension_dir(_app: &AppHandle) -> Option<PathBuf> {
        None
    }
    pub fn extension_folder(_app: &AppHandle, _firefox: bool) -> Option<PathBuf> {
        None
    }
    pub fn open_browser(_browser: &str) -> Result<(), String> {
        Err("not supported on Android".into())
    }
    pub fn store_url(_browser: &str) -> &'static str {
        "https://prismdl.site/"
    }
    pub fn open_extension_store(_browser: &str) -> Result<(), String> {
        Err("not supported on Android".into())
    }
}

pub(crate) mod packaged {
    use std::path::{Path, PathBuf};

    pub fn set_autostart(_enabled: bool) -> Option<Result<bool, String>> {
        None
    }
    pub fn shown_data_dir(dir: &Path) -> PathBuf {
        dir.to_path_buf()
    }
}

pub(crate) mod appimage {
    pub fn fix_autostart_entry(_name: &str) {}
}
