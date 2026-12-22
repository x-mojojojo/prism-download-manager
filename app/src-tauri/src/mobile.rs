//! Android shell: Tauri entry that runs prism-core behind the same React UI.

use prism_core::manager::{Core, CoreOptions};
use tauri::{Listener, Manager};

#[path = "commands.rs"]
pub(crate) mod commands;

/// The desktop shell's `side_effects`, reduced to what makes sense on Android: dialogs
/// become overlays in the single webview (emitted to the UI as `open-window`).
fn side_effects(app: &tauri::AppHandle, event: &prism_core::events::CoreEvent) {
    use prism_core::events::CoreEvent;
    match event {
        CoreEvent::CaptureRequested(info) => {
            let _ = crate::windows::open(app, "capture", Some(&info.id));
        }
        CoreEvent::BatchRequested(info) => {
            let _ = crate::windows::open(app, "batch", Some(&info.id));
        }
        CoreEvent::VideoRequested(info) => {
            let _ = crate::windows::open(app, "video", Some(&info.id));
        }
        CoreEvent::Completed(item) => {
            let _ = crate::windows::open(app, "complete", Some(&item.id));
        }
        CoreEvent::OpenTorrent { source } => {
            let _ = crate::windows::open(app, "torrent", Some(&hex(source)));
        }
        CoreEvent::OpenModel { source } => {
            let id = (!source.is_empty()).then(|| hex(source));
            let _ = crate::windows::open(app, "model", id.as_deref());
        }
        _ => {}
    }
}

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}

const FGS_ACTION_START: &str = "dev.prism.manager.action.FOREGROUND_START";
const FGS_ACTION_STOP: &str = "dev.prism.manager.action.FOREGROUND_STOP";

/// Starts or stops the Android foreground service that keeps downloads alive in the background.
fn foreground_service(active: bool) {
    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) };
    let raw_ctx = ctx.context();
    let res = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        use jni::{jni_sig, jni_str};
        let context = unsafe { JObject::from_raw(env, raw_ctx.cast()) };
        let intent_class = env.find_class(jni_str!("android/content/Intent"))?;
        let action_str = env.new_string(if active { FGS_ACTION_START } else { FGS_ACTION_STOP })?;
        let intent = env.new_object(
            &intent_class,
            jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(action_str.as_ref())],
        )?;
        // Service intents must be explicit: name the service class in this package.
        let pkg = env
            .call_method(
                &context,
                jni_str!("getPackageName"),
                jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        let service_class = env.new_string("dev.prism.manager.DownloadService")?;
        let pkg_obj: &JObject = pkg.as_ref();
        let class_obj: &JObject = service_class.as_ref();
        env.call_method(
            &intent,
            jni_str!("setClassName"),
            jni_sig!("(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;"),
            &[JValue::Object(pkg_obj), JValue::Object(class_obj)],
        )?;
        if active {
            env.call_method(
                &context,
                jni_str!("startForegroundService"),
                jni_sig!("(Landroid/content/Intent;)Landroid/content/ComponentName;"),
                &[JValue::Object(&intent)],
            )?;
        } else {
            env.call_method(
                &context,
                jni_str!("stopService"),
                jni_sig!("(Landroid/content/Intent;)Z"),
                &[JValue::Object(&intent)],
            )?;
        }
        Ok(())
    });
    if let Err(e) = res {
        tracing::warn!("foreground service call failed: {e}");
    }
}

#[tauri::command]
pub(crate) fn set_background_active(active: bool) {
    foreground_service(active);
}

/// A link shared to Prism or opened with it (written by MainActivity before the UI asks).
#[tauri::command]
pub(crate) fn take_shared_url() -> Option<String> {
    let path = prism_core::paths::data_dir().join("pending-share.txt");
    let url = std::fs::read_to_string(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    let url = url.trim().to_string();
    (!url.is_empty()).then_some(url)
}

/// tao hands the JVM and a global application Context to `ndk_context`; hand them on to
/// rustls-platform-verifier so HTTPS uses Android's system certificates.
fn init_tls_verifier() {
    let ctx = ndk_context::android_context();
    let vm = unsafe { jni::JavaVM::from_raw(ctx.vm().cast()) };
    let raw_ctx = ctx.context();
    let res = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        let context = unsafe { jni::objects::JObject::from_raw(env, raw_ctx.cast()) };
        rustls_platform_verifier::android::init_with_env(env, context)
    });
    if let Err(e) = res {
        tracing::warn!("TLS verifier init failed: {e}");
    }
}

pub fn run() {
    // Core logging goes to the Android log (logcat tag RustStdoutStderr).
    let _ = tracing_subscriber::fmt()
        .with_env_filter("prism_core=info,prism_torrent=debug,prism_engine=warn,librqbit=warn")
        .try_init();
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let handle = app.handle().clone();
            // HTTPS on Android: rustls-platform-verifier asks the system trust store through JNI.
            init_tls_verifier();
            // Android has no XDG dirs: point prism-core at the app sandbox before it starts.
            let data_dir = app
                .path()
                .local_data_dir()
                .unwrap_or_else(|_| prism_core::paths::data_dir());
            // SAFETY: called before Core::start spawns any worker threads.
            unsafe {
                std::env::set_var(prism_core::paths::DATA_DIR_ENV, &data_dir);
                if let Ok(downloads) = app.path().download_dir() {
                    std::env::set_var("PRISM_DOWNLOAD_DIR", downloads);
                }
            }
            let opts = CoreOptions {
                data_dir,
                clipboard: false,
                ..Default::default()
            };
            let core = tauri::async_runtime::block_on(Core::start(opts))
                .map_err(|e| format!("Prism failed to start: {e:#}"))?;
            app.manage(core.clone());
            // Forward core events to the webview under the same channel name as desktop.
            let mut rx = core.subscribe();
            let h = handle.clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    match rx.recv().await {
                        Ok(event) => {
                            side_effects(&h, &event);
                            let _ = tauri::Emitter::emit(&h, "core", &event);
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                            let _ = tauri::Emitter::emit(
                                &h,
                                "core",
                                &prism_core::events::CoreEvent::ItemsAdded(
                                    h.state::<Core>().bootstrap().items,
                                ),
                            );
                        }
                        Err(_) => break,
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::bootstrap,
            commands::update_settings,
            commands::toggle_speed_limiter,
            commands::add_url,
            commands::get_capture,
            commands::confirm_capture,
            commands::cancel_capture,
            commands::reprobe_capture,
            commands::zip_contents,
            commands::extract_zip_file,
            commands::cancel_zip_file,
            commands::batch_from_pattern,
            commands::batch_from_text,
            commands::get_batch,
            commands::batch_link_size,
            commands::confirm_batch,
            commands::cancel_batch,
            commands::get_video,
            commands::open_video_url,
            commands::probe_video,
            commands::confirm_video,
            commands::video_file_exists,
            commands::set_pinned,
            commands::statistics,
            commands::clear_statistics,
            commands::missing_files,
            commands::remove_old_finished,
            commands::cancel_video,
            commands::add_stream,
            commands::inspect_torrent,
            commands::torrent_files,
            commands::set_torrent_files,
            commands::read_torrent_file,
            commands::add_torrent,
            commands::hf_context,
            commands::hf_repo,
            commands::hf_search,
            commands::hf_present,
            commands::hf_add,
            commands::media_inspect,
            commands::media_plan,
            commands::media_start,
            commands::media_cancel,
            commands::media_jobs,
            commands::media_clear,
            commands::open_tools,
            commands::open_file,
            commands::reveal_path,
            commands::start_items,
            commands::pause_items,
            commands::pause_all,
            commands::resume_all,
            commands::delete_items,
            commands::restore_items,
            commands::empty_trash,
            commands::remove_completed,
            commands::redownload,
            commands::update_item,
            commands::item_details,
            commands::open_item,
            commands::reveal_item,
            commands::start_file_drag,
            commands::start_files_drag,
            commands::open_path,
            commands::assign_to_queue,
            commands::move_to_folder,
            commands::move_in_queue,
            commands::upsert_queue,
            commands::delete_queue,
            commands::start_queue,
            commands::stop_queue,
            commands::next_schedule_runs,
            commands::cancel_post_action,
            commands::upsert_category,
            commands::delete_category,
            commands::grabber_projects,
            commands::start_grabber,
            commands::stop_grabber,
            commands::delete_grabber_project,
            commands::download_grabbed,
            commands::export_list,
            commands::import_list,
            commands::export_settings,
            commands::import_settings,
            commands::export_diagnostics,
            commands::tool_status,
            commands::ensure_tools,
            commands::update_ytdlp,
            commands::integration_status,
            commands::repair_integration,
            commands::extension_dir,
            commands::extension_folder,
            commands::open_browser,
            commands::open_extension_store,
            commands::play_sound,
            commands::extract_item,
            commands::read_sound_file,
            commands::open_details,
            commands::open_window,
            commands::toggle_mini,
            commands::dispose_window,
            commands::toggle_dropzone,
            commands::show_main,
            commands::main_window_starts_visible,
            commands::native_material,
            commands::app_run_id,
            commands::set_ui_language,
            commands::remove_deleted_files,
            commands::set_autostart,
            commands::quit_app,
            commands::free_space,
            commands::data_dir,
            commands::clipboard_read,
            commands::clipboard_write,
            set_background_active,
            take_shared_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while building Prism (Android)");
}
