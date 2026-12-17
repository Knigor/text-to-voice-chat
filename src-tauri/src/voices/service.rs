use super::{VoiceId, VoiceRepository, dto::VoiceDto};
use crate::{
    error::{AppError, AppResult},
    settings::SettingsStore,
    speech::TtsEngine,
};
use std::sync::{Arc, Mutex, RwLock};

struct LoadedVoice {
    id: VoiceId,
    engine: Arc<dyn TtsEngine>,
}

pub struct VoiceService {
    repo: Box<dyn VoiceRepository>,
    settings: Arc<SettingsStore>,
    cached: RwLock<Option<LoadedVoice>>,
    installing: Mutex<()>,
    selecting: Mutex<()>,
}

impl VoiceService {
    pub fn new(repo: Box<dyn VoiceRepository>, settings: Arc<SettingsStore>) -> Self {
        Self {
            repo,
            settings,
            cached: RwLock::default(),
            installing: Mutex::new(()),
            selecting: Mutex::new(()),
        }
    }

    pub fn list(&self) -> AppResult<Vec<VoiceDto>> {
        let selected = self.settings.snapshot()?.voice_id;
        Ok(VoiceId::ALL
            .into_iter()
            .map(|id| {
                let installed = self.repo.installed(id);
                VoiceDto {
                    id,
                    installed,
                    selected: installed && selected == Some(id),
                    download_bytes: self.repo.download_bytes(id),
                }
            })
            .collect())
    }

    pub fn install(&self, id: VoiceId, progress: &dyn Fn(u8)) -> AppResult<()> {
        let _guard = self.installing.try_lock().map_err(|_| AppError::Busy)?;
        if !self.repo.installed(id) {
            self.repo.install(id, progress)?;
        }
        Ok(())
    }

    pub fn select(&self, id: VoiceId) -> AppResult<()> {
        let _guard = self.selecting.try_lock().map_err(|_| AppError::Busy)?;
        if !self.repo.installed(id) {
            return Err(AppError::NotInstalled);
        }
        let engine = self.repo.load(id)?;
        self.settings
            .update(|settings| settings.voice_id = Some(id))?;
        *self.cached.write().map_err(|_| AppError::Worker)? = Some(LoadedVoice { id, engine });
        Ok(())
    }

    pub fn warm_up(&self) -> AppResult<()> {
        let _guard = self.selecting.try_lock().map_err(|_| AppError::Busy)?;
        let Some(id) = self.settings.snapshot()?.voice_id else {
            return Ok(());
        };
        let loaded = match self.repo.load(id) {
            Ok(engine) => Some(LoadedVoice { id, engine }),
            Err(AppError::NotInstalled | AppError::InvalidModel) => {
                self.settings.update(|settings| settings.voice_id = None)?;
                None
            }
            Err(err) => return Err(err),
        };
        *self.cached.write().map_err(|_| AppError::Worker)? = loaded;
        Ok(())
    }

    pub fn engine(&self, id: VoiceId) -> AppResult<Arc<dyn TtsEngine>> {
        if let Some(voice) = self.cached.read().map_err(|_| AppError::Worker)?.as_ref()
            && voice.id == id
        {
            return Ok(voice.engine.clone());
        }
        self.repo.load(id)
    }
}
