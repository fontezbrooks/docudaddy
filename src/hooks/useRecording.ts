import { useState, useCallback, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import type { RecordingSession, SessionStats, SessionData } from "../types";

interface UseRecordingState {
    isRecording: boolean;
    session: RecordingSession | null;
    stats: SessionStats;
    error: string | null;
    generatedGuide: string | null;
    hasAccessibilityPermission: boolean;
    isInputListenerRunning: boolean;
}

interface GlobalClickPayload {
    x: number;
    y: number;
    button: string;
}

const initialStats: SessionStats = {
    is_recording: false,
    elapsed_time_ms: 0,
    click_count: 0,
    word_count: 0,
    screenshot_count: 0,
    is_transcribing: false,
};

export function useRecording() {
    const [state, setState] = useState<UseRecordingState>({
        isRecording: false,
        session: null,
        stats: initialStats,
        error: null,
        generatedGuide: null,
        hasAccessibilityPermission: false,
        isInputListenerRunning: false,
    });

    const statsIntervalRef = useRef<number | null>(null);
    const globalClickUnlistenRef = useRef<UnlistenFn | null>(null);
    const isProcessingClickRef = useRef<boolean>(false);

    // Check accessibility permission on mount
    useEffect(() => {
        const checkPermission = async () => {
            try {
                const hasPermission = await invoke<boolean>("check_accessibility_permission");
                setState((s) => ({ ...s, hasAccessibilityPermission: hasPermission }));
            } catch (err) {
                console.error("Failed to check accessibility permission:", err);
            }
        };
        checkPermission();
    }, []);

    // Handle global click events - capture screenshot automatically
    const handleGlobalClick = useCallback(async (payload: GlobalClickPayload) => {
        // Prevent processing multiple clicks simultaneously
        if (isProcessingClickRef.current) {
            console.log("Already processing a click, skipping...");
            return;
        }

        isProcessingClickRef.current = true;

        try {
            console.log(`Global click detected at (${payload.x}, ${payload.y}) - ${payload.button}`);

            // Register the click event
            await invoke("recording_add_click", {
                x: payload.x,
                y: payload.y,
                button: payload.button,
            });

            // Take a screenshot and attach it to the click
            const screenshotPath = await invoke<string>("screenshot_capture");
            await invoke("screenshot_attach_to_last_click", { screenshotPath });

            console.log(`Screenshot captured: ${screenshotPath}`);
        } catch (error) {
            console.error("Failed to process global click:", error);
            // Don't throw - continue recording even if one capture fails
        } finally {
            isProcessingClickRef.current = false;
        }
    }, []);

    // Set up and tear down global click listener based on recording state
    useEffect(() => {
        const setupGlobalClickListener = async () => {
            if (state.isRecording && state.hasAccessibilityPermission) {
                try {
                    // Start the input listener backend
                    await invoke("input_listener_start");
                    setState((s) => ({ ...s, isInputListenerRunning: true }));
                    console.log("Input listener started");

                    // Listen for global click events
                    const unlisten = await listen<GlobalClickPayload>("global-click", (event) => {
                        handleGlobalClick(event.payload);
                    });
                    globalClickUnlistenRef.current = unlisten;
                    console.log("Global click event listener registered");
                } catch (err) {
                    console.error("Failed to start input listener:", err);
                }
            } else if (!state.isRecording && globalClickUnlistenRef.current) {
                // Stop listening and cleanup
                globalClickUnlistenRef.current();
                globalClickUnlistenRef.current = null;

                try {
                    await invoke("input_listener_stop");
                    setState((s) => ({ ...s, isInputListenerRunning: false }));
                    console.log("Input listener stopped");
                } catch (err) {
                    console.error("Failed to stop input listener:", err);
                }
            }
        };

        setupGlobalClickListener();

        return () => {
            // Cleanup on unmount
            if (globalClickUnlistenRef.current) {
                globalClickUnlistenRef.current();
                globalClickUnlistenRef.current = null;
            }
        };
    }, [state.isRecording, state.hasAccessibilityPermission, handleGlobalClick]);

    // Poll for stats while recording
    useEffect(() => {
        if (state.isRecording) {
            statsIntervalRef.current = window.setInterval(async () => {
                try {
                    const stats = await invoke<SessionStats>("session_get_stats");
                    setState((s) => ({ ...s, stats }));
                } catch (err) {
                    console.error("Failed to get stats:", err);
                }
            }, 500);
        } else {
            if (statsIntervalRef.current) {
                clearInterval(statsIntervalRef.current);
                statsIntervalRef.current = null;
            }
        }

        return () => {
            if (statsIntervalRef.current) {
                clearInterval(statsIntervalRef.current);
            }
        };
    }, [state.isRecording]);

    const startRecording = useCallback(
        async (title: string, description?: string) => {
            try {
                setState((s) => ({ ...s, error: null, generatedGuide: null }));

                const session = await invoke<RecordingSession>("session_start_all", {
                    title,
                    description: description || null,
                    screenshotDir: null,
                });

                setState((s) => ({
                    ...s,
                    isRecording: true,
                    session,
                    stats: { ...initialStats, is_recording: true },
                }));

                return session;
            } catch (error) {
                const errorMessage = String(error);
                setState((s) => ({ ...s, error: errorMessage }));
                throw error;
            }
        },
        []
    );

    const stopRecording = useCallback(async () => {
        try {
            setState((s) => ({ ...s, error: null }));

            // Stop input listener first
            try {
                await invoke("input_listener_stop");
            } catch (err) {
                console.error("Failed to stop input listener:", err);
            }

            const sessionData = await invoke<SessionData>("session_stop_all");

            setState((s) => ({
                ...s,
                isRecording: false,
                isInputListenerRunning: false,
                session: sessionData.session,
                stats: {
                    ...s.stats,
                    is_recording: false,
                    is_transcribing: false,
                },
            }));

            return sessionData;
        } catch (error) {
            const errorMessage = String(error);
            setState((s) => ({ ...s, error: errorMessage }));
            throw error;
        }
    }, []);

    const captureScreenshot = useCallback(async () => {
        try {
            const path = await invoke<string>("screenshot_capture");

            // Attach to last click
            await invoke("screenshot_attach_to_last_click", {
                screenshotPath: path,
            });

            return path;
        } catch (error) {
            console.error("Screenshot failed:", error);
            throw error;
        }
    }, []);

    const addClick = useCallback(
        async (x: number, y: number, button: string = "left") => {
            try {
                const click = await invoke("recording_add_click", {
                    x,
                    y,
                    button,
                });
                return click;
            } catch (error) {
                console.error("Failed to add click:", error);
                throw error;
            }
        },
        []
    );

    /**
     * Captures a click event and automatically takes a screenshot.
     * This is used for manual capture when accessibility permissions are not available.
     */
    const captureClickWithScreenshot = useCallback(
        async (x: number, y: number, button: string = "left") => {
            try {
                // First, add the click event
                await invoke("recording_add_click", { x, y, button });

                // Then take a screenshot and attach it to the click
                const screenshotPath = await invoke<string>("screenshot_capture");
                await invoke("screenshot_attach_to_last_click", { screenshotPath });

                return screenshotPath;
            } catch (error) {
                console.error("Failed to capture click with screenshot:", error);
                // Don't throw - we want to continue recording even if one capture fails
            }
        },
        []
    );

    const generateGuide = useCallback(async () => {
        try {
            setState((s) => ({ ...s, error: null }));

            const guide = await invoke<string>("guide_generate");

            setState((s) => ({ ...s, generatedGuide: guide }));

            return guide;
        } catch (error) {
            const errorMessage = String(error);
            setState((s) => ({ ...s, error: errorMessage }));
            throw error;
        }
    }, []);

    const exportGuide = useCallback(async (content: string, filepath: string) => {
        try {
            const result = await invoke<string>("guide_export", {
                content,
                filepath,
            });
            return result;
        } catch (error) {
            const errorMessage = String(error);
            setState((s) => ({ ...s, error: errorMessage }));
            throw error;
        }
    }, []);

    const clearError = useCallback(() => {
        setState((s) => ({ ...s, error: null }));
    }, []);

    const clearGuide = useCallback(() => {
        setState((s) => ({ ...s, generatedGuide: null }));
    }, []);

    const requestAccessibilityPermission = useCallback(async () => {
        try {
            await invoke("prompt_accessibility_permission");
            // Re-check permission after a delay (user may need to grant it in System Preferences)
            setTimeout(async () => {
                const hasPermission = await invoke<boolean>("check_accessibility_permission");
                setState((s) => ({ ...s, hasAccessibilityPermission: hasPermission }));
            }, 1000);
        } catch (err) {
            console.error("Failed to request accessibility permission:", err);
        }
    }, []);

    const checkPermission = useCallback(async () => {
        try {
            const hasPermission = await invoke<boolean>("check_accessibility_permission");
            setState((s) => ({ ...s, hasAccessibilityPermission: hasPermission }));
            return hasPermission;
        } catch (err) {
            console.error("Failed to check accessibility permission:", err);
            return false;
        }
    }, []);

    return {
        ...state,
        startRecording,
        stopRecording,
        captureScreenshot,
        addClick,
        captureClickWithScreenshot,
        generateGuide,
        exportGuide,
        clearError,
        clearGuide,
        requestAccessibilityPermission,
        checkPermission,
    };
}
