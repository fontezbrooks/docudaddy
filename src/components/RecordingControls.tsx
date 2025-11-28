interface RecordingControlsProps {
    onStop: () => Promise<void>;
    onCaptureStep: () => Promise<void>;
    isRecording: boolean;
    title: string;
    hasAutoCapture?: boolean;
}

export function RecordingControls({
    onStop,
    onCaptureStep,
    isRecording,
    title,
    hasAutoCapture = false,
}: RecordingControlsProps) {
    const handleStop = async () => {
        try {
            await onStop();
        } catch (err) {
            console.error("Failed to stop recording:", err);
        }
    };

    const handleCaptureStep = async () => {
        try {
            await onCaptureStep();
        } catch (err) {
            console.error("Failed to capture step:", err);
        }
    };

    if (!isRecording) return null;

    return (
        <div className="recording-controls">
            <div className="controls-header">
                <div className="recording-badge">
                    <span className="pulse red"></span>
                    Recording: {title}
                </div>
                {hasAutoCapture && (
                    <div className="auto-capture-badge">
                        <span className="pulse green"></span>
                        Auto-Capture Active
                    </div>
                )}
            </div>

            <div className="controls-actions">
                {!hasAutoCapture && (
                    <button
                        className="btn-capture"
                        onClick={handleCaptureStep}
                        title="Capture current screen as a step"
                    >
                        📸 Capture Step
                    </button>
                )}

                <button
                    className="btn-stop"
                    onClick={handleStop}
                    title="Stop recording"
                >
                    ⏹️ Stop Recording
                </button>
            </div>

            <p className="controls-hint">
                {hasAutoCapture ? (
                    <>
                        ✨ <strong>Auto-capture is active!</strong> Screenshots are being captured automatically
                        whenever you click anywhere on screen. Just perform your workflow naturally.
                    </>
                ) : (
                    <>
                        💡 Click "Capture Step" to record each action in your guide.
                        Each capture takes a screenshot and logs the step.
                    </>
                )}
            </p>
        </div>
    );
}
