use crate::{
    audio::{AudioDevices, AudioOutput, OutputRoute, Pcm},
    error::{AppError, AppResult},
    voices::VoiceId,
};
use rodio::{
    Decoder, OutputStreamBuilder, Sink, Source,
    buffer::SamplesBuffer,
    cpal::{
        self,
        traits::{DeviceTrait, HostTrait},
    },
};
use std::{
    fs::File,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

pub struct DeviceOutput(pub PathBuf);

struct Inventory {
    devices: AudioDevices,
    outputs: Vec<(String, cpal::Device)>,
}

impl Inventory {
    fn scan(include_inputs: bool) -> AppResult<Self> {
        let host = cpal::default_host();
        let outputs: Vec<_> = host
            .output_devices()
            .map_err(|_| AppError::OutputUnavailable)?
            .filter_map(|device| Some((device.name().ok()?, device)))
            .collect();
        let inputs = if include_inputs {
            host.input_devices()
                .into_iter()
                .flatten()
                .filter_map(|device| device.name().ok())
                .collect()
        } else {
            Vec::new()
        };
        let default = host
            .default_output_device()
            .and_then(|device| device.name().ok());
        let names = outputs.iter().map(|(name, _)| name.clone()).collect();
        Ok(Self {
            devices: AudioDevices::new(names, &inputs, default),
            outputs,
        })
    }

    fn resolve(&self, targets: Vec<&str>) -> AppResult<Vec<cpal::Device>> {
        targets
            .into_iter()
            .map(|target| {
                self.outputs
                    .iter()
                    .find(|(name, _)| name == target)
                    .map(|(_, device)| device.clone())
                    .ok_or(AppError::OutputUnavailable)
            })
            .collect()
    }
}

impl AudioOutput for DeviceOutput {
    fn devices(&self) -> AppResult<AudioDevices> {
        Ok(Inventory::scan(true)?.devices)
    }

    fn sample(&self, id: VoiceId) -> AppResult<Pcm> {
        let file = File::open(self.0.join(format!("{}.wav", id.key())))?;
        let source = Decoder::try_from(file).map_err(|_| AppError::Storage)?;
        if source.channels() != 1 {
            return Err(AppError::Storage);
        }
        Ok(Pcm {
            rate: source.sample_rate(),
            samples: source.collect(),
        })
    }

    fn play(&self, pcm: Pcm, route: &OutputRoute, cancelled: &dyn Fn() -> bool) -> AppResult<()> {
        if cancelled() {
            return Ok(());
        }
        let failed = Arc::new(AtomicBool::default());
        let mut streams = Vec::new();
        let inventory = Inventory::scan(route.microphone.is_some())?;
        let targets = inventory.devices.targets(route)?;
        for device in inventory.resolve(targets)? {
            let error = failed.clone();
            let mut stream = OutputStreamBuilder::from_device(device)
                .map_err(|_| AppError::OutputUnavailable)?
                .with_error_callback(move |_| error.store(true, Ordering::Relaxed))
                .open_stream()
                .map_err(|_| AppError::OutputUnavailable)?;
            stream.log_on_drop(false);
            streams.push(stream);
        }
        let source = SamplesBuffer::new(1, pcm.rate, pcm.samples);
        let sinks: Vec<_> = streams
            .iter()
            .map(|stream| Sink::connect_new(stream.mixer()))
            .collect();
        if cancelled() {
            return Ok(());
        }
        for sink in &sinks {
            sink.append(source.clone());
        }
        while sinks.iter().any(|sink| !sink.empty()) {
            if cancelled() {
                return Ok(());
            }
            if failed.load(Ordering::Relaxed) {
                return Err(AppError::OutputUnavailable);
            }
            thread::sleep(Duration::from_millis(10));
        }
        thread::sleep(Duration::from_millis(50));
        Ok(())
    }
}
