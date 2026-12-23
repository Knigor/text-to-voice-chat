use super::VoiceId;
use crate::{error::AppResult, speech::TtsEngine};
use std::sync::Arc;

pub trait VoiceRepository: Send + Sync {
    fn installed(&self, id: VoiceId) -> bool;
    fn download_bytes(&self, id: VoiceId) -> u64;
    fn install(&self, id: VoiceId, progress: &dyn Fn(u64)) -> AppResult<()>;
    fn load(&self, id: VoiceId) -> AppResult<Arc<dyn TtsEngine>>;
}
