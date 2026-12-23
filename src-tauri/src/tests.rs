use crate::{
    audio::{AudioDevices, AudioOutput, AudioService, OutputRoute, Pcm},
    error::{AppError, AppResult},
    infrastructure::{FileVoiceRepository, audio::DeviceOutput},
    settings::SettingsStore,
    speech::{SpeechService, TtsEngine},
    voices::{VoiceId, VoiceRepository, VoiceService},
};
use std::{
    path::Path,
    sync::{
        Arc,
        mpsc::{Sender, channel},
    },
    time::Duration,
};

struct TestVoices;
struct TestEngine(VoiceId);
impl TtsEngine for TestEngine {
    fn synthesize(&self, text: &str) -> AppResult<Pcm> {
        Ok(Pcm {
            rate: 22050,
            samples: vec![self.0 as u8 as f32, text.len() as f32],
        })
    }
}
impl VoiceRepository for TestVoices {
    fn installed(&self, id: VoiceId) -> bool {
        id != VoiceId::Ruslan
    }
    fn download_bytes(&self, _: VoiceId) -> u64 {
        0
    }
    fn install(&self, _: VoiceId, _: &dyn Fn(u64)) -> AppResult<()> {
        Err(AppError::DownloadFailed)
    }
    fn load(&self, id: VoiceId) -> AppResult<Arc<dyn TtsEngine>> {
        match id {
            VoiceId::Ruslan => Err(AppError::NotInstalled),
            VoiceId::Irina => Err(AppError::InvalidModel),
            _ => Ok(Arc::new(TestEngine(id))),
        }
    }
}

struct TestOutput(Sender<(OutputRoute, Vec<f32>)>);

const CABLE_IN: &str = "CABLE Input (VB-Audio Virtual Cable)";
const CABLE_OUT: &str = "CABLE Output (VB-Audio Virtual Cable)";

fn test_devices() -> AudioDevices {
    AudioDevices::new(
        vec!["Speakers".into(), "Headphones".into(), CABLE_IN.into()],
        &["Microphone (USB)".into(), CABLE_OUT.into()],
        Some("Speakers".into()),
    )
}

impl AudioOutput for TestOutput {
    fn devices(&self) -> AppResult<AudioDevices> {
        Ok(test_devices())
    }
    fn sample(&self, id: VoiceId) -> AppResult<Pcm> {
        TestEngine(id).synthesize("Образец")
    }
    fn play(&self, pcm: Pcm, route: &OutputRoute, cancelled: &dyn Fn() -> bool) -> AppResult<()> {
        self.0.send((route.clone(), pcm.samples.clone())).unwrap();
        if pcm.samples[1] == "Стой".len() as f32 {
            while !cancelled() {
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        Ok(())
    }
}

#[test]
fn selection_is_explicit_persistent_and_recovers_from_a_missing_model() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let settings = Arc::new(SettingsStore::open(file.clone()).unwrap());
    let voices = VoiceService::new(Box::new(TestVoices), settings.clone());
    assert_eq!(settings.snapshot().unwrap().voice_id, None);
    voices.select(VoiceId::Dmitri).unwrap();
    assert_eq!(voices.select(VoiceId::Ruslan), Err(AppError::NotInstalled));
    assert_eq!(voices.select(VoiceId::Irina), Err(AppError::InvalidModel));
    assert_eq!(
        voices.install(VoiceId::Ruslan, &|_| {}),
        Err(AppError::DownloadFailed)
    );
    assert_eq!(settings.snapshot().unwrap().voice_id, Some(VoiceId::Dmitri));
    assert_eq!(
        SettingsStore::open(file)
            .unwrap()
            .snapshot()
            .unwrap()
            .voice_id,
        Some(VoiceId::Dmitri)
    );
    settings
        .update(|s| s.voice_id = Some(VoiceId::Ruslan))
        .unwrap();
    voices.warm_up().unwrap();
    assert_eq!(settings.snapshot().unwrap().voice_id, None);
    assert!(voices.list().unwrap().iter().all(|voice| !voice.selected));
}

#[test]
fn preview_is_local_even_in_call_only_mode() {
    let dir = tempfile::tempdir().unwrap();
    let settings = Arc::new(SettingsStore::open(dir.path().join("settings.json")).unwrap());
    let (sent, rx) = channel();
    let audio = AudioService::new(Arc::new(TestOutput(sent)), settings.clone());
    assert_eq!(
        audio.configure(OutputRoute {
            local: false,
            ..OutputRoute::default()
        }),
        Err(AppError::OutputUnavailable)
    );
    assert_eq!(
        audio.configure(OutputRoute {
            microphone: Some("Microphone (USB)".into()),
            ..OutputRoute::default()
        }),
        Err(AppError::MicrophoneUnavailable)
    );
    audio
        .configure(OutputRoute {
            microphone: Some(CABLE_OUT.into()),
            playback: Some("Headphones".into()),
            local: false,
        })
        .unwrap();
    audio.preview(VoiceId::Irina, audio.stop_preview()).unwrap();
    let (route, _) = rx.recv().unwrap();
    assert!(route.local && route.microphone.is_none());
    assert_eq!(route.playback.as_deref(), Some("Headphones"));
    assert!(!settings.snapshot().unwrap().output.local);
}

#[test]
fn output_ipc_lists_recording_names_separately_from_playback() {
    let dir = tempfile::tempdir().unwrap();
    let settings = Arc::new(SettingsStore::open(dir.path().join("settings.json")).unwrap());
    let (sent, _) = channel();
    let audio = AudioService::new(Arc::new(TestOutput(sent)), settings);
    let response = serde_json::to_value(audio.list().unwrap()).unwrap();
    assert_eq!(
        response,
        serde_json::json!({
            "devices": ["Headphones", "Speakers"],
            "defaultDevice": "Speakers",
            "microphones": [{ "name": CABLE_OUT, "output": CABLE_IN }],
            "output": { "playback": null, "microphone": null, "local": true }
        })
    );
    assert_eq!(
        serde_json::to_value(AppError::MicrophoneUnavailable).unwrap(),
        "MICROPHONE_UNAVAILABLE"
    );
}

#[test]
fn recording_endpoint_routes_speech_to_its_cable_and_selected_monitor() {
    let devices = test_devices();
    assert_eq!(devices.devices, ["Headphones", "Speakers"]);
    assert_eq!(devices.microphones.len(), 1);
    assert_eq!(devices.microphones[0].name, CABLE_OUT);
    let mut route = OutputRoute::default();
    assert_eq!(devices.targets(&route).unwrap(), ["Speakers"]);
    route.microphone = Some(CABLE_OUT.into());
    assert_eq!(devices.targets(&route).unwrap(), ["Speakers", CABLE_IN]);
    route.playback = Some("Headphones".into());
    assert_eq!(devices.targets(&route).unwrap(), ["Headphones", CABLE_IN]);
    route.local = false;
    assert_eq!(devices.targets(&route).unwrap(), [CABLE_IN]);
    route.local = true;
    route.playback = Some(CABLE_IN.into());
    assert_eq!(devices.targets(&route), Err(AppError::OutputUnavailable));
}

#[test]
fn cable_disconnect_or_ambiguous_names_never_reroute_speech() {
    let route = OutputRoute {
        microphone: Some(CABLE_OUT.into()),
        ..OutputRoute::default()
    };
    for (outputs, inputs) in [
        (vec![CABLE_IN], vec![]),
        (vec![], vec![CABLE_OUT]),
        (vec![CABLE_IN, CABLE_IN], vec![CABLE_OUT]),
        (vec![CABLE_IN], vec![CABLE_OUT, CABLE_OUT]),
    ] {
        let mut names: Vec<_> = outputs.into_iter().map(String::from).collect();
        names.push("Speakers".into());
        let inputs: Vec<_> = inputs.into_iter().map(String::from).collect();
        let devices = AudioDevices::new(names, &inputs, Some("Speakers".into()));
        assert!(devices.microphones.is_empty());
        assert_eq!(
            devices.targets(&route),
            Err(AppError::MicrophoneUnavailable)
        );
    }
}

#[test]
fn only_standard_vb_cable_is_available_for_calls() {
    let outputs = [
        "CABLE Input",
        "CABLE In 16 Ch (VB-Audio Virtual Cable)",
        "CABLE-A Input (VB-Audio Cable A)",
        "BlackHole 2ch",
        "CABLE Input (Other)",
        "Headphones",
    ];
    let inputs = [
        "CABLE Output",
        "Microphone (USB)",
        "CABLE-A Output (VB-Audio Cable A)",
        "BlackHole 2ch",
        "CABLE Output (Other)",
    ];
    let devices = AudioDevices::new(
        outputs.map(String::from).to_vec(),
        &inputs.map(String::from),
        None,
    );
    assert_eq!(devices.devices, ["Headphones"]);
    assert_eq!(devices.microphones.len(), 1);
    assert_eq!(devices.microphones[0].name, "CABLE Output");
    assert_eq!(devices.microphones[0].output, "CABLE Input");
}

#[test]
fn matches_numbered_windows_endpoints_and_shared_cable_names() {
    for (output, input) in [
        (
            "CABLE Input (2- VB-Audio Virtual Cable)",
            "CABLE Output (2- VB-Audio Virtual Cable)",
        ),
        ("VB-Cable", "VB-Cable"),
    ] {
        let devices = AudioDevices::new(vec![output.into()], &[input.into()], None);
        let route = OutputRoute {
            microphone: Some(input.into()),
            local: false,
            playback: None,
        };
        assert_eq!(devices.targets(&route).unwrap(), [output]);
        assert!(devices.devices.is_empty());
    }
}

#[test]
fn virtual_system_default_does_not_leak_previews_into_calls() {
    let devices = AudioDevices::new(
        vec![CABLE_IN.into()],
        &[CABLE_OUT.into()],
        Some(CABLE_IN.into()),
    );
    assert_eq!(
        devices.targets(&OutputRoute::default()),
        Err(AppError::OutputUnavailable)
    );
    let route = OutputRoute {
        local: false,
        microphone: Some(CABLE_OUT.into()),
        ..OutputRoute::default()
    };
    assert_eq!(devices.targets(&route).unwrap(), [CABLE_IN]);
}

#[test]
fn restores_recording_selection_and_reads_legacy_routes() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let (sent, _) = channel();
    let settings = Arc::new(SettingsStore::open(file.clone()).unwrap());
    let audio = AudioService::new(Arc::new(TestOutput(sent)), settings);
    let output = OutputRoute {
        local: true,
        microphone: Some(CABLE_OUT.into()),
        playback: Some("Headphones".into()),
    };
    audio.configure(output.clone()).unwrap();
    assert_eq!(
        SettingsStore::open(file)
            .unwrap()
            .snapshot()
            .unwrap()
            .output,
        output
    );
    let legacy: OutputRoute = serde_json::from_value(serde_json::json!({
        "device": CABLE_IN, "local": false
    }))
    .unwrap();
    assert_eq!(test_devices().targets(&legacy).unwrap(), [CABLE_IN]);
    let old_headphones: OutputRoute = serde_json::from_value(serde_json::json!({
        "device": "Headphones", "local": false
    }))
    .unwrap();
    assert_eq!(
        test_devices().targets(&old_headphones).unwrap(),
        ["Headphones"]
    );
}

#[test]
fn stop_discards_pending_audio_and_the_next_message_uses_the_new_voice() {
    let dir = tempfile::tempdir().unwrap();
    let settings = Arc::new(SettingsStore::open(dir.path().join("settings.json")).unwrap());
    let voices = Arc::new(VoiceService::new(Box::new(TestVoices), settings.clone()));
    voices.select(VoiceId::Denis).unwrap();
    let (sent, rx) = channel();
    let service = SpeechService::new(voices.clone(), settings, Arc::new(TestOutput(sent))).unwrap();
    let timeout = Duration::from_secs(3);
    assert_eq!(
        service.enqueue(" ".into(), |_| {}),
        Err(AppError::InvalidText)
    );
    service.enqueue("Стой".into(), |_| {}).unwrap();
    assert_eq!(
        rx.recv_timeout(timeout).unwrap().1[0],
        VoiceId::Denis as u8 as f32
    );
    service.enqueue("Отменить".into(), |_| {}).unwrap();
    service.stop();
    voices.select(VoiceId::Dmitri).unwrap();
    let (done, completed) = channel();
    service
        .enqueue("Привет! Андрей.".into(), move |result| {
            done.send(result).unwrap()
        })
        .unwrap();
    for phrase in ["Привет!", "Андрей."] {
        assert_eq!(
            rx.recv_timeout(timeout).unwrap().1,
            vec![VoiceId::Dmitri as u8 as f32, phrase.len() as f32]
        );
    }
    completed.recv_timeout(timeout).unwrap().unwrap();
}

#[test]
fn failed_settings_write_does_not_change_the_active_voice() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let settings = Arc::new(SettingsStore::open(file.clone()).unwrap());
    let voices = VoiceService::new(Box::new(TestVoices), settings.clone());
    settings
        .update(|s| s.voice_id = Some(VoiceId::Denis))
        .unwrap();
    voices.warm_up().unwrap();
    std::fs::rename(&file, dir.path().join("previous.json")).unwrap();
    std::fs::create_dir(file).unwrap();
    assert_eq!(voices.select(VoiceId::Dmitri), Err(AppError::Storage));
    assert_eq!(settings.snapshot().unwrap().voice_id, Some(VoiceId::Denis));
}

#[test]
#[ignore = "Requires a local audio device"]
fn silent_local_playback() {
    let output = DeviceOutput(Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/samples"));
    let mut pcm = output.sample(VoiceId::Denis).unwrap();
    pcm.samples.fill(0.0);
    output
        .play(pcm, &OutputRoute::default(), &|| false)
        .unwrap();
}

#[test]
fn first_launch_has_no_selected_voice_and_never_downloads_on_enter() {
    let dir = tempfile::tempdir().unwrap();
    let repo = FileVoiceRepository::new(dir.path().join("voices"));
    let settings = Arc::new(SettingsStore::open(dir.path().join("settings.json")).unwrap());
    let voices = Arc::new(VoiceService::new(Box::new(repo), settings.clone()));
    voices.warm_up().unwrap();
    let catalog = voices.list().unwrap();
    assert_eq!(catalog.len(), 5);
    let daniel = catalog
        .iter()
        .find(|voice| voice.id == VoiceId::Daniel)
        .unwrap();
    assert_eq!(daniel.download_bytes, 128774318);
    assert_eq!(serde_json::to_value(daniel).unwrap()["id"], "daniel");
    assert!(
        catalog
            .iter()
            .all(|voice| !voice.selected && !voice.installed && voice.download_bytes > 0)
    );
    assert_eq!(voices.select(VoiceId::Denis), Err(AppError::NotInstalled));
    assert_eq!(voices.select(VoiceId::Daniel), Err(AppError::NotInstalled));
    let (sent, _) = channel();
    let service = SpeechService::new(voices, settings, Arc::new(TestOutput(sent))).unwrap();
    assert_eq!(
        service.enqueue("Привет!".into(), |_| {}),
        Err(AppError::NotInstalled)
    );
    assert!(!dir.path().join("voices").exists());
}

#[test]
fn all_previews_decode_offline_without_models() {
    let resources = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources");
    let output = DeviceOutput(resources.join("samples"));
    for id in VoiceId::ALL {
        let sample = output.sample(id).unwrap();
        assert_eq!(
            sample.rate,
            if id == VoiceId::Daniel { 44100 } else { 22050 }
        );
        assert!(sample.samples.len() > 10000);
        assert!(sample.samples.iter().any(|value| value.abs() > 0.01));
    }
}

#[test]
#[ignore = "Downloads ~379 MiB of Piper and Supertonic 3 models"]
fn download_select_and_synthesize_all_voices() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let settings = Arc::new(SettingsStore::open(file.clone()).unwrap());
    let voices = VoiceService::new(
        Box::new(FileVoiceRepository::new(dir.path().join("voices"))),
        settings.clone(),
    );
    for voice in voices.list().unwrap() {
        let id = voice.id;
        let previous = settings.snapshot().unwrap().voice_id;
        let bytes = std::cell::Cell::new(0);
        voices.install(id, &|n| bytes.set(n)).unwrap();
        assert_eq!(bytes.get(), voice.download_bytes);
        assert_eq!(settings.snapshot().unwrap().voice_id, previous);
        voices.select(id).unwrap();
        assert_eq!(
            SettingsStore::open(file.clone())
                .unwrap()
                .snapshot()
                .unwrap()
                .voice_id,
            Some(id)
        );
        let pcm = voices
            .engine(id)
            .unwrap()
            .synthesize("Проверка звука.")
            .unwrap();
        assert_eq!(pcm.rate, if id == VoiceId::Daniel { 44100 } else { 22050 });
        assert!(pcm.samples.len() > 4000 && pcm.samples.iter().any(|x| x.abs() > 0.01));
    }
}
