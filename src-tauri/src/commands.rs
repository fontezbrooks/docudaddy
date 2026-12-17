use crate::services::{
    ClickButton,
    ClickEvent,
    GuideGenerator,
    InputListener,
    RecordingSession,
    Region,
    SessionData,
    TranscriptSegment,
};
use crate::state::AppState;
use std::path::PathBuf;
use tauri::{ AppHandle, State };

// ============================================================================
// Recording Commands
// ============================================================================

#[tauri::command]
pub fn recording_start(
    title: String,
    description: Option<String>,
    state: State<'_, AppState>
) -> Result<RecordingSession, String> {
    let services = state.services.lock();
    services.recording.start(title, description).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn recording_stop(state: State<'_, AppState>) -> Result<RecordingSession, String> {
    let services = state.services.lock();
    services.recording.stop().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn recording_is_active(state: State<'_, AppState>) -> bool {
    let services = state.services.lock();
    services.recording.is_recording()
}

#[tauri::command]
pub fn recording_get_session(state: State<'_, AppState>) -> Option<RecordingSession> {
    let services = state.services.lock();
    services.recording.get_session()
}

#[tauri::command]
pub fn recording_get_elapsed_time(state: State<'_, AppState>) -> u64 {
    let services = state.services.lock();
    services.recording.get_elapsed_time()
}

#[tauri::command]
pub fn recording_get_click_count(state: State<'_, AppState>) -> usize {
    let services = state.services.lock();
    services.recording.get_click_count()
}

#[tauri::command]
pub fn recording_add_click(
    x: i32,
    y: i32,
    button: String,
    state: State<'_, AppState>
) -> Result<ClickEvent, String> {
    let btn = match button.as_str() {
        "right" => ClickButton::Right,
        "middle" => ClickButton::Middle,
        _ => ClickButton::Left,
    };
    let services = state.services.lock();
    services.recording.add_click_with_position(x, y, btn).map_err(|e| e.to_string())
}

// ============================================================================
// Screenshot Commands
// ============================================================================

#[tauri::command]
pub fn screenshot_capture(state: State<'_, AppState>) -> Result<String, String> {
    let services = state.services.lock();
    services.screenshot
        .capture_screenshot()
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn screenshot_capture_region(
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    state: State<'_, AppState>
) -> Result<String, String> {
    let region = Region::new(x, y, width, height);
    let services = state.services.lock();
    services.screenshot
        .capture_region(region)
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn screenshot_start_capture(state: State<'_, AppState>) {
    let services = state.services.lock();
    services.screenshot.start_capture();
}

#[tauri::command]
pub fn screenshot_stop_capture(state: State<'_, AppState>) {
    let services = state.services.lock();
    services.screenshot.stop_capture();
}

#[tauri::command]
pub fn screenshot_get_count(state: State<'_, AppState>) -> u32 {
    let services = state.services.lock();
    services.screenshot.get_screenshot_count()
}

#[tauri::command]
pub fn screenshot_set_dir(dir: String, state: State<'_, AppState>) {
    let services = state.services.lock();
    services.screenshot.set_capture_dir(PathBuf::from(dir));
}

#[tauri::command]
pub fn screenshot_attach_to_last_click(
    screenshot_path: String,
    state: State<'_, AppState>
) -> Result<(), String> {
    let services = state.services.lock();
    services.recording.attach_screenshot_to_last_click(screenshot_path).map_err(|e| e.to_string())
}

// ============================================================================
// Transcription Commands
// ============================================================================

#[tauri::command]
pub fn transcription_start(state: State<'_, AppState>) -> Result<(), String> {
    let services = state.services.lock();
    if let Some(ref transcription) = services.transcription {
        transcription.start_transcription().map_err(|e| e.to_string())
    } else {
        log::warn!("Transcription not available - no model loaded");
        Ok(()) // Gracefully continue without transcription
    }
}

#[tauri::command]
pub fn transcription_stop(state: State<'_, AppState>) -> Result<(), String> {
    let services = state.services.lock();
    if let Some(ref transcription) = services.transcription {
        transcription.stop_transcription().map_err(|e| e.to_string())
    } else {
        Ok(())
    }
}

#[tauri::command]
pub fn transcription_get_transcript(state: State<'_, AppState>) -> Vec<TranscriptSegment> {
    let services = state.services.lock();
    if let Some(ref transcription) = services.transcription {
        transcription.get_transcript()
    } else {
        Vec::new()
    }
}

#[tauri::command]
pub fn transcription_get_text(state: State<'_, AppState>) -> String {
    let services = state.services.lock();
    if let Some(ref transcription) = services.transcription {
        transcription.get_transcript_text()
    } else {
        String::new()
    }
}

#[tauri::command]
pub fn transcription_get_word_count(state: State<'_, AppState>) -> usize {
    let services = state.services.lock();
    if let Some(ref transcription) = services.transcription {
        transcription.get_word_count()
    } else {
        0
    }
}

#[tauri::command]
pub fn transcription_is_active(state: State<'_, AppState>) -> bool {
    let services = state.services.lock();
    if let Some(ref transcription) = services.transcription {
        transcription.is_transcribing()
    } else {
        false
    }
}

// ============================================================================
// Guide Generation Commands
// ============================================================================

#[tauri::command]
pub fn guide_generate(state: State<'_, AppState>) -> Result<String, String> {
    let services = state.services.lock();

    let session = services.recording
        .get_session()
        .ok_or_else(|| "No recording session available".to_string())?;

    let transcripts = if let Some(ref transcription) = services.transcription {
        transcription.get_transcript()
    } else {
        Vec::new()
    };

    let session_data = SessionData {
        title: session.title.clone(),
        description: session.description.clone(),
        session,
        transcripts,
    };

    GuideGenerator::generate_guide(&session_data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn guide_generate_from_data(session_data: SessionData) -> Result<String, String> {
    GuideGenerator::generate_guide(&session_data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn guide_export(content: String, filepath: String) -> Result<String, String> {
    let path = PathBuf::from(&filepath);
    GuideGenerator::export_guide(&content, &path)
        .map(|_| format!("Guide exported to: {}", filepath))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn guide_validate(content: String) -> Result<(), String> {
    GuideGenerator::validate_markdown(&content).map_err(|e| e.to_string())
}

// ============================================================================
// Combined Session Commands
// ============================================================================

#[tauri::command]
pub fn session_start_all(
    title: String,
    description: Option<String>,
    screenshot_dir: Option<String>,
    state: State<'_, AppState>
) -> Result<RecordingSession, String> {
    let services = state.services.lock();

    // Set screenshot directory if provided
    if let Some(dir) = screenshot_dir {
        services.screenshot.set_capture_dir(PathBuf::from(dir));
    }

    // Start all services
    services.screenshot.start_capture();

    // Start transcription if available
    if let Some(ref transcription) = services.transcription {
        if let Err(e) = transcription.start_transcription() {
            log::warn!("Failed to start transcription: {}", e);
        }
    }

    services.recording.start(title, description).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn session_stop_all(state: State<'_, AppState>) -> Result<SessionData, String> {
    let services = state.services.lock();

    // Stop recording first
    let session = services.recording.stop().map_err(|e| e.to_string())?;

    // Stop transcription if available
    let transcripts = if let Some(ref transcription) = services.transcription {
        let _ = transcription.stop_transcription();
        transcription.get_transcript()
    } else {
        Vec::new()
    };

    services.screenshot.stop_capture();

    Ok(SessionData {
        title: session.title.clone(),
        description: session.description.clone(),
        session,
        transcripts,
    })
}

#[tauri::command]
pub fn session_get_stats(state: State<'_, AppState>) -> SessionStats {
    let services = state.services.lock();

    let (word_count, is_transcribing) = if let Some(ref transcription) = services.transcription {
        (transcription.get_word_count(), transcription.is_transcribing())
    } else {
        (0, false)
    };

    SessionStats {
        is_recording: services.recording.is_recording(),
        elapsed_time_ms: services.recording.get_elapsed_time(),
        click_count: services.recording.get_click_count(),
        word_count,
        screenshot_count: services.screenshot.get_screenshot_count() as usize,
        is_transcribing,
    }
}

#[derive(serde::Serialize)]
pub struct SessionStats {
    pub is_recording: bool,
    pub elapsed_time_ms: u64,
    pub click_count: usize,
    pub word_count: usize,
    pub screenshot_count: usize,
    pub is_transcribing: bool,
}

// ============================================================================
// Input Listener Commands (for automatic click detection)
// ============================================================================

#[tauri::command]
pub fn input_listener_start(
    app_handle: AppHandle,
    state: State<'_, AppState>
) -> Result<(), String> {
    let services = state.services.lock();
    services.input_listener.set_app_handle(app_handle);
    services.input_listener.start().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn input_listener_stop(state: State<'_, AppState>) {
    let services = state.services.lock();
    services.input_listener.stop();
}

#[tauri::command]
pub fn input_listener_is_running(state: State<'_, AppState>) -> bool {
    let services = state.services.lock();
    services.input_listener.is_running()
}

#[tauri::command]
pub fn check_accessibility_permission() -> bool {
    InputListener::check_accessibility_permission()
}

#[tauri::command]
pub fn prompt_accessibility_permission() {
    InputListener::prompt_accessibility_permission();
}

// Pause input listener (for when hovering over UI)
#[tauri::command]
pub fn input_listener_pause(state: State<'_, AppState>) -> Result<(), String> {
    // For now, just stop the listener. In a full implementation,
    // the input_listener would need a pause/resume mechanism
    let services = state.services.lock();
    services.input_listener.stop();
    Ok(())
}

// Resume input listener (after hovering over UI)
#[tauri::command]
pub fn input_listener_resume(app_handle: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let services = state.services.lock();
    services.input_listener.set_app_handle(app_handle);
    services.input_listener.start().map_err(|e| e.to_string())
}

// Get the folder new guides are saved in
#[tauri::command]
pub fn get_guides_dir(state: State<'_, AppState>) -> Result<String, String> {
    let services = state.services.lock();
    let path = GuideGenerator::guide_dir(&services.screenshot.get_capture_dir());
    Ok(path.to_string_lossy().to_string())
}

// Open the folder new guides are saved in, in the file browser
#[tauri::command]
pub fn open_guides_directory(state: State<'_, AppState>) -> Result<(), String> {
    let services = state.services.lock();
    let path = GuideGenerator::guide_dir(&services.screenshot.get_capture_dir());

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        Command::new("explorer")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        use std::process::Command;
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

// ============================================================================
// Microphone Permission Commands (for transcription)
// ============================================================================

#[tauri::command]
pub fn check_microphone_permission() -> bool {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        // Check if we can access the microphone
        // This is a heuristic - the actual permission check happens when cpal tries to access the device
        let output = Command::new("osascript")
            .args(["-e", "tell application \"System Events\" to return true"])
            .output();
        match output {
            Ok(result) => result.status.success(),
            Err(_) => false,
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

#[tauri::command]
pub fn prompt_microphone_permission() {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        // Open System Preferences to the Microphone pane
        let _ = Command::new("open")
            .args(["x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"])
            .spawn();
    }
}

#[tauri::command]
pub fn prompt_screen_recording_permission() {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        // Open System Preferences to the Screen Recording pane
        let _ = Command::new("open")
            .args(["x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"])
            .spawn();
    }
}
