use super::sherpa;
use crate::{
    audio::Pcm,
    error::{AppError, AppResult},
    speech::TtsEngine,
};
use sherpa_onnx::{
    GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsSupertonicModelConfig,
};
use std::path::Path;

const DANIEL_SID: i32 = 9;
const DURATION_PREDICTOR: &str = "duration_predictor.int8.onnx";
const TEXT_ENCODER: &str = "text_encoder.int8.onnx";
const TTS: &str = "tts.json";
const UNICODE_INDEXER: &str = "unicode_indexer.bin";
const VECTOR_ESTIMATOR: &str = "vector_estimator.int8.onnx";
const VOCODER: &str = "vocoder.int8.onnx";
const VOICE: &str = "voice.bin";

pub(super) const FILES: [(&str, u64, &str); 7] = [
    (
        DURATION_PREDICTOR,
        3700147,
        "c3eb91414d5ff8a7a239b7fe9e34e7e2bf8a8140d8375ffb14718b1c639325db",
    ),
    (
        TEXT_ENCODER,
        36416150,
        "c7befd5ea8c3119769e8a6c1486c4edc6a3bc8365c67621c881bbb774b9902ff",
    ),
    (
        TTS,
        8253,
        "42078d3aef1cd43ab43021f3c54f47d2d75ceb4e75f627f118890128b06a0d09",
    ),
    (
        UNICODE_INDEXER,
        262144,
        "8402ca48e5189a8950138580b0fff64db6f072f24ac07cd54ba8b2fbb9883b30",
    ),
    (
        VECTOR_ESTIMATOR,
        78400833,
        "20cd86fa5c6effedfda0e7cffe5b0569ca401c440a0c3a1d72bf39286c0db3fd",
    ),
    (
        VOCODER,
        25991073,
        "e923d60f53f95eb1ce235f1dc33ec56d9c057823c96fa6f8acf98f32b0da6152",
    ),
    (
        VOICE,
        517168,
        "67d5209b0ee8ce6c74105ffbe12fe6a7628aea3b4ba2fcb308a4a67938a93ce8",
    ),
];

pub(super) struct Supertonic(OfflineTts);

fn generation_config() -> GenerationConfig {
    GenerationConfig {
        sid: DANIEL_SID,
        num_steps: 8,
        extra: Some([("lang".into(), "ru".into())].into()),
        ..GenerationConfig::default()
    }
}

impl Supertonic {
    pub fn open(folder: &Path) -> AppResult<Self> {
        let path = |name: &str| {
            folder
                .join(name)
                .into_os_string()
                .into_string()
                .map(Some)
                .map_err(|_| AppError::InvalidModel)
        };
        let mut config = OfflineTtsConfig::default();
        config.model.supertonic = OfflineTtsSupertonicModelConfig {
            duration_predictor: path(DURATION_PREDICTOR)?,
            text_encoder: path(TEXT_ENCODER)?,
            vector_estimator: path(VECTOR_ESTIMATOR)?,
            vocoder: path(VOCODER)?,
            tts_json: path(TTS)?,
            unicode_indexer: path(UNICODE_INDEXER)?,
            voice_style: path(VOICE)?,
        };
        let engine = sherpa::create(config)?;
        if engine.num_speakers() <= DANIEL_SID {
            return Err(AppError::InvalidModel);
        }
        Ok(Self(engine))
    }
}

impl TtsEngine for Supertonic {
    fn synthesize(&self, text: &str) -> AppResult<Pcm> {
        sherpa::generate(&self.0, text, &generation_config())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daniel_uses_russian_text_and_speaker_nine() {
        let config = generation_config();
        assert_eq!(config.sid, 9);
        assert_eq!(config.extra.unwrap()["lang"], "ru");
        assert!(config.phoneme_codepoints.is_none());
        assert!(config.tokens.is_none());
    }
}
