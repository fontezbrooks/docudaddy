interface TranscriptPreviewProps {
  transcriptText: string;
  isRecording: boolean;
}

export function TranscriptPreview({ transcriptText, isRecording }: TranscriptPreviewProps) {
  return (
    <div className="transcript-preview">
      <div className="transcript-header">
        <h3>
          <span className="header-icon">📝</span>
          Live Transcript
        </h3>
        {isRecording && (
          <span className="recording-indicator">
            <span className="pulse"></span>
            Recording
          </span>
        )}
      </div>

      <div className="transcript-content">
        {transcriptText ? (
          <p>{transcriptText}</p>
        ) : (
          <p className="placeholder">
            {isRecording
              ? 'Start speaking to see your transcript here...'
              : 'No transcript available'}
          </p>
        )}
      </div>
    </div>
  );
}
