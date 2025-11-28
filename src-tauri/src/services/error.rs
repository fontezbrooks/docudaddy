use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error, Serialize, Clone)]
pub enum RecorderError {
    #[error("Recording already active")]
    RecordingAlreadyActive,

    #[error("Recording not active")]
    RecordingNotActive,

    #[error("Screenshot failed: {0}")]
    ScreenshotFailed(String),

    #[error("Region out of bounds: {0}")]
    RegionOutOfBounds(String),

    #[error("Microphone not found")]
    MicrophoneNotFound,

    #[error("Whisper model not found at {0}")]
    WhisperModelNotFound(String),

    #[error("Transcription error: {0}")]
    TranscriptionError(String),

    #[error("Audio capture error: {0}")]
    AudioCaptureError(String),

    #[error("IO error: {0}")]
    IoError(String),

    #[error("Serialization error: {0}")]
    SerializationError(String),

    #[error("Guide generation error: {0}")]
    GuideGenerationError(String),

    #[error("Service not initialized: {0}")]
    ServiceNotInitialized(String),
}

pub type Result<T> = std::result::Result<T, RecorderError>;

impl From<std::io::Error> for RecorderError {
    fn from(err: std::io::Error) -> Self {
        RecorderError::IoError(err.to_string())
    }
}

impl From<serde_json::Error> for RecorderError {
    fn from(err: serde_json::Error) -> Self {
        RecorderError::SerializationError(err.to_string())
    }
}
