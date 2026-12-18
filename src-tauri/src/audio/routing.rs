use super::OutputRoute;
use crate::error::{AppError, AppResult};
use serde::Serialize;

#[derive(Serialize)]
pub struct Microphone {
    pub name: String,
    pub output: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDevices {
    pub devices: Vec<String>,
    pub default_device: Option<String>,
    pub microphones: Vec<Microphone>,
}

pub(super) fn recording_name(output: &str) -> Option<String> {
    let lower = output.to_ascii_lowercase();
    if lower == "vb-cable" {
        return Some(output.to_owned());
    }
    let suffix = lower.strip_prefix("cable input")?;
    if !suffix.is_empty() {
        let device = suffix.strip_prefix(" (")?.strip_suffix(')')?;
        let name = device
            .split_once("- ")
            .filter(|(index, _)| index.parse::<u32>().is_ok())
            .map_or(device, |(_, name)| name);
        if name != "vb-audio virtual cable" {
            return None;
        }
    }
    Some(format!("CABLE Output{}", &output["CABLE Input".len()..]))
}

fn local_allowed(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    !lower.starts_with("cable input")
        && !lower.starts_with("cable in 16 ch")
        && !lower.contains("vb-audio")
        && !lower.contains("voicemeeter")
        && !lower.contains("blackhole")
        && !lower.contains("virtual audio cable")
}

impl AudioDevices {
    pub fn new(mut outputs: Vec<String>, inputs: &[String], default: Option<String>) -> Self {
        outputs.sort_by_cached_key(|name| name.to_ascii_lowercase());
        let mut devices = Vec::new();
        let mut microphones = Vec::new();
        for group in outputs.chunk_by(|a, b| a.eq_ignore_ascii_case(b)) {
            let [output] = group else { continue };
            if let Some(expected) = recording_name(output) {
                let mut matches = inputs
                    .iter()
                    .filter(|name| name.eq_ignore_ascii_case(&expected));
                if let Some(name) = matches.next()
                    && matches.next().is_none()
                {
                    microphones.push(Microphone {
                        name: name.clone(),
                        output: output.clone(),
                    });
                }
            } else if local_allowed(output) {
                devices.push(output.clone());
            }
        }
        Self {
            default_device: default.filter(|name| devices.contains(name)),
            devices,
            microphones,
        }
    }

    pub fn targets<'a>(&'a self, route: &'a OutputRoute) -> AppResult<Vec<&'a str>> {
        let mut targets = Vec::with_capacity(2);
        if route.local {
            let playback = route
                .playback
                .as_ref()
                .or(self.default_device.as_ref())
                .filter(|name| self.devices.contains(name))
                .ok_or(AppError::OutputUnavailable)?;
            targets.push(playback.as_str());
        }
        if let Some(name) = &route.microphone {
            let microphone = self
                .microphones
                .iter()
                .find(|mic| mic.name == *name)
                .ok_or(AppError::MicrophoneUnavailable)?;
            targets.push(microphone.output.as_str());
        }
        if targets.is_empty() {
            return Err(AppError::OutputUnavailable);
        }
        Ok(targets)
    }
}
