//! The check that the built app really opens. With `SUPERPOLITICAL_SELF_CHECK=<file>`, the interface measures itself inside the
//! real webview, the report goes to that file, and the app closes with 0 when everything is fine.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::AppHandle;

const PATIENCE: Duration = Duration::from_secs(420);
static DONE: AtomicBool = AtomicBool::new(false);

pub fn report_file() -> Option<PathBuf> {
    std::env::var_os("SUPERPOLITICAL_SELF_CHECK").filter(|path| !path.is_empty()).map(PathBuf::from)
}

/// How many years the check lives in observer mode: `SUPERPOLITICAL_SELF_CHECK_YEARS`, or one. Zero when there is no check.
pub fn years() -> u32 {
    let asked = || std::env::var("SUPERPOLITICAL_SELF_CHECK_YEARS").ok()?.parse().ok();
    report_file().map_or(0, |_| asked().unwrap_or(1).clamp(1, 100))
}

/// An interface that never answers is a failure too, not a wait without end.
pub fn watch(app: &AppHandle) {
    if let Some(file) = report_file() {
        let app = app.clone();
        std::thread::spawn(move || {
            std::thread::sleep(PATIENCE);
            if !DONE.swap(true, Ordering::SeqCst) {
                let _ = std::fs::write(file, "The interface did not answer in time.\n");
                app.exit(2);
            }
        });
    }
}

pub fn finish(app: &AppHandle, passed: bool, report: &str) -> Result<(), String> {
    let file = report_file().ok_or("No check was asked for.")?;
    if !DONE.swap(true, Ordering::SeqCst) {
        let written = std::fs::write(file, report);
        app.exit(if passed && written.is_ok() { 0 } else { 1 });
    }
    Ok(())
}
