use super::{OutputRoute, dto::OutputDto};
use crate::{
    error::{AppError, AppResult},
    settings::SettingsStore,
    voices::VoiceId,
};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

pub struct Pcm {
    pub samples: Vec<f32>,
    pub rate: u32,
}

pub trait AudioOutput: Send + Sync {
    fn devices(&self) -> AppResult<Vec<String>>;
    fn sample(&self, id: VoiceId) -> AppResult<Pcm>;
    fn play(&self, pcm: Pcm, route: &OutputRoute, cancelled: &dyn Fn() -> bool) -> AppResult<()>;
}

pub struct AudioService {
    output: Arc<dyn AudioOutput>,
    settings: Arc<SettingsStore>,
    preview: AtomicU64,
}

impl AudioService {
    pub fn new(output: Arc<dyn AudioOutput>, settings: Arc<SettingsStore>) -> Self {
        Self {
            output,
            settings,
            preview: AtomicU64::default(),
        }
    }

    pub fn list(&self) -> AppResult<OutputDto> {
        Ok(OutputDto {
            devices: self.output.devices()?,
            output: self.settings.snapshot()?.output,
        })
    }

    pub fn configure(&self, output: OutputRoute) -> AppResult<()> {
        match &output.device {
            Some(device) if self.output.devices()?.contains(device) => (),
            None if output.local => (),
            _ => return Err(AppError::OutputUnavailable),
        }
        self.settings.update(|settings| settings.output = output)
    }

    pub fn stop_preview(&self) -> u64 {
        self.preview.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn preview(&self, id: VoiceId, generation: u64) -> AppResult<()> {
        let audio = self.output.sample(id)?;
        self.output.play(audio, &OutputRoute::default(), &|| {
            self.preview.load(Ordering::SeqCst) != generation
        })
    }
}
