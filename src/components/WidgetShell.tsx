import { useState } from "react";
import { Mic, Settings, FolderOpen } from "lucide-react";
import "./WidgetShell.css";

interface WidgetShellProps {
  isRecording: boolean;
  screenshotCount: number;
  onStartRecording: () => void;
  onStopRecording: () => void;
  onOpenSettings: () => void;
  onOpenDirectory: () => void;
  showDirectoryButton: boolean;
}

export function WidgetShell({
  isRecording,
  screenshotCount,
  onStartRecording,
  onStopRecording,
  onOpenSettings,
  onOpenDirectory,
  showDirectoryButton,
}: WidgetShellProps) {
  const [isHovered, setIsHovered] = useState(false);

  const handleRecordClick = () => {
    if (isRecording) {
      onStopRecording();
    } else {
      onStartRecording();
    }
  };

  return (
    <div
      className="widget-shell"
      onMouseEnter={() => setIsHovered(true)}
      onMouseLeave={() => setIsHovered(false)}
      data-hovered={isHovered}
    >
      <div className="widget-content">
        {/* Record Button / Waveform Container */}
        <div className="record-container">
          {!isRecording ? (
            <button
              className="record-button"
              onClick={handleRecordClick}
              aria-label="Start Recording"
            >
              <Mic size={32} strokeWidth={2} />
            </button>
          ) : (
            <div className="waveform-container" onClick={handleRecordClick}>
              {/* Waveform will be rendered here */}
              <div className="waveform-placeholder">
                <div className="wave-bar" style={{ animationDelay: "0s" }} />
                <div className="wave-bar" style={{ animationDelay: "0.1s" }} />
                <div className="wave-bar" style={{ animationDelay: "0.2s" }} />
                <div className="wave-bar" style={{ animationDelay: "0.3s" }} />
                <div className="wave-bar" style={{ animationDelay: "0.4s" }} />
                <div className="wave-bar" style={{ animationDelay: "0.3s" }} />
                <div className="wave-bar" style={{ animationDelay: "0.2s" }} />
                <div className="wave-bar" style={{ animationDelay: "0.1s" }} />
              </div>
            </div>
          )}

          {/* Screenshot Counter Badge */}
          {isRecording && screenshotCount > 0 && (
            <div className="screenshot-badge">
              <span className="badge-count">{screenshotCount}</span>
            </div>
          )}
        </div>

        {/* Settings Button */}
        <button
          className="settings-button"
          onClick={onOpenSettings}
          aria-label="Settings"
        >
          <Settings size={20} strokeWidth={2} />
        </button>

        {/* Directory Button (shown after recording stops) */}
        {showDirectoryButton && (
          <button
            className="directory-button"
            onClick={onOpenDirectory}
            aria-label="Open Directory"
          >
            <FolderOpen size={20} strokeWidth={2} />
          </button>
        )}
      </div>
    </div>
  );
}
