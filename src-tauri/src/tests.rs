use crate::{
    audio::{AudioOutput, AudioService, OutputRoute, Pcm},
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
    fn install(&self, _: VoiceId, _: &dyn Fn(u8)) -> AppResult<()> {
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
impl AudioOutput for TestOutput {
    fn devices(&self) -> AppResult<Vec<String>> {
        Ok(vec!["Cable".into()])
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
            device: None,
            local: false
        }),
        Err(AppError::OutputUnavailable)
    );
    assert_eq!(
        audio.configure(OutputRoute {
            device: Some("Missing".into()),
            local: false
        }),
        Err(AppError::OutputUnavailable)
    );
    audio
        .configure(OutputRoute {
            device: Some("Cable".into()),
            local: false,
        })
        .unwrap();
    audio.preview(VoiceId::Irina, audio.stop_preview()).unwrap();
    let (route, _) = rx.recv().unwrap();
    assert!(route.local && route.device.is_none());
    assert!(!settings.snapshot().unwrap().output.local);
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
    assert_eq!(catalog.len(), 4);
    assert!(
        catalog
            .iter()
            .all(|voice| !voice.selected && !voice.installed && voice.download_bytes > 0)
    );
    assert_eq!(voices.select(VoiceId::Denis), Err(AppError::NotInstalled));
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
        assert_eq!(sample.rate, 22050);
        assert!(sample.samples.len() > 10000);
    }
}

#[test]
#[ignore = "Downloads ~256 MiB of official Piper models"]
fn download_select_and_synthesize_all_voices() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("settings.json");
    let settings = Arc::new(SettingsStore::open(file.clone()).unwrap());
    let voices = VoiceService::new(
        Box::new(FileVoiceRepository::new(dir.path().join("voices"))),
        settings.clone(),
    );
    for id in VoiceId::ALL {
        let previous = settings.snapshot().unwrap().voice_id;
        let percent = std::cell::Cell::new(0);
        voices.install(id, &|n| percent.set(n)).unwrap();
        assert_eq!(percent.get(), 100);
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
        assert_eq!(pcm.rate, 22050);
        assert!(pcm.samples.len() > 4000 && pcm.samples.iter().any(|x| x.abs() > 0.01));
    }
}
