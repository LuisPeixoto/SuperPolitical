//! The shell of the game: it opens the window and answers the few commands the interface may call.

mod engine;
mod self_check;
mod settings;

use std::path::PathBuf;
use std::sync::Arc;

use sp_session::Session;
use tauri::{AppHandle, RunEvent};

#[tauri::command]
fn load_settings() -> Result<Option<String>, String> {
    settings::load(&settings::data_dir().ok_or("The system did not say where to keep the settings.")?)
}

#[tauri::command]
fn save_settings(text: String) -> Result<(), String> {
    settings::save(&settings::data_dir().ok_or("The system did not say where to keep the settings.")?, &text)
}

#[tauri::command]
fn self_check_wanted() -> bool {
    self_check::report_file().is_some()
}

#[tauri::command]
fn finish_self_check(app: AppHandle, passed: bool, report: String) -> Result<(), String> {
    self_check::finish(&app, passed, &report)
}

/// Opens the game and returns when its window closes.
pub fn run() {
    // Without a place for the games, the first save says so in words.
    let games = settings::data_dir().map_or_else(PathBuf::new, |home| home.join("games"));
    let app = tauri::Builder::default()
        .manage(Arc::new(Session::new(games)))
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            self_check_wanted,
            finish_self_check,
            engine::engine,
            engine::watch
        ])
        .setup(|app| {
            self_check::watch(app.handle());
            Ok(())
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|app, event| {
            if let RunEvent::Exit = event {
                engine::rest(app);
            }
        }),
        Err(error) => {
            eprintln!("Superpolitical could not open its window: {error}");
            std::process::exit(1);
        }
    }
}
