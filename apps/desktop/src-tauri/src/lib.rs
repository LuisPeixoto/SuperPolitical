//! The shell of the game: it opens the window and answers the few commands the interface may call.

mod engine;
mod self_check;
mod settings;
mod writer;

use std::sync::Arc;

use sp_server::table::Table;
use sp_session::Session;
use tauri::ipc::Response;
use tauri::{AppHandle, Manager, RunEvent};

#[tauri::command]
fn load_settings() -> Result<Option<String>, String> {
    settings::load(&settings::data_dir().ok_or("The system did not say where to keep the settings.")?)
}

#[tauri::command]
fn save_settings(text: String) -> Result<(), String> {
    settings::save(&settings::data_dir().ok_or("The system did not say where to keep the settings.")?, &text)
}

#[tauri::command]
fn self_check_wanted() -> u32 {
    self_check::years()
}

#[tauri::command]
fn finish_self_check(app: AppHandle, passed: bool, report: String) -> Result<(), String> {
    self_check::finish(&app, passed, &report)
}

/// Over the whole screen, or back in a window.
#[tauri::command]
fn fullscreen(window: tauri::WebviewWindow, on: bool) -> Result<(), String> {
    window.set_fullscreen(on).map_err(|error| format!("The screen could not change: {error}."))
}

/// The window of the system that prints a page or keeps it in a PDF.
#[tauri::command]
fn print(window: tauri::WebviewWindow) -> Result<(), String> {
    window.print().map_err(|error| error.to_string())
}

/// Other words for what an adviser said, from a model of this computer. None keeps the ones of the game.
#[tauri::command]
async fn rewrite(
    address: String,
    model: String,
    words: String,
    facts: Vec<String>,
    language: String,
) -> Result<Option<String>, String> {
    let asked = move || writer::rewrite(&address, &model, &words, &facts, &language);
    tauri::async_runtime::spawn_blocking(asked).await.map_err(|_| "The words did not arrive.".to_owned())?
}

/// A file of the soundtrack. Nothing at all is a copy of the game that came without it, and the game goes on in silence.
#[tauri::command]
async fn music(app: AppHandle, file: String) -> Response {
    let known = file
        .strip_suffix(".mp3")
        .is_some_and(|name| !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-'));
    let folder = app.path().resource_dir().ok().filter(|_| known).map(|home| home.join("music"));
    let read = move || folder.and_then(|folder| std::fs::read(folder.join(file)).ok()).unwrap_or_default();
    Response::new(tauri::async_runtime::spawn_blocking(read).await.unwrap_or_default())
}

/// Opens the game and returns when its window closes.
pub fn run() {
    // Without a place for the games, the first save says so in words.
    let home = settings::data_dir().unwrap_or_default();
    let games = home.join("games");
    let app = tauri::Builder::default()
        .manage(Arc::new(Session::new(games)))
        .manage(Arc::new(Table::new(home)))
        .invoke_handler(tauri::generate_handler![
            load_settings,
            save_settings,
            self_check_wanted,
            finish_self_check,
            print,
            fullscreen,
            rewrite,
            music,
            engine::engine,
            engine::worlds,
            engine::watch
        ])
        .setup(|app| {
            self_check::watch(app.handle());
            // Read before the first drawing, so the game never opens in one size and jumps to another. A check needs its own window.
            let wanted = settings::data_dir().is_none_or(|home| settings::wants_fullscreen(&home));
            if wanted
                && self_check::report_file().is_none()
                && let Some(window) = app.get_webview_window("main")
            {
                // A system that refuses leaves the game in its window, which works just as well.
                let _ = window.set_fullscreen(true);
            }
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
