use crate::services::Result;
use parking_lot::Mutex;
use std::sync::atomic::{ AtomicBool, Ordering };
use std::sync::Arc;
use std::thread::{ self, JoinHandle };
use std::time::Duration;
use tauri::{ AppHandle, Emitter };

#[cfg(target_os = "macos")]
use core_foundation::runloop::{ kCFRunLoopCommonModes, kCFRunLoopDefaultMode, CFRunLoop };
#[cfg(target_os = "macos")]
use core_graphics::event::{
    CGEventTap,
    CGEventTapLocation,
    CGEventTapOptions,
    CGEventTapPlacement,
    CGEventType,
};

/// Payload sent when a global click is detected
#[derive(Clone, serde::Serialize)]
pub struct GlobalClickEvent {
    pub x: i32,
    pub y: i32,
    pub button: String,
}

/// Global input listener for detecting mouse clicks
pub struct InputListener {
    is_running: Arc<AtomicBool>,
    listener_handle: Arc<Mutex<Option<JoinHandle<()>>>>,
    app_handle: Arc<Mutex<Option<AppHandle>>>,
}

impl InputListener {
    pub fn new() -> Self {
        Self {
            is_running: Arc::new(AtomicBool::new(false)),
            listener_handle: Arc::new(Mutex::new(None)),
            app_handle: Arc::new(Mutex::new(None)),
        }
    }

    /// Set the Tauri app handle for emitting events
    pub fn set_app_handle(&self, handle: AppHandle) {
        let mut app_handle = self.app_handle.lock();
        *app_handle = Some(handle);
    }

    /// Check if we have accessibility permissions (macOS)
    #[cfg(target_os = "macos")]
    pub fn check_accessibility_permission() -> bool {
        use std::process::Command;

        // Use tccutil to check accessibility permissions
        // This is a simple check - the real check happens when we try to create the event tap
        let output = Command::new("osascript")
            .args(["-e", "tell application \"System Events\" to return true"])
            .output();

        match output {
            Ok(result) => result.status.success(),
            Err(_) => false,
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub fn check_accessibility_permission() -> bool {
        true // On non-macOS, assume permission is granted
    }

    /// Prompt user to grant accessibility permissions (macOS)
    #[cfg(target_os = "macos")]
    pub fn prompt_accessibility_permission() {
        use std::process::Command;

        // Open System Preferences to the Accessibility pane
        let _ = Command::new("open")
            .args(["x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"])
            .spawn();
    }

    #[cfg(not(target_os = "macos"))]
    pub fn prompt_accessibility_permission() {
        // No-op on non-macOS
    }

    /// Start listening for global mouse clicks
    #[cfg(target_os = "macos")]
    pub fn start(&self) -> Result<()> {
        if self.is_running.load(Ordering::SeqCst) {
            return Ok(()); // Already running
        }

        self.is_running.store(true, Ordering::SeqCst);

        let is_running = self.is_running.clone();
        let app_handle = self.app_handle.clone();

        let handle = thread::spawn(move || {
            // Create event tap for mouse events
            let event_types =
                vec![
                CGEventType::LeftMouseDown,
                CGEventType::RightMouseDown,
                CGEventType::OtherMouseDown,
            ];

            let app_handle_for_tap = app_handle.clone();

            let tap_result = CGEventTap::new(
                CGEventTapLocation::HID,
                CGEventTapPlacement::HeadInsertEventTap,
                CGEventTapOptions::ListenOnly,
                event_types,
                move |_proxy, event_type, event| {
                    // Get mouse location
                    let location = event.location();
                    let x = location.x as i32;
                    let y = location.y as i32;

                    // Determine button
                    let button = match event_type {
                        CGEventType::LeftMouseDown => "left",
                        CGEventType::RightMouseDown => "right",
                        CGEventType::OtherMouseDown => "middle",
                        _ => {
                            return None;
                        }
                    };

                    // Emit event to frontend via Tauri
                    if let Some(handle) = app_handle_for_tap.lock().as_ref() {
                        let event = GlobalClickEvent {
                            x,
                            y,
                            button: button.to_string(),
                        };
                        if let Err(e) = handle.emit("global-click", event) {
                            log::error!("Failed to emit global-click event: {}", e);
                        }
                    }

                    None // Return None to pass the event through
                }
            );

            let tap = match tap_result {
                Ok(tap) => tap,
                Err(()) => {
                    log::error!(
                        "Failed to create event tap. Accessibility permission may be required."
                    );
                    return;
                }
            };

            // Enable the tap and run the loop
            unsafe {
                let run_loop = CFRunLoop::get_current();
                let run_loop_source = tap.mach_port.create_runloop_source(0);

                if let Ok(source) = run_loop_source {
                    // Add source to kCFRunLoopCommonModes for broad compatibility
                    run_loop.add_source(&source, kCFRunLoopCommonModes);
                    tap.enable();

                    log::info!("Global click listener started");

                    // Run the event loop using kCFRunLoopDefaultMode (not kCFRunLoopCommonModes)
                    // kCFRunLoopCommonModes is only valid for adding sources, not for run_in_mode
                    while is_running.load(Ordering::SeqCst) {
                        CFRunLoop::run_in_mode(
                            kCFRunLoopDefaultMode,
                            Duration::from_millis(100),
                            false
                        );
                    }
                } else {
                    log::error!("Failed to create runloop source");
                }
            }

            log::info!("Global click listener stopped");
        });

        *self.listener_handle.lock() = Some(handle);
        Ok(())
    }

    /// Start listening (non-macOS fallback using rdev)
    #[cfg(not(target_os = "macos"))]
    pub fn start(&self) -> Result<()> {
        if self.is_running.load(Ordering::SeqCst) {
            return Ok(());
        }

        self.is_running.store(true, Ordering::SeqCst);

        let is_running = self.is_running.clone();
        let app_handle = self.app_handle.clone();

        let handle = thread::spawn(move || {
            use rdev::{ listen, Event, EventType };

            // Track last mouse position
            let last_pos = Arc::new(Mutex::new((0i32, 0i32)));
            let last_pos_for_callback = last_pos.clone();

            let callback = move |event: Event| {
                if !is_running.load(Ordering::SeqCst) {
                    return;
                }

                match event.event_type {
                    EventType::MouseMove { x, y } => {
                        // Track mouse position for use in button press
                        let mut pos = last_pos_for_callback.lock();
                        *pos = (x as i32, y as i32);
                    }
                    EventType::ButtonPress(button) => {
                        let btn = match button {
                            rdev::Button::Left => "left",
                            rdev::Button::Right => "right",
                            rdev::Button::Middle => "middle",
                            _ => {
                                return;
                            }
                        };

                        let (x, y) = *last_pos_for_callback.lock();

                        // Emit event to frontend via Tauri
                        if let Some(handle) = app_handle.lock().as_ref() {
                            let event = GlobalClickEvent {
                                x,
                                y,
                                button: btn.to_string(),
                            };
                            if let Err(e) = handle.emit("global-click", event) {
                                log::error!("Failed to emit global-click event: {}", e);
                            }
                        }
                    }
                    _ => {}
                }
            };

            if let Err(e) = listen(callback) {
                log::error!("Failed to start input listener: {:?}", e);
            }
        });

        *self.listener_handle.lock() = Some(handle);
        Ok(())
    }

    /// Stop listening for mouse clicks
    pub fn stop(&self) {
        self.is_running.store(false, Ordering::SeqCst);

        // Give the thread time to exit
        std::thread::sleep(std::time::Duration::from_millis(200));

        // Clear the handle
        let mut handle = self.listener_handle.lock();
        if let Some(h) = handle.take() {
            let _ = h.join();
        }
    }

    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }
}

impl Default for InputListener {
    fn default() -> Self {
        Self::new()
    }
}
