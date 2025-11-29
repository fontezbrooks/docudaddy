use crate::services::{ RecorderError, Result };
use chrono::{ DateTime, Utc };
use parking_lot::Mutex;
use serde::{ Deserialize, Serialize };
use std::sync::atomic::{ AtomicBool, Ordering };
use std::sync::Arc;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ClickButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClickEvent {
    pub id: String,
    pub timestamp: u64,
    pub x: i32,
    pub y: i32,
    pub button: ClickButton,
    pub screenshot_path: Option<String>,
}

impl ClickEvent {
    pub fn new(timestamp: u64, x: f64, y: f64, button: ClickButton) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp,
            x: x as i32,
            y: y as i32,
            button,
            screenshot_path: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordingSession {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub clicks: Vec<ClickEvent>,
    pub is_active: bool,
}

impl RecordingSession {
    pub fn new(title: String, description: Option<String>) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            description,
            start_time: Utc::now(),
            end_time: None,
            clicks: Vec::new(),
            is_active: true,
        }
    }

    pub fn duration_ms(&self) -> u64 {
        let end = self.end_time.unwrap_or_else(Utc::now);
        (end - self.start_time).num_milliseconds() as u64
    }

    pub fn click_count(&self) -> usize {
        self.clicks.len()
    }
}

/// RecordingService manages session state and click tracking.
///
/// Note: Global input detection via rdev is problematic on macOS due to
/// thread/runloop requirements. Instead, we use a polling approach where
/// clicks are added manually via Tauri commands triggered from the frontend
/// or via native macOS event taps that would need to be configured separately.
///
/// For MVP, we rely on manual click registration and screenshot capture.
pub struct RecordingService {
    session: Arc<Mutex<Option<RecordingSession>>>,
    is_recording: Arc<AtomicBool>,
    click_sender: Arc<Mutex<Option<crossbeam_channel::Sender<ClickEvent>>>>,
}

impl RecordingService {
    pub fn new() -> Self {
        Self {
            session: Arc::new(Mutex::new(None)),
            is_recording: Arc::new(AtomicBool::new(false)),
            click_sender: Arc::new(Mutex::new(None)),
        }
    }

    pub fn start(&self, title: String, description: Option<String>) -> Result<RecordingSession> {
        if self.is_recording.load(Ordering::SeqCst) {
            return Err(RecorderError::RecordingAlreadyActive);
        }

        let session = RecordingSession::new(title, description);
        let session_clone = session.clone();

        {
            let mut session_guard = self.session.lock();
            *session_guard = Some(session);
        }

        self.is_recording.store(true, Ordering::SeqCst);

        // Create channel for click events (for internal use)
        let (tx, rx) = crossbeam_channel::unbounded::<ClickEvent>();
        {
            let mut sender = self.click_sender.lock();
            *sender = Some(tx);
        }

        // Start background thread to process click events from channel
        let session_arc = self.session.clone();
        let is_recording = self.is_recording.clone();
        std::thread::spawn(move || {
            while is_recording.load(Ordering::SeqCst) {
                match rx.recv_timeout(std::time::Duration::from_millis(100)) {
                    Ok(click) => {
                        let mut session_guard = session_arc.lock();
                        if let Some(ref mut session) = *session_guard {
                            session.clicks.push(click);
                        }
                    }
                    Err(crossbeam_channel::RecvTimeoutError::Timeout) => {
                        continue;
                    }
                    Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                        break;
                    }
                }
            }
        });

        log::info!("Recording started: {}", session_clone.title);
        Ok(session_clone)
    }

    pub fn stop(&self) -> Result<RecordingSession> {
        if !self.is_recording.load(Ordering::SeqCst) {
            return Err(RecorderError::RecordingNotActive);
        }

        self.is_recording.store(false, Ordering::SeqCst);

        // Drop the sender to close the channel
        {
            let mut sender = self.click_sender.lock();
            *sender = None;
        }

        // Give the processor thread time to finish
        std::thread::sleep(std::time::Duration::from_millis(150));

        // Get and finalize the session
        let mut session_guard = self.session.lock();
        if let Some(ref mut session) = *session_guard {
            session.end_time = Some(Utc::now());
            session.is_active = false;
            log::info!(
                "Recording stopped: {} clicks captured",
                session.clicks.len()
            );
            Ok(session.clone())
        } else {
            Err(RecorderError::RecordingNotActive)
        }
    }

    pub fn is_recording(&self) -> bool {
        self.is_recording.load(Ordering::SeqCst)
    }

    pub fn get_session(&self) -> Option<RecordingSession> {
        self.session.lock().clone()
    }

    /// Add a click event with position - this is the primary way to register clicks
    pub fn add_click_with_position(
        &self,
        x: i32,
        y: i32,
        button: ClickButton
    ) -> Result<ClickEvent> {
        if !self.is_recording.load(Ordering::SeqCst) {
            return Err(RecorderError::RecordingNotActive);
        }

        let session_guard = self.session.lock();
        if let Some(ref session) = *session_guard {
            let timestamp = (Utc::now() - session.start_time).num_milliseconds() as u64;
            let click = ClickEvent::new(timestamp, x as f64, y as f64, button);

            if let Some(sender) = self.click_sender.lock().as_ref() {
                let _ = sender.send(click.clone());
            }

            log::debug!("Click added at ({}, {})", x, y);
            Ok(click)
        } else {
            Err(RecorderError::RecordingNotActive)
        }
    }

    pub fn get_elapsed_time(&self) -> u64 {
        let session_guard = self.session.lock();
        if let Some(ref session) = *session_guard {
            session.duration_ms()
        } else {
            0
        }
    }

    pub fn get_click_count(&self) -> usize {
        let session_guard = self.session.lock();
        if let Some(ref session) = *session_guard {
            session.click_count()
        } else {
            0
        }
    }

    pub fn attach_screenshot_to_last_click(&self, screenshot_path: String) -> Result<()> {
        let mut session_guard = self.session.lock();
        if let Some(ref mut session) = *session_guard {
            if let Some(last_click) = session.clicks.last_mut() {
                last_click.screenshot_path = Some(screenshot_path);
                log::debug!("Screenshot attached to click {}", last_click.id);
            }
            Ok(())
        } else {
            Err(RecorderError::RecordingNotActive)
        }
    }
}

impl Default for RecordingService {
    fn default() -> Self {
        Self::new()
    }
}
