use crate::{
    audio::Pcm,
    error::{AppError, AppResult},
};
use sherpa_onnx::{GenerationConfig, OfflineTts, OfflineTtsConfig};

pub(super) fn create(mut config: OfflineTtsConfig) -> AppResult<OfflineTts> {
    config.model.num_threads = 2;
    config.model.provider = Some("cpu".into());
    config.max_num_sentences = 1;
    config.silence_scale = 1.0;
    OfflineTts::create(&config).ok_or(AppError::InvalidModel)
}

pub(super) fn generate(
    engine: &OfflineTts,
    text: &str,
    config: &GenerationConfig,
) -> AppResult<Pcm> {
    let audio = engine
        .generate_with_config(text, config, None::<fn(&[f32], f32) -> bool>)
        .ok_or(AppError::Synthesis)?;
    if audio.samples().is_empty() || audio.sample_rate() <= 0 {
        return Err(AppError::Synthesis);
    }
    Ok(Pcm {
        samples: audio.samples().to_vec(),
        rate: audio.sample_rate() as u32,
    })
}
