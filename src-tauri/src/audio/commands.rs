use super::{AudioService, OutputRoute, dto::OutputDto};
use crate::{
    error::{AppError, AppResult},
    speech::SpeechService,
    voices::VoiceId,
};
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub async fn get_output(audio: State<'_, Arc<AudioService>>) -> AppResult<OutputDto> {
    let audio = audio.inner().clone();
    tauri::async_runtime::spawn_blocking(move || audio.list())
        .await
        .map_err(|_| AppError::Worker)?
}

#[tauri::command]
pub async fn set_output(
    output: OutputRoute,
    audio: State<'_, Arc<AudioService>>,
    speech: State<'_, SpeechService>,
) -> AppResult<()> {
    let audio = audio.inner().clone();
    tauri::async_runtime::spawn_blocking(move || audio.configure(output))
        .await
        .map_err(|_| AppError::Worker)??;
    speech.stop();
    Ok(())
}

#[tauri::command]
pub async fn preview_voice(id: VoiceId, audio: State<'_, Arc<AudioService>>) -> AppResult<()> {
    let audio = audio.inner().clone();
    let generation = audio.stop_preview();
    tauri::async_runtime::spawn_blocking(move || audio.preview(id, generation))
        .await
        .map_err(|_| AppError::Worker)?
}

#[tauri::command]
pub fn stop_preview(audio: State<'_, Arc<AudioService>>) {
    audio.stop_preview();
}
