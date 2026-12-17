use super::SpeechService;
use crate::error::{AppError, AppResult};
use tauri::{State, ipc::Channel};

#[tauri::command]
pub fn speak(
    text: String,
    finished: Channel<Option<AppError>>,
    speech: State<'_, SpeechService>,
) -> AppResult<()> {
    speech.enqueue(text, move |result| {
        let _ = finished.send(result.err());
    })
}

#[tauri::command]
pub fn stop_speech(speech: State<'_, SpeechService>) {
    speech.stop();
}
