use super::{AudioDevices, OutputRoute, dto::OutputDto};
use crate::{error::AppResult, settings::SettingsStore, voices::VoiceId};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

pub struct Pcm {
    pub samples: Vec<f32>,
    pub rate: u32,
}

pub trait AudioOutput: Send + Sync {
    fn devices(&self) -> AppResult<AudioDevices>;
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
        self.output.devices()?.targets(&output)?;
        self.settings.update(|settings| settings.output = output)?;
        self.stop_preview();
        Ok(())
    }

    pub fn stop_preview(&self) -> u64 {
        self.preview.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn preview(&self, id: VoiceId, generation: u64) -> AppResult<()> {
        let audio = self.output.sample(id)?;
        let route = OutputRoute {
            playback: self.settings.snapshot()?.output.playback,
            ..OutputRoute::default()
        };
        self.output.play(audio, &route, &|| {
            self.preview.load(Ordering::SeqCst) != generation
        })
    }
}
