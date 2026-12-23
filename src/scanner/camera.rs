use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{ApiBackend, CameraIndex, RequestedFormat, RequestedFormatType};
use nokhwa::Camera;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct CameraInfoSummary {
    pub index: u32,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct CameraFrame {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

/// List available webcam devices using the platform's native backend (Media Foundation on Windows).
pub fn list_cameras() -> Result<Vec<CameraInfoSummary>, String> {
    let infos = nokhwa::query(ApiBackend::Auto).map_err(|e| format!("Camera query failed: {e}"))?;
    let mut out = Vec::with_capacity(infos.len());
    for (pos, info) in infos.into_iter().enumerate() {
        let index = match info.index() {
            CameraIndex::Index(i) => *i,
            CameraIndex::String(s) => s.parse::<u32>().unwrap_or(pos as u32),
        };
        let raw_name = info.human_name();
        let name = if raw_name.trim().is_empty() {
            format!("Camera {}", index + 1)
        } else {
            raw_name
        };
        out.push(CameraInfoSummary { index, name });
    }
    Ok(out)
}

/// Background-threaded webcam stream that safely owns `nokhwa::Camera`.
pub struct CameraStream {
    stop_flag: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
    latest_frame: Arc<Mutex<Option<CameraFrame>>>,
    last_error: Arc<Mutex<Option<String>>>,
    worker: Option<JoinHandle<()>>,
}

impl CameraStream {
    pub fn start(camera_index: u32) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let running = Arc::new(AtomicBool::new(true));
        let latest_frame: Arc<Mutex<Option<CameraFrame>>> = Arc::new(Mutex::new(None));
        let last_error: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

        let stop_bg = Arc::clone(&stop_flag);
        let running_bg = Arc::clone(&running);
        let frame_bg = Arc::clone(&latest_frame);
        let err_bg = Arc::clone(&last_error);

        let worker = thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let idx = CameraIndex::Index(camera_index);
                let requested = RequestedFormat::new::<RgbFormat>(
                    RequestedFormatType::AbsoluteHighestFrameRate,
                );
                let mut cam = match Camera::new(idx, requested) {
                    Ok(c) => c,
                    Err(e) => {
                        if let Ok(mut guard) = err_bg.lock() {
                            *guard = Some(format!("Could not open camera {camera_index}: {e}"));
                        }
                        return;
                    }
                };

                if let Err(e) = cam.open_stream() {
                    if let Ok(mut guard) = err_bg.lock() {
                        *guard = Some(format!("Could not start camera stream: {e}"));
                    }
                    return;
                }

                while !stop_bg.load(Ordering::Relaxed) {
                    match cam.frame() {
                        Ok(buffer) => match buffer.decode_image::<RgbFormat>() {
                            Ok(img) => {
                                let (w, h) = img.dimensions();
                                let rgb = img.into_raw();
                                if let Ok(mut guard) = frame_bg.lock() {
                                    *guard = Some(CameraFrame {
                                        width: w,
                                        height: h,
                                        rgb,
                                    });
                                }
                                if let Ok(mut guard) = err_bg.lock() {
                                    *guard = None;
                                }
                            }
                            Err(e) => {
                                if let Ok(mut guard) = err_bg.lock() {
                                    *guard = Some(format!("Frame decode error: {e}"));
                                }
                                thread::sleep(Duration::from_millis(50));
                            }
                        },
                        Err(e) => {
                            if let Ok(mut guard) = err_bg.lock() {
                                *guard = Some(format!("Frame capture error: {e}"));
                            }
                            thread::sleep(Duration::from_millis(60));
                        }
                    }
                }

                let _ = cam.stop_stream();
            }));

            if result.is_err() {
                if let Ok(mut guard) = err_bg.lock() {
                    *guard = Some("Camera thread stopped unexpectedly.".to_string());
                }
            }
            running_bg.store(false, Ordering::Relaxed);
        });

        Self {
            stop_flag,
            running,
            latest_frame,
            last_error,
            worker: Some(worker),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }

    pub fn latest_frame(&self) -> Option<CameraFrame> {
        self.latest_frame.lock().ok().and_then(|g| g.clone())
    }

    pub fn last_error(&self) -> Option<String> {
        self.last_error.lock().ok().and_then(|g| g.clone())
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for CameraStream {
    fn drop(&mut self) {
        self.stop();
    }
}
