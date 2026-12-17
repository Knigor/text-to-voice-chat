use crate::{
    audio::Pcm,
    error::{AppError, AppResult},
    speech::TtsEngine,
};
use sherpa_onnx::{GenerationConfig, OfflineTts, OfflineTtsConfig};
use std::path::Path;

pub struct Piper(OfflineTts);

impl Piper {
    pub fn open(model: &Path, tokens: &Path) -> AppResult<Self> {
        let mut config = OfflineTtsConfig::default();
        config.model.vits.model = Some(model.to_str().ok_or(AppError::InvalidModel)?.to_owned());
        config.model.vits.tokens = Some(tokens.to_str().ok_or(AppError::InvalidModel)?.to_owned());
        config.model.num_threads = 2;
        config.model.provider = Some("cpu".into());
        config.max_num_sentences = 1;
        config.silence_scale = 1.0;
        OfflineTts::create(&config)
            .map(Self)
            .ok_or(AppError::InvalidModel)
    }
}

impl TtsEngine for Piper {
    fn synthesize(&self, text: &str) -> AppResult<Pcm> {
        let result = piper_phonemize::phonemize(text, "ru").ok_or(AppError::Synthesis)?;
        let sentences: Vec<_> = (0..result.num_sentences())
            .filter_map(|n| result.get_phonemes(n))
            .filter(|s| !s.is_empty())
            .collect();
        if sentences.is_empty() {
            return Err(AppError::InvalidText);
        }
        let config = GenerationConfig {
            phoneme_codepoints: Some(sentences),
            ..Default::default()
        };
        let audio = self
            .0
            .generate_with_config("", &config, None::<fn(&[f32], f32) -> bool>)
            .ok_or(AppError::Synthesis)?;
        if audio.samples().is_empty() || audio.sample_rate() <= 0 {
            return Err(AppError::Synthesis);
        }
        Ok(Pcm {
            samples: audio.samples().to_vec(),
            rate: audio.sample_rate() as u32,
        })
    }
}
