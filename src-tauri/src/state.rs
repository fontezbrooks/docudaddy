use crate::services::{ InputListener, RecordingService, ScreenshotService, TranscriptionService };
use parking_lot::Mutex;
use std::path::PathBuf;
use std::sync::Arc;

pub struct Services {
    pub recording: RecordingService,
    pub screenshot: ScreenshotService,
    pub transcription: Option<TranscriptionService>,
    pub input_listener: InputListener,
}

impl Services {
    pub fn new(app_data_dir: PathBuf, model_path: PathBuf) -> Result<Self, String> {
        // Use ~/DocuDaddy/screenshots for user-friendly access
        let screenshot_dir = dirs_next
            ::home_dir()
            .unwrap_or_else(|| app_data_dir.clone())
            .join("DocuDaddy")
            .join("screenshots");

        std::fs
            ::create_dir_all(&screenshot_dir)
            .map_err(|e| format!("Failed to create screenshot directory: {}", e))?;

        log::info!("Screenshots will be saved to: {:?}", screenshot_dir);

        // Transcription is optional - gracefully handle missing model
        let transcription = if model_path.exists() {
            match TranscriptionService::new(model_path.clone()) {
                Ok(service) => {
                    log::info!(
                        "Transcription service initialized with model: {:?}",
                        model_path
                    );
                    Some(service)
                }
                Err(e) => {
                    log::warn!(
                        "Failed to initialize transcription (will run without): {}",
                        e
                    );
                    None
                }
            }
        } else {
            log::warn!(
                "Whisper model not found at {:?}, transcription disabled",
                model_path
            );
            None
        };

        Ok(Self {
            recording: RecordingService::new(),
            screenshot: ScreenshotService::new(screenshot_dir),
            transcription,
            input_listener: InputListener::new(),
        })
    }
}

pub struct AppState {
    pub services: Arc<Mutex<Services>>,
}

impl AppState {
    pub fn new(services: Services) -> Self {
        Self {
            services: Arc::new(Mutex::new(services)),
        }
    }
}
