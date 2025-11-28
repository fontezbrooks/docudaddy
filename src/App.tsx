import { useState } from 'react';
import {
    RecordingPanel,
    RecordingControls,
    StatsDisplay,
    TranscriptPreview,
    GuidePreview,
} from './components';
import { useRecording } from './hooks/useRecording';
import { useTranscript } from './hooks/useTranscript';
import type { AppState } from './types';
import './App.css';

function App() {
    const [appState, setAppState] = useState<AppState>('setup');

    const {
        isRecording,
        session,
        stats,
        error,
        generatedGuide,
        hasAccessibilityPermission,
        isInputListenerRunning,
        startRecording,
        stopRecording,
        captureClickWithScreenshot,
        generateGuide,
        exportGuide,
        clearError,
        clearGuide,
    } = useRecording();

    const { transcriptText } = useTranscript(isRecording);

    const handleStartRecording = async (title: string, description?: string) => {
        try {
            await startRecording(title, description);
            setAppState('recording');
        } catch (err) {
            console.error('Failed to start recording:', err);
        }
    };

    const handleStopRecording = async () => {
        try {
            await stopRecording();
            // Generate guide automatically
            await generateGuide();
            setAppState('preview');
        } catch (err) {
            console.error('Failed to stop recording:', err);
            setAppState('setup');
        }
    };

    // Capture a step: registers click position and takes screenshot
    const handleCaptureStep = async () => {
        // Use screen center as default click position (user would click "Capture Step" button)
        // In a real scenario, this would be triggered by actual mouse clicks outside the app
        const screenWidth = window.screen.width;
        const screenHeight = window.screen.height;
        const x = Math.floor(screenWidth / 2);
        const y = Math.floor(screenHeight / 2);

        await captureClickWithScreenshot(x, y, 'left');
    };

    const handleExportGuide = async (filepath: string) => {
        if (!generatedGuide) return;
        try {
            await exportGuide(generatedGuide, filepath);
        } catch (err) {
            console.error('Failed to export guide:', err);
        }
    };

    const handleClosePreview = () => {
        clearGuide();
        setAppState('setup');
    };

    const handleNewRecording = () => {
        clearGuide();
        clearError();
        setAppState('setup');
    };

    return (
        <div className="app">
            <header className="app-header">
                <div className="header-content">
                    <h1>
                        <span className="logo">📚</span>
                        DocuDaddy
                    </h1>
                    <p className="tagline">Automated How-To Guide Creator</p>
                </div>
                {appState !== 'setup' && (
                    <button className="btn-new" onClick={handleNewRecording}>
                        + New Recording
                    </button>
                )}
            </header>

            <main className="app-main">
                {error && (
                    <div className="error-banner" onClick={clearError}>
                        <span className="error-icon">⚠️</span>
                        <span className="error-message">{error}</span>
                        <span className="error-dismiss">✕</span>
                    </div>
                )}

                {appState === 'setup' && (
                    <RecordingPanel
                        onStart={handleStartRecording}
                        isDisabled={isRecording}
                    />
                )}

                {appState === 'recording' && (
                    <div className="recording-view">
                        <RecordingControls
                            onStop={handleStopRecording}
                            onCaptureStep={handleCaptureStep}
                            isRecording={isRecording}
                            title={session?.title || 'Recording'}
                            hasAutoCapture={hasAccessibilityPermission && isInputListenerRunning}
                        />

                        <StatsDisplay stats={stats} />

                        <TranscriptPreview
                            transcriptText={transcriptText}
                            isRecording={isRecording}
                        />
                    </div>
                )}

                {appState === 'preview' && generatedGuide && (
                    <GuidePreview
                        content={generatedGuide}
                        onExport={handleExportGuide}
                        onClose={handleClosePreview}
                    />
                )}
            </main>

            <footer className="app-footer">
                <p>DocuDaddy v0.1.0 • Built with Tauri + React</p>
            </footer>
        </div>
    );
}

export default App;
