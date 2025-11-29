import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { WidgetShell, GuideNameModal } from "./components";
import { useRecording } from "./hooks/useRecording";
import "./App.css";

function App() {
  const [isModalOpen, setIsModalOpen] = useState(false);
  const [showDirectoryButton, setShowDirectoryButton] = useState(false);
  const [isHovering, setIsHovering] = useState(false);

  const {
    isRecording,
    stats,
    startRecording,
    stopRecording,
    generateGuide,
    exportGuide,
  } = useRecording();

  // Enable/disable hover detection for screenshot capture
  useEffect(() => {
    // Notify backend about hover state to disable screenshot capture
    if (isHovering && isRecording) {
      // When hovering over UI during recording, disable click capture
      invoke("input_listener_pause").catch((err) =>
        console.warn("Failed to pause input listener:", err)
      );
    } else if (!isHovering && isRecording) {
      // When not hovering, re-enable click capture
      invoke("input_listener_resume").catch((err) =>
        console.warn("Failed to resume input listener:", err)
      );
    }
  }, [isHovering, isRecording]);

  // Set always-on-top when recording starts/stops
  useEffect(() => {
    const window = getCurrentWindow();
    window.setAlwaysOnTop(isRecording).catch((err) =>
      console.error("Failed to set always-on-top:", err)
    );
  }, [isRecording]);

  const handleStartRecording = () => {
    setIsModalOpen(true);
  };

  const handleModalSubmit = async (title: string) => {
    setIsModalOpen(false);
    setShowDirectoryButton(false);
    try {
      await startRecording(title);
    } catch (err) {
      console.error("Failed to start recording:", err);
    }
  };

  const handleModalCancel = () => {
    setIsModalOpen(false);
  };

  const handleStopRecording = async () => {
    try {
      await stopRecording();

      // Generate and auto-export guide
      const guide = await generateGuide();

      if (guide) {
        // Auto-export to screenshots directory with markdown extension
        const timestamp = new Date().toISOString().replace(/[:.]/g, "-");
        const filename = `guide-${timestamp}.md`;

        // Get screenshots directory path from backend
        const screenshotsDir = await invoke<string>("get_screenshots_dir");
        const exportPath = `${screenshotsDir}/${filename}`;

        await exportGuide(guide, exportPath);
        console.log(`Guide auto-exported to: ${exportPath}`);

        // Show directory button
        setShowDirectoryButton(true);
      }
    } catch (err) {
      console.error("Failed to stop recording or export guide:", err);
    }
  };

  const handleOpenSettings = () => {
    // TODO: Implement settings panel
    console.log("Settings clicked - to be implemented");
  };

  const handleOpenDirectory = async () => {
    try {
      // Open the screenshots directory
      await invoke("open_screenshots_directory");
    } catch (err) {
      console.error("Failed to open directory:", err);
    }
  };

  return (
    <div
      className="app-widget"
      onMouseEnter={() => setIsHovering(true)}
      onMouseLeave={() => setIsHovering(false)}
    >
      <WidgetShell
        isRecording={isRecording}
        screenshotCount={stats.screenshot_count}
        onStartRecording={handleStartRecording}
        onStopRecording={handleStopRecording}
        onOpenSettings={handleOpenSettings}
        onOpenDirectory={handleOpenDirectory}
        showDirectoryButton={showDirectoryButton}
      />

      <GuideNameModal
        isOpen={isModalOpen}
        onSubmit={handleModalSubmit}
        onCancel={handleModalCancel}
      />
    </div>
  );
}

export default App;
