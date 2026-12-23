use super::{VoiceId, VoiceService, dto::VoiceDto};
use crate::error::{AppError, AppResult};
use std::sync::Arc;
use tauri::{State, ipc::Channel};

#[tauri::command]
pub async fn list_voices(service: State<'_, Arc<VoiceService>>) -> AppResult<Vec<VoiceDto>> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.list())
        .await
        .map_err(|_| AppError::Worker)?
}

#[tauri::command]
pub async fn install_voice(
    id: VoiceId,
    progress: Channel<u64>,
    service: State<'_, Arc<VoiceService>>,
) -> AppResult<()> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        service.install(id, &|bytes| {
            let _ = progress.send(bytes);
        })
    })
    .await
    .map_err(|_| AppError::Worker)?
}

#[tauri::command]
pub async fn select_voice(id: VoiceId, service: State<'_, Arc<VoiceService>>) -> AppResult<()> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.select(id))
        .await
        .map_err(|_| AppError::Worker)?
}
