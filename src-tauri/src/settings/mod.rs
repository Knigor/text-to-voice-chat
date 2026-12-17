use crate::{
    audio::OutputRoute,
    error::{AppError, AppResult},
    voices::VoiceId,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    sync::{Mutex, RwLock},
};
use tempfile::NamedTempFile;

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub voice_id: Option<VoiceId>,
    pub output: OutputRoute,
}

pub struct SettingsStore {
    file: PathBuf,
    value: RwLock<Settings>,
    writer: Mutex<()>,
}

impl SettingsStore {
    pub fn open(file: PathBuf) -> AppResult<Self> {
        let settings = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Settings::default(),
            Err(err) => return Err(err.into()),
        };
        Ok(Self {
            file,
            value: RwLock::new(settings),
            writer: Mutex::new(()),
        })
    }

    pub fn snapshot(&self) -> AppResult<Settings> {
        self.value
            .read()
            .map(|settings| settings.clone())
            .map_err(|_| AppError::Storage)
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) -> AppResult<()> {
        let _writer = self.writer.try_lock().map_err(|_| AppError::Busy)?;
        let mut next = self.snapshot()?;
        change(&mut next);
        let dir = self.file.parent().ok_or(AppError::Storage)?;
        fs::create_dir_all(dir)?;
        let mut temp = NamedTempFile::new_in(dir)?;
        serde_json::to_writer(&mut temp, &next).map_err(|_| AppError::Storage)?;
        temp.as_file().sync_all()?;
        temp.persist(&self.file).map_err(|_| AppError::Storage)?;
        *self.value.write().map_err(|_| AppError::Storage)? = next;
        Ok(())
    }
}
