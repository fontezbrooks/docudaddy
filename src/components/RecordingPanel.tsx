import { useState, FormEvent, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';

interface RecordingPanelProps {
  onStart: (title: string, description?: string) => Promise<void>;
  isDisabled?: boolean;
}

interface PermissionStatus {
  accessibility: boolean;
  microphone: boolean;
  screenRecording: boolean;
}

export function RecordingPanel({ onStart, isDisabled }: RecordingPanelProps) {
  const [title, setTitle] = useState('');
  const [description, setDescription] = useState('');
  const [isStarting, setIsStarting] = useState(false);
  const [permissions, setPermissions] = useState<PermissionStatus>({
    accessibility: false,
    microphone: false,
    screenRecording: true, // Assume true - will fail gracefully if not granted
  });
  const [isCheckingPermissions, setIsCheckingPermissions] = useState(true);

  // Check permissions on mount and periodically
  useEffect(() => {
    const checkPermissions = async () => {
      try {
        const [accessibility, microphone] = await Promise.all([
          invoke<boolean>('check_accessibility_permission'),
          invoke<boolean>('check_microphone_permission'),
        ]);
        setPermissions({
          accessibility,
          microphone,
          screenRecording: true,
        });
      } catch (err) {
        console.error('Failed to check permissions:', err);
      } finally {
        setIsCheckingPermissions(false);
      }
    };

    checkPermissions();

    // Re-check permissions every 2 seconds in case user granted them
    const interval = setInterval(checkPermissions, 2000);
    return () => clearInterval(interval);
  }, []);

  const handleRequestAccessibility = async () => {
    try {
      await invoke('prompt_accessibility_permission');
    } catch (err) {
      console.error('Failed to prompt accessibility permission:', err);
    }
  };

  const handleRequestMicrophone = async () => {
    try {
      await invoke('prompt_microphone_permission');
    } catch (err) {
      console.error('Failed to prompt microphone permission:', err);
    }
  };

  const handleRequestScreenRecording = async () => {
    try {
      await invoke('prompt_screen_recording_permission');
    } catch (err) {
      console.error('Failed to prompt screen recording permission:', err);
    }
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!title.trim() || isDisabled) return;

    setIsStarting(true);
    try {
      await onStart(title.trim(), description.trim() || undefined);
    } finally {
      setIsStarting(false);
    }
  };

  const allPermissionsGranted = permissions.accessibility && permissions.microphone;

  return (
    <div className="recording-panel">
      <h2>New Recording</h2>
      <p className="help-text">
        Start a new recording session to capture your workflow.
        Click anywhere on screen, speak your instructions, and
        DocuDaddy will create a professional guide for you.
      </p>

      {/* Permission Status Section */}
      <div className="permissions-section">
        <h4>Required Permissions</h4>
        {isCheckingPermissions ? (
          <p className="checking-permissions">Checking permissions...</p>
        ) : (
          <div className="permission-list">
            <div className={`permission-item ${permissions.accessibility ? 'granted' : 'required'}`}>
              <span className="permission-icon">{permissions.accessibility ? '✅' : '⚠️'}</span>
              <span className="permission-name">Accessibility</span>
              <span className="permission-desc">(for detecting clicks)</span>
              {!permissions.accessibility && (
                <button
                  type="button"
                  className="btn-permission"
                  onClick={handleRequestAccessibility}
                >
                  Grant Access
                </button>
              )}
            </div>

            <div className={`permission-item ${permissions.microphone ? 'granted' : 'required'}`}>
              <span className="permission-icon">{permissions.microphone ? '✅' : '⚠️'}</span>
              <span className="permission-name">Microphone</span>
              <span className="permission-desc">(for transcription)</span>
              {!permissions.microphone && (
                <button
                  type="button"
                  className="btn-permission"
                  onClick={handleRequestMicrophone}
                >
                  Grant Access
                </button>
              )}
            </div>

            <div className={`permission-item ${permissions.screenRecording ? 'granted' : 'required'}`}>
              <span className="permission-icon">{permissions.screenRecording ? '✅' : '⚠️'}</span>
              <span className="permission-name">Screen Recording</span>
              <span className="permission-desc">(for screenshots)</span>
              {!permissions.screenRecording && (
                <button
                  type="button"
                  className="btn-permission"
                  onClick={handleRequestScreenRecording}
                >
                  Grant Access
                </button>
              )}
            </div>
          </div>
        )}

        {!allPermissionsGranted && !isCheckingPermissions && (
          <p className="permission-warning">
            Please grant all permissions above for the best experience.
            Without accessibility permission, you'll need to manually capture steps.
          </p>
        )}
      </div>

      <form onSubmit={handleSubmit}>
        <div className="form-group">
          <label htmlFor="title">Guide Title *</label>
          <input
            id="title"
            type="text"
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="e.g., How to Set Up Email Filters"
            required
            disabled={isDisabled || isStarting}
          />
        </div>

        <div className="form-group">
          <label htmlFor="description">Description (optional)</label>
          <textarea
            id="description"
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder="Brief description of what this guide covers..."
            rows={3}
            disabled={isDisabled || isStarting}
          />
        </div>

        <button
          type="submit"
          className="btn-primary btn-large"
          disabled={!title.trim() || isDisabled || isStarting}
        >
          {isStarting ? 'Starting...' : '🎬 Start Recording'}
        </button>

        {!allPermissionsGranted && !isCheckingPermissions && (
          <p className="btn-note">
            Recording will work, but click detection may require manual capture.
          </p>
        )}
      </form>

      <div className="tips">
        <h4>Tips for great guides:</h4>
        <ul>
          <li>Speak clearly as you perform each action</li>
          <li>Click deliberately where you want to highlight</li>
          <li>Pause briefly between steps</li>
          <li>Keep recordings under 30 minutes for best results</li>
        </ul>
      </div>
    </div>
  );
}
