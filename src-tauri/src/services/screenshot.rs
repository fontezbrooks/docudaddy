use crate::services::{ RecorderError, Result };
use chrono::Local;
use image::RgbaImage;
use parking_lot::Mutex;
use serde::{ Deserialize, Serialize };
use std::path::PathBuf;
use std::sync::atomic::{ AtomicBool, AtomicU32, Ordering };
use std::sync::Arc;
use xcap::Monitor;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Region {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl Region {
    pub fn new(x: u32, y: u32, width: u32, height: u32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

pub struct ScreenshotService {
    capture_dir: Arc<Mutex<PathBuf>>,
    is_capturing: Arc<AtomicBool>,
    screenshot_count: Arc<AtomicU32>,
    screenshots: Arc<Mutex<Vec<PathBuf>>>,
}

impl ScreenshotService {
    pub fn new(dir: PathBuf) -> Self {
        // Create directory if it doesn't exist
        if !dir.exists() {
            let _ = std::fs::create_dir_all(&dir);
        }

        Self {
            capture_dir: Arc::new(Mutex::new(dir)),
            is_capturing: Arc::new(AtomicBool::new(false)),
            screenshot_count: Arc::new(AtomicU32::new(0)),
            screenshots: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn set_capture_dir(&self, dir: PathBuf) {
        if !dir.exists() {
            let _ = std::fs::create_dir_all(&dir);
        }
        let mut capture_dir = self.capture_dir.lock();
        *capture_dir = dir;
    }

    pub fn start_capture(&self) {
        self.is_capturing.store(true, Ordering::SeqCst);
        self.screenshot_count.store(0, Ordering::SeqCst);
        self.screenshots.lock().clear();
    }

    pub fn stop_capture(&self) {
        self.is_capturing.store(false, Ordering::SeqCst);
    }

    pub fn capture_screenshot(&self) -> Result<PathBuf> {
        let screens = Monitor::all().map_err(|e| RecorderError::ScreenshotFailed(e.to_string()))?;

        let primary_screen = screens
            .into_iter()
            .find(|s| s.is_primary())
            .or_else(||
                Monitor::all()
                    .ok()
                    .and_then(|s| s.into_iter().next())
            )
            .ok_or_else(|| RecorderError::ScreenshotFailed("No display found".to_string()))?;

        let image = primary_screen
            .capture_image()
            .map_err(|e| RecorderError::ScreenshotFailed(e.to_string()))?;

        let count = self.screenshot_count.fetch_add(1, Ordering::SeqCst);
        let timestamp = Local::now().format("%Y%m%d_%H%M%S_%3f");
        let filename = format!("screenshot_{}_{}.png", count, timestamp);

        let capture_dir = self.capture_dir.lock();
        let filepath = capture_dir.join(&filename);

        image.save(&filepath).map_err(|e| RecorderError::ScreenshotFailed(e.to_string()))?;

        // Track screenshot
        self.screenshots.lock().push(filepath.clone());

        log::info!("Screenshot saved to: {:?}", filepath);
        Ok(filepath)
    }

    pub fn capture_region(&self, region: Region) -> Result<PathBuf> {
        let screens = Monitor::all().map_err(|e| RecorderError::ScreenshotFailed(e.to_string()))?;

        let primary_screen = screens
            .into_iter()
            .find(|s| s.is_primary())
            .or_else(||
                Monitor::all()
                    .ok()
                    .and_then(|s| s.into_iter().next())
            )
            .ok_or_else(|| RecorderError::ScreenshotFailed("No display found".to_string()))?;

        // Validate region bounds
        let screen_width = primary_screen.width();
        let screen_height = primary_screen.height();

        if region.x + region.width > screen_width || region.y + region.height > screen_height {
            return Err(
                RecorderError::RegionOutOfBounds(
                    format!(
                "Region out of bounds. Screen: {}x{}, Region: x={}, y={}, w={}, h={}",
                screen_width, screen_height, region.x, region.y, region.width, region.height
            )
                )
            );
        }

        let full_image = primary_screen
            .capture_image()
            .map_err(|e| RecorderError::ScreenshotFailed(e.to_string()))?;
        let image = crop_to_region(&full_image, &region, screen_width, screen_height);

        let count = self.screenshot_count.fetch_add(1, Ordering::SeqCst);
        let timestamp = Local::now().format("%Y%m%d_%H%M%S_%3f");
        let filename = format!("screenshot_region_{}_{}.png", count, timestamp);

        let capture_dir = self.capture_dir.lock();
        let filepath = capture_dir.join(&filename);

        image.save(&filepath).map_err(|e| RecorderError::ScreenshotFailed(e.to_string()))?;

        // Track screenshot
        self.screenshots.lock().push(filepath.clone());

        log::info!("Region screenshot saved to: {:?}", filepath);
        Ok(filepath)
    }

    pub fn get_session_screenshots(&self) -> Vec<PathBuf> {
        self.screenshots.lock().clone()
    }

    pub fn cleanup_old_screenshots(&self, max_age_ms: u64) -> Result<usize> {
        let capture_dir = self.capture_dir.lock();
        let now = std::time::SystemTime::now();
        let mut removed = 0;

        if let Ok(entries) = std::fs::read_dir(&*capture_dir) {
            for entry in entries.flatten() {
                if let Ok(metadata) = entry.metadata() {
                    if let Ok(modified) = metadata.modified() {
                        if let Ok(duration) = now.duration_since(modified) {
                            if
                                (duration.as_millis() as u64) > max_age_ms &&
                                std::fs::remove_file(entry.path()).is_ok()
                            {
                                removed += 1;
                            }
                        }
                    }
                }
            }
        }

        Ok(removed)
    }

    pub fn get_capture_dir(&self) -> PathBuf {
        self.capture_dir.lock().clone()
    }

    pub fn is_capturing(&self) -> bool {
        self.is_capturing.load(Ordering::SeqCst)
    }

    pub fn get_screenshot_count(&self) -> u32 {
        self.screenshot_count.load(Ordering::SeqCst)
    }
}

impl Default for ScreenshotService {
    fn default() -> Self {
        let default_dir = std::env::temp_dir().join("docudaddy_screenshots");
        Self::new(default_dir)
    }
}

/// Region and screen size are in screen units. The image can have more pixels than that
/// (2x on a Retina display), so scale the region before cropping.
fn crop_to_region(
    image: &RgbaImage,
    region: &Region,
    screen_width: u32,
    screen_height: u32
) -> RgbaImage {
    let to_pixels = |value: u32, image_size: u32, screen_size: u32| {
        (((value as u64) * (image_size as u64)) / (screen_size as u64)) as u32
    };
    let left = to_pixels(region.x, image.width(), screen_width);
    let top = to_pixels(region.y, image.height(), screen_height);
    let right = to_pixels(region.x + region.width, image.width(), screen_width);
    let bottom = to_pixels(region.y + region.height, image.height(), screen_height);

    image::imageops::crop_imm(image, left, top, right - left, bottom - top).to_image()
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    /// Each pixel stores its own position, so a crop shows where it came from.
    fn position_image(width: u32, height: u32) -> RgbaImage {
        RgbaImage::from_fn(width, height, |x, y| Rgba([x as u8, y as u8, 0, 255]))
    }

    #[test]
    fn crops_region_when_image_matches_screen_size() {
        let cropped = crop_to_region(&position_image(100, 50), &Region::new(10, 5, 20, 15), 100, 50);

        assert_eq!(cropped.dimensions(), (20, 15));
        assert_eq!(cropped.get_pixel(0, 0), &Rgba([10, 5, 0, 255]));
        assert_eq!(cropped.get_pixel(19, 14), &Rgba([29, 19, 0, 255]));
    }

    #[test]
    fn scales_region_when_image_is_retina() {
        let cropped = crop_to_region(&position_image(200, 100), &Region::new(10, 5, 20, 15), 100, 50);

        assert_eq!(cropped.dimensions(), (40, 30));
        assert_eq!(cropped.get_pixel(0, 0), &Rgba([20, 10, 0, 255]));
        assert_eq!(cropped.get_pixel(39, 29), &Rgba([59, 39, 0, 255]));
    }

    #[test]
    fn returns_whole_image_when_region_covers_screen() {
        let image = position_image(200, 100);

        assert_eq!(crop_to_region(&image, &Region::new(0, 0, 100, 50), 100, 50), image);
    }
}
