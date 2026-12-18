use super::routing::{AudioDevices, recording_name};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SavedRoute")]
pub struct OutputRoute {
    pub local: bool,
    pub playback: Option<String>,
    pub microphone: Option<String>,
}

impl Default for OutputRoute {
    fn default() -> Self {
        Self {
            local: true,
            playback: None,
            microphone: None,
        }
    }
}

#[derive(Deserialize)]
struct SavedRoute {
    local: bool,
    playback: Option<String>,
    microphone: Option<String>,
    device: Option<String>,
}

impl From<SavedRoute> for OutputRoute {
    fn from(route: SavedRoute) -> Self {
        if let Some(device) = route.device {
            return match recording_name(&device) {
                Some(microphone) => Self {
                    local: route.local,
                    microphone: Some(microphone),
                    ..Self::default()
                },
                None => Self {
                    playback: Some(device),
                    ..Self::default()
                },
            };
        }
        Self {
            local: route.local,
            playback: route.playback,
            microphone: route.microphone,
        }
    }
}

#[derive(Serialize)]
pub struct OutputDto {
    #[serde(flatten)]
    pub devices: AudioDevices,
    pub output: OutputRoute,
}
