// Types matching Rust backend structures

export interface ClickEvent {
  id: string;
  timestamp: number;
  x: number;
  y: number;
  button: 'Left' | 'Right' | 'Middle';
  screenshot_path: string | null;
}

export interface RecordingSession {
  id: string;
  title: string;
  description: string | null;
  start_time: string;
  end_time: string | null;
  clicks: ClickEvent[];
  is_active: boolean;
}

export interface TranscriptSegment {
  timestamp: number;
  text: string;
  confidence: number | null;
  is_final: boolean;
}

export interface SessionData {
  title: string;
  description: string | null;
  session: RecordingSession;
  transcripts: TranscriptSegment[];
}

export interface SessionStats {
  is_recording: boolean;
  elapsed_time_ms: number;
  click_count: number;
  word_count: number;
  screenshot_count: number;
  is_transcribing: boolean;
}

export interface GuideStep {
  number: number;
  title: string;
  description: string;
  screenshot: string | null;
  click_coordinates: [number, number] | null;
  duration_ms: number;
  timestamp: number;
}

export type AppState = 'setup' | 'recording' | 'preview';
