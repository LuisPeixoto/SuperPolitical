//! The way between the interface and the engine: one command for the questions and one channel for the days as they pass (ARQ-04, ARQ-05).

use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;
use sp_session::Session;
use tauri::ipc::{Channel, InvokeResponseBody, Response};
use tauri::{AppHandle, Manager, State};

/// How often the interface hears about the days. It can miss a drawing, and never a day.
const BEAT: Duration = Duration::from_millis(100);

pub type Engine = Arc<Session>;

/// A question by name. The answer goes as bytes, which is JSON or plain numbers, so nothing long is turned into text twice.
#[tauri::command]
pub async fn engine(session: State<'_, Engine>, name: String, arguments: Value) -> Result<Response, String> {
    let session = session.inner().clone();
    let answer = tauri::async_runtime::spawn_blocking(move || session.ask(&name, arguments));
    let answer = answer.await.map_err(|_| "The engine stopped by mistake. Open the game again.")??;
    Ok(Response::new(InvokeResponseBody::Raw(answer.into_bytes())))
}

/// Tells the interface what changed, until it goes away.
#[tauri::command]
pub fn watch(session: State<'_, Engine>, channel: Channel<Value>) -> Result<(), String> {
    let session = session.inner().clone();
    let beat = move || {
        let mut last = Value::Bool(false);
        loop {
            if let Ok(answer) = session.ask("pulse", Value::Object(serde_json::Map::new()))
                && let Ok(pulse) = serde_json::from_slice::<Value>(&answer.into_bytes())
                && pulse != last
            {
                if channel.send(pulse.clone()).is_err() {
                    return;
                }
                last = pulse;
            }
            std::thread::sleep(BEAT);
        }
    };
    std::thread::Builder::new().name("pulse".into()).spawn(beat).map(|_| ()).map_err(|why| why.to_string())
}

/// The last thing before the window closes: the days since the last save go to the disk.
pub fn rest(app: &AppHandle) {
    let session = app.state::<Engine>().inner().clone();
    if let Err(why) = session.ask("close", Value::Object(serde_json::Map::new())) {
        eprintln!("The last days could not be saved: {why}");
    }
}
