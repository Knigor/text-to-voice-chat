use super::sherpa;
use crate::{
    audio::Pcm,
    error::{AppError, AppResult},
    speech::TtsEngine,
    voices::VoiceId,
};
use sherpa_onnx::{GenerationConfig, OfflineTts, OfflineTtsConfig};
use std::path::Path;

pub struct Piper(OfflineTts);

pub(super) fn model_name(id: VoiceId) -> String {
    format!("ru_RU-{}-medium.onnx", id.key())
}

impl Piper {
    pub fn open(model: &Path, tokens: &Path) -> AppResult<Self> {
        let mut config = OfflineTtsConfig::default();
        config.model.vits.model = Some(model.to_str().ok_or(AppError::InvalidModel)?.to_owned());
        config.model.vits.tokens = Some(tokens.to_str().ok_or(AppError::InvalidModel)?.to_owned());
        sherpa::create(config).map(Self)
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
        sherpa::generate(&self.0, "", &config)
    }
}
