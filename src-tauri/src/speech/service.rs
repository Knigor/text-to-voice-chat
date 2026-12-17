use crate::{
    audio::{AudioOutput, OutputRoute, Pcm},
    error::{AppError, AppResult},
    settings::SettingsStore,
    voices::{VoiceId, VoiceService},
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{Receiver, SyncSender, TrySendError, sync_channel},
    },
    thread,
};

pub trait TtsEngine: Send + Sync {
    fn synthesize(&self, text: &str) -> AppResult<Pcm>;
}

struct Job {
    text: String,
    voice: VoiceId,
    output: OutputRoute,
    generation: u64,
    complete: Box<dyn FnOnce(AppResult<()>) + Send>,
}

struct Playback {
    job: Job,
    chunks: Receiver<AppResult<Pcm>>,
}

pub struct SpeechService {
    settings: Arc<SettingsStore>,
    jobs: SyncSender<Job>,
    generation: Arc<AtomicU64>,
}

fn phrases(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    for sentence in text.split_inclusive(['.', '!', '?', '\n', '…']) {
        let mut rest = sentence.trim();
        while let Some((limit, _)) = rest.char_indices().nth(240) {
            let at = rest[..limit].rfind(char::is_whitespace).unwrap_or(limit);
            parts.push(&rest[..at]);
            rest = rest[at..].trim_start();
        }
        if rest.chars().any(char::is_alphanumeric) {
            parts.push(rest);
        }
    }
    parts
}

impl SpeechService {
    pub fn new(
        voices: Arc<VoiceService>,
        settings: Arc<SettingsStore>,
        output: Arc<dyn AudioOutput>,
    ) -> AppResult<Self> {
        let (jobs, incoming) = sync_channel::<Job>(64);
        let (ready, playback) = sync_channel::<Playback>(1);
        let generation = Arc::new(AtomicU64::default());
        let current = generation.clone();
        thread::Builder::new().name("tts".into()).spawn(move || {
            let _ = voices.warm_up();
            for job in incoming {
                if current.load(Ordering::SeqCst) != job.generation {
                    (job.complete)(Ok(()));
                    continue;
                }
                let voice = job.voice;
                let epoch = job.generation;
                let text = job.text.clone();
                let (send, chunks) = sync_channel(1);
                if ready.send(Playback { job, chunks }).is_err() {
                    break;
                }
                let engine = match voices.engine(voice) {
                    Ok(engine) => engine,
                    Err(error) => {
                        let _ = send.send(Err(error));
                        continue;
                    }
                };
                for part in phrases(&text) {
                    if current.load(Ordering::SeqCst) != epoch {
                        break;
                    }
                    let result = engine.synthesize(part);
                    let failed = result.is_err();
                    if send.send(result).is_err() || failed {
                        break;
                    }
                }
            }
        })?;
        let current = generation.clone();
        thread::Builder::new()
            .name("playback".into())
            .spawn(move || {
                for Playback { job, chunks } in playback {
                    let cancelled = || current.load(Ordering::SeqCst) != job.generation;
                    let mut status = Ok(());
                    for chunk in chunks {
                        if cancelled() {
                            break;
                        }
                        status = chunk.and_then(|pcm| output.play(pcm, &job.output, &cancelled));
                        if status.is_err() {
                            break;
                        }
                    }
                    (job.complete)(status);
                }
            })?;
        Ok(Self {
            settings,
            jobs,
            generation,
        })
    }

    pub fn enqueue(
        &self,
        text: String,
        complete: impl FnOnce(AppResult<()>) + Send + 'static,
    ) -> AppResult<()> {
        if text.contains('\0')
            || text.chars().count() > 4096
            || !text.chars().any(char::is_alphanumeric)
        {
            return Err(AppError::InvalidText);
        }
        let generation = self.generation.load(Ordering::SeqCst);
        let settings = self.settings.snapshot()?;
        self.jobs
            .try_send(Job {
                text,
                voice: settings.voice_id.ok_or(AppError::NotInstalled)?,
                output: settings.output,
                generation,
                complete: Box::new(complete),
            })
            .map_err(|err| match err {
                TrySendError::Full(_) => AppError::Busy,
                TrySendError::Disconnected(_) => AppError::Worker,
            })
    }

    pub fn stop(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
    }
}
