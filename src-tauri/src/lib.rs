mod commands;
mod services;
mod state;

use state::{ AppState, Services };
use std::path::PathBuf;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    tauri::Builder
        ::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Get app data directory
            let app_data_dir = app.path().app_data_dir().expect("Failed to get app data dir");

            // Create necessary directories
            std::fs::create_dir_all(&app_data_dir).expect("Failed to create app data dir");

            // Path to Whisper model - check multiple locations
            let model_path = find_whisper_model(&app_data_dir);

            log::info!("App data directory: {:?}", app_data_dir);
            log::info!("Whisper model path: {:?}", model_path);

            // Initialize services
            let services = Services::new(app_data_dir, model_path).expect(
                "Failed to initialize services"
            );

            // Manage app state
            app.manage(AppState::new(services));

            log::info!("DocuDaddy initialized successfully");
            Ok(())
        })
        .invoke_handler(
            tauri::generate_handler![
            // Recording commands
            commands::recording_start,
            commands::recording_stop,
            commands::recording_is_active,
            commands::recording_get_session,
            commands::recording_get_elapsed_time,
            commands::recording_get_click_count,
            commands::recording_add_click,
            // Screenshot commands
            commands::screenshot_capture,
            commands::screenshot_capture_region,
            commands::screenshot_start_capture,
            commands::screenshot_stop_capture,
            commands::screenshot_get_count,
            commands::screenshot_set_dir,
            commands::screenshot_attach_to_last_click,
            // Transcription commands
            commands::transcription_start,
            commands::transcription_stop,
            commands::transcription_get_transcript,
            commands::transcription_get_text,
            commands::transcription_get_word_count,
            commands::transcription_is_active,
            // Guide commands
            commands::guide_generate,
            commands::guide_generate_from_data,
            commands::guide_export,
            commands::guide_validate,
            // Session commands
            commands::session_start_all,
            commands::session_stop_all,
            commands::session_get_stats,
            // Input listener commands (automatic click detection)
            commands::input_listener_start,
            commands::input_listener_stop,
            commands::input_listener_is_running,
            commands::input_listener_pause,
            commands::input_listener_resume,
            commands::check_accessibility_permission,
            commands::prompt_accessibility_permission,
            // Utility commands
            commands::get_screenshots_dir,
            commands::open_screenshots_directory,
            // Permission commands
            commands::check_microphone_permission,
            commands::prompt_microphone_permission,
            commands::prompt_screen_recording_permission,
        ]
        )
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn find_whisper_model(app_data_dir: &PathBuf) -> PathBuf {
    // Check locations in order of preference
    let possible_paths =
        vec![
        // 1. src-tauri/models (development)
        PathBuf::from("models/ggml-base.en.bin"),
        // 2. App data directory
        app_data_dir.join("models/ggml-base.en.bin"),
        // 3. User's home directory
        dirs_next::home_dir()
            .map(|h| h.join(".docudaddy/models/ggml-base.en.bin"))
            .unwrap_or_default(),
        // 4. Tiny model as fallback (smaller, less accurate)
        PathBuf::from("models/ggml-tiny.en.bin"),
        app_data_dir.join("models/ggml-tiny.en.bin"),
    ];

    for path in possible_paths {
        if path.exists() {
            log::info!("Found Whisper model at: {:?}", path);
            return path;
        }
    }

    // Return default path even if it doesn't exist (will fail gracefully later)
    log::warn!("Whisper model not found in any expected location");
    PathBuf::from("models/ggml-base.en.bin")
}
