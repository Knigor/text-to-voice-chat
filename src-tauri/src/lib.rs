mod audio;
mod error;
mod infrastructure;
mod settings;
mod speech;
mod voices;

use audio::AudioService;
use infrastructure::{FileVoiceRepository, audio::DeviceOutput};
use settings::SettingsStore;
use speech::SpeechService;
use std::sync::Arc;
use tauri::Manager;
use voices::VoiceService;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let paths = app.path();
            let resources = paths.resource_dir()?.join("resources");
            let settings = Arc::new(SettingsStore::open(
                paths.app_config_dir()?.join("settings.json"),
            )?);
            let repository = FileVoiceRepository::new(
                resources.join("voices"),
                paths.app_local_data_dir()?.join("voices"),
            );
            let voices = Arc::new(VoiceService::new(Box::new(repository), settings.clone()));
            let output = Arc::new(DeviceOutput(resources.join("samples")));
            let audio = Arc::new(AudioService::new(output.clone(), settings.clone()));
            let speech = SpeechService::new(voices.clone(), settings, output)?;
            app.manage(voices);
            app.manage(audio);
            app.manage(speech);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            voices::commands::list_voices,
            voices::commands::install_voice,
            voices::commands::select_voice,
            audio::commands::get_output,
            audio::commands::set_output,
            audio::commands::preview_voice,
            audio::commands::stop_preview,
            speech::commands::speak,
            speech::commands::stop_speech
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests;
