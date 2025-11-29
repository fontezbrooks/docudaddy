use crate::services::{ RecorderError, Result };
use cpal::traits::{ DeviceTrait, HostTrait, StreamTrait };
use crossbeam_channel::{ bounded, Receiver, Sender };
use parking_lot::Mutex;
use serde::{ Deserialize, Serialize };
use std::path::PathBuf;
use std::sync::atomic::{ AtomicBool, Ordering };
use std::sync::Arc;
use std::thread::{ self, JoinHandle };
use whisper_rs::{ FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters };

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptSegment {
    pub timestamp: u64,
    pub text: String,
    pub confidence: Option<f32>,
    pub is_final: bool,
}

impl TranscriptSegment {
    pub fn new(timestamp: u64, text: String, is_final: bool) -> Self {
        Self {
            timestamp,
            text,
            confidence: None,
            is_final,
        }
    }
}

pub struct TranscriptionService {
    model_path: PathBuf,
    transcript: Arc<Mutex<Vec<TranscriptSegment>>>,
    is_transcribing: Arc<AtomicBool>,
    audio_sender: Arc<Mutex<Option<Sender<Vec<f32>>>>>,
    transcription_handle: Arc<Mutex<Option<JoinHandle<()>>>>,
    audio_handle: Arc<Mutex<Option<JoinHandle<()>>>>,
    word_count: Arc<Mutex<usize>>,
    start_time: Arc<Mutex<Option<chrono::DateTime<chrono::Utc>>>>,
}

impl TranscriptionService {
    pub fn new(model_path: PathBuf) -> Result<Self> {
        if !model_path.exists() {
            return Err(
                RecorderError::WhisperModelNotFound(model_path.to_string_lossy().to_string())
            );
        }

        Ok(Self {
            model_path,
            transcript: Arc::new(Mutex::new(Vec::new())),
            is_transcribing: Arc::new(AtomicBool::new(false)),
            audio_sender: Arc::new(Mutex::new(None)),
            transcription_handle: Arc::new(Mutex::new(None)),
            audio_handle: Arc::new(Mutex::new(None)),
            word_count: Arc::new(Mutex::new(0)),
            start_time: Arc::new(Mutex::new(None)),
        })
    }

    pub fn start_transcription(&self) -> Result<()> {
        if self.is_transcribing.load(Ordering::SeqCst) {
            return Ok(()); // Already running
        }

        self.is_transcribing.store(true, Ordering::SeqCst);
        self.transcript.lock().clear();
        *self.word_count.lock() = 0;

        // Record the start time for relative timestamps
        let session_start = chrono::Utc::now();
        *self.start_time.lock() = Some(session_start);

        // Create audio channel with bounded buffer
        let (audio_tx, audio_rx): (Sender<Vec<f32>>, Receiver<Vec<f32>>) = bounded(100);
        *self.audio_sender.lock() = Some(audio_tx.clone());

        // Start transcription processing thread
        let model_path = self.model_path.clone();
        let transcript = self.transcript.clone();
        let is_transcribing = self.is_transcribing.clone();
        let word_count = self.word_count.clone();
        let start_time = self.start_time.clone();

        let transcription_handle = thread::spawn(move || {
            // Initialize Whisper context
            let ctx = match
                WhisperContext::new_with_params(
                    model_path.to_str().unwrap_or(""),
                    WhisperContextParameters::default()
                )
            {
                Ok(ctx) => ctx,
                Err(e) => {
                    log::error!("Failed to initialize Whisper: {:?}", e);
                    return;
                }
            };

            let mut audio_buffer: Vec<f32> = Vec::new();
            let sample_rate = 16000;
            let chunk_duration_seconds = 3; // Process every 3 seconds
            let samples_per_chunk = sample_rate * chunk_duration_seconds;

            while is_transcribing.load(Ordering::SeqCst) {
                // Collect audio samples
                match audio_rx.recv_timeout(std::time::Duration::from_millis(100)) {
                    Ok(samples) => {
                        audio_buffer.extend(samples);
                    }
                    Err(crossbeam_channel::RecvTimeoutError::Timeout) => {
                        // Check if we have enough samples to process
                    }
                    Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                        break;
                    }
                }

                // Process when we have enough audio
                if audio_buffer.len() >= samples_per_chunk {
                    let samples_to_process: Vec<f32> = audio_buffer
                        .drain(..samples_per_chunk)
                        .collect();

                    // Create Whisper state and process
                    let mut state = match ctx.create_state() {
                        Ok(s) => s,
                        Err(e) => {
                            log::error!("Failed to create Whisper state: {:?}", e);
                            continue;
                        }
                    };

                    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
                    params.set_language(Some("en"));
                    params.set_print_special(false);
                    params.set_print_realtime(false);
                    params.set_single_segment(true);
                    params.set_no_context(true);

                    if let Err(e) = state.full(params, &samples_to_process) {
                        log::error!("Transcription error: {:?}", e);
                        continue;
                    }

                    // Extract transcribed text
                    let num_segments = state.full_n_segments().unwrap_or(0);
                    for i in 0..num_segments {
                        if let Ok(segment_text) = state.full_get_segment_text(i) {
                            let text = segment_text.trim().to_string();
                            if !text.is_empty() {
                                // Calculate relative timestamp from session start
                                let timestamp = if let Some(start) = *start_time.lock() {
                                    (chrono::Utc::now() - start).num_milliseconds() as u64
                                } else {
                                    0
                                };
                                let segment = TranscriptSegment::new(timestamp, text.clone(), true);

                                // Update word count
                                let words = text.split_whitespace().count();
                                *word_count.lock() += words;

                                transcript.lock().push(segment);
                                log::info!("Transcribed: {}", text);
                            }
                        }
                    }
                }
            }

            // Process remaining audio
            if !audio_buffer.is_empty() && audio_buffer.len() > 1600 {
                // Minimum ~0.1 seconds
                let mut state = match ctx.create_state() {
                    Ok(s) => s,
                    Err(_) => {
                        return;
                    }
                };

                let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
                params.set_language(Some("en"));
                params.set_single_segment(true);

                if state.full(params, &audio_buffer).is_ok() {
                    let num_segments = state.full_n_segments().unwrap_or(0);
                    for i in 0..num_segments {
                        if let Ok(segment_text) = state.full_get_segment_text(i) {
                            let text = segment_text.trim().to_string();
                            if !text.is_empty() {
                                // Calculate relative timestamp from session start
                                let timestamp = if let Some(start) = *start_time.lock() {
                                    (chrono::Utc::now() - start).num_milliseconds() as u64
                                } else {
                                    0
                                };
                                let segment = TranscriptSegment::new(timestamp, text.clone(), true);
                                let words = text.split_whitespace().count();
                                *word_count.lock() += words;
                                transcript.lock().push(segment);
                            }
                        }
                    }
                }
            }
        });

        *self.transcription_handle.lock() = Some(transcription_handle);

        // Start audio capture thread
        let audio_sender = self.audio_sender.clone();
        let is_transcribing_audio = self.is_transcribing.clone();

        let audio_handle = thread::spawn(move || {
            let host = cpal::default_host();
            let device = match host.default_input_device() {
                Some(d) => d,
                None => {
                    log::error!("No input device found");
                    return;
                }
            };

            // Get the device's default/supported config
            let supported_config = match device.default_input_config() {
                Ok(config) => config,
                Err(e) => {
                    log::error!("Failed to get default input config: {:?}", e);
                    return;
                }
            };

            let device_sample_rate = supported_config.sample_rate().0;
            let device_channels = supported_config.channels();
            log::info!(
                "Audio device: {} Hz, {} channels",
                device_sample_rate,
                device_channels
            );

            // Use the device's native sample rate
            let config = cpal::StreamConfig {
                channels: device_channels,
                sample_rate: cpal::SampleRate(device_sample_rate),
                buffer_size: cpal::BufferSize::Default,
            };

            // Calculate resampling ratio (Whisper needs 16kHz mono)
            let resample_ratio = 16000.0 / (device_sample_rate as f64);
            let channels = device_channels as usize;

            let sender = audio_sender.clone();
            let stream = match
                device.build_input_stream(
                    &config,
                    move |data: &[f32], _: &cpal::InputCallbackInfo| {
                        // Convert to mono if stereo and resample to 16kHz
                        let mono_samples: Vec<f32> = if channels > 1 {
                            // Average channels to get mono
                            data.chunks(channels)
                                .map(|frame| frame.iter().sum::<f32>() / (channels as f32))
                                .collect()
                        } else {
                            data.to_vec()
                        };

                        // Simple linear resampling to 16kHz
                        let resampled: Vec<f32> = if (resample_ratio - 1.0).abs() > 0.01 {
                            let output_len = ((mono_samples.len() as f64) *
                                resample_ratio) as usize;
                            let mut resampled = Vec::with_capacity(output_len);
                            for i in 0..output_len {
                                let src_idx = (i as f64) / resample_ratio;
                                let idx = src_idx as usize;
                                let frac = src_idx - (idx as f64);

                                if idx + 1 < mono_samples.len() {
                                    // Linear interpolation
                                    let sample =
                                        mono_samples[idx] * (1.0 - (frac as f32)) +
                                        mono_samples[idx + 1] * (frac as f32);
                                    resampled.push(sample);
                                } else if idx < mono_samples.len() {
                                    resampled.push(mono_samples[idx]);
                                }
                            }
                            resampled
                        } else {
                            mono_samples
                        };

                        if let Some(tx) = sender.lock().as_ref() {
                            let _ = tx.send(resampled);
                        }
                    },
                    move |err| {
                        log::error!("Audio stream error: {:?}", err);
                    },
                    None
                )
            {
                Ok(s) => s,
                Err(e) => {
                    log::error!("Failed to build audio stream: {:?}", e);
                    return;
                }
            };

            if let Err(e) = stream.play() {
                log::error!("Failed to start audio stream: {:?}", e);
                return;
            }

            log::info!(
                "Audio capture started (resampling from {}Hz to 16000Hz)",
                device_sample_rate
            );

            // Keep stream alive while transcribing
            while is_transcribing_audio.load(Ordering::SeqCst) {
                thread::sleep(std::time::Duration::from_millis(100));
            }

            drop(stream);
        });

        *self.audio_handle.lock() = Some(audio_handle);

        log::info!("Transcription started");
        Ok(())
    }

    pub fn stop_transcription(&self) -> Result<()> {
        if !self.is_transcribing.load(Ordering::SeqCst) {
            return Ok(());
        }

        self.is_transcribing.store(false, Ordering::SeqCst);

        // Close audio channel
        *self.audio_sender.lock() = None;

        // Wait for threads to finish
        if let Some(handle) = self.audio_handle.lock().take() {
            let _ = handle.join();
        }

        if let Some(handle) = self.transcription_handle.lock().take() {
            let _ = handle.join();
        }

        log::info!("Transcription stopped");
        Ok(())
    }

    pub fn get_transcript(&self) -> Vec<TranscriptSegment> {
        self.transcript.lock().clone()
    }

    pub fn get_transcript_text(&self) -> String {
        self.transcript
            .lock()
            .iter()
            .map(|s| s.text.clone())
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn get_word_count(&self) -> usize {
        *self.word_count.lock()
    }

    pub fn is_transcribing(&self) -> bool {
        self.is_transcribing.load(Ordering::SeqCst)
    }

    pub fn clear_transcript(&self) {
        self.transcript.lock().clear();
        *self.word_count.lock() = 0;
    }
}
