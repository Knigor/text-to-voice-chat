use super::VoiceId;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceDto {
    pub id: VoiceId,
    pub installed: bool,
    pub selected: bool,
    pub download_bytes: u64,
}
