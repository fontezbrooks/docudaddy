pub mod error;
pub mod input_listener;
pub mod recording;
pub mod screenshot;
pub mod transcription;
pub mod guide_generator;

pub use error::{RecorderError, Result};
pub use input_listener::InputListener;
pub use recording::{RecordingService, RecordingSession, ClickEvent, ClickButton};
pub use screenshot::{ScreenshotService, Region};
pub use transcription::{TranscriptionService, TranscriptSegment};
pub use guide_generator::{GuideGenerator, SessionData, GuideStep};
