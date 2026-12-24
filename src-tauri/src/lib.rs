mod activity;
mod ai_components;
mod audio;
mod commands;
mod document;
mod http;
mod paths;
mod speech;
mod stt;
mod text_chunks;
mod tts;
mod updates;
mod vietnote_text;

use std::fs;
use tauri::{Manager, RunEvent, WebviewWindowBuilder};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let handle = app.handle();
            // Clips are temporary: users export what they want to keep.
            let cache = paths::audio_cache(handle)?;
            let _ = fs::remove_dir_all(&cache);
            fs::create_dir_all(&cache)?;
            let logs = app.path().app_log_dir()?;
            fs::create_dir_all(&logs)?;

            let root = paths::DataRoot::locate(handle)?;
            // Before the engine starts: undo a replacement that was cut off, by a power failure for example.
            ai_components::recover(&root);
            app.manage(activity::Activity::default());
            app.manage(updates::Updates::default());
            app.manage(tts::TtsEngine::new(root.clone(), logs.join("tts-engine.log")));
            app.manage(commands::SpeechCancels::default());
            app.manage(stt::SttEngine::default());
            app.manage(root);

            // Windows made from the configuration alone ask for permission on every paste button click.
            let window = app.config().app.windows.first().ok_or("no window configured")?.clone();
            WebviewWindowBuilder::from_config(handle, &window)?.enable_clipboard_access().build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app_status,
            commands::list_voices,
            commands::synthesize,
            commands::cancel_speech,
            commands::prepare_reference,
            commands::clone_voice,
            commands::delete_voice,
            commands::transcribe,
            commands::export_audio,
            commands::export_text,
            commands::read_document,
            updates::ai_component_status,
            updates::install_ai_components,
            updates::check_app_update,
            updates::download_app_update,
            updates::install_app_update,
            updates::cancel_download,
        ])
        .build(tauri::generate_context!())
        .expect("cannot start Speech Bee")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                app.state::<tts::TtsEngine>().shutdown();
            }
        });
}
