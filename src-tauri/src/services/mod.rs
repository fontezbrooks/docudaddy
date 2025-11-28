pub mod error;
pub mod guide_generator;
pub mod input_listener;
pub mod recording;
pub mod screenshot;
pub mod transcription;

pub use error::{RecorderError, Result};
pub use guide_generator::{GuideGenerator, GuideStep, SessionData};
pub use input_listener::InputListener;
pub use recording::{ClickButton, ClickEvent, RecordingService, RecordingSession};
pub use screenshot::{Region, ScreenshotService};
pub use transcription::{TranscriptSegment, TranscriptionService};
