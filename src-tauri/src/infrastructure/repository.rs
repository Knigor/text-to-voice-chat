use super::{
    downloader,
    piper::{self, Piper},
    supertonic::{self, Supertonic},
};
use crate::{
    error::{AppError, AppResult},
    speech::TtsEngine,
    voices::{VoiceId, VoiceRepository},
};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct FileVoiceRepository {
    downloaded: PathBuf,
}

impl FileVoiceRepository {
    pub fn new(downloaded: PathBuf) -> Self {
        Self { downloaded }
    }

    fn folder(&self, id: VoiceId) -> PathBuf {
        self.downloaded.join(id.key())
    }
}

fn verify(path: &Path, expected: &str) -> AppResult<()> {
    let file = File::open(path).map_err(|_| AppError::NotInstalled)?;
    downloader::verify_sha256(file, expected)
}

fn verify_voice(folder: &Path, id: VoiceId) -> AppResult<()> {
    let common = "2619c1a9de1bcf928162f40c583caf39368cfd6b2340c7bcad51dc634411ec36";
    let (model_hash, token_hash) = match id {
        VoiceId::Denis => (
            "75c9f1117d5e4a620a20cb665408adc0828699f4a7a2eb44a233f8c34096be04",
            common,
        ),
        VoiceId::Dmitri => (
            "f98e751ed00b34b3e1b09ff8c3a7cfbd620fc24777e500e1605e10e7bbb86ea2",
            common,
        ),
        VoiceId::Irina => (
            "44c31fdb9de753d25380b558effb84f250d98acb2cc0971fea78ec40eda98cdd",
            "da19d3f9a439574f66c072baafced1d1c79f42d8c5981619ea9274a7ab0dbba5",
        ),
        VoiceId::Ruslan => (
            "3cb25352186ef2ae116f994ca4a06444a07c11187c8aa1c9e3e64aafea99b054",
            "87c8ef66eae5473ed0cc0366b3964c736ca6c5f676c979522ea31234e47430b9",
        ),
        VoiceId::Daniel => {
            for (name, _, hash) in supertonic::FILES {
                verify(&folder.join(name), hash)?;
            }
            return Ok(());
        }
    };
    verify(&folder.join("tokens.txt"), token_hash)?;
    verify(&folder.join(piper::model_name(id)), model_hash)
}

impl VoiceRepository for FileVoiceRepository {
    fn installed(&self, id: VoiceId) -> bool {
        verify_voice(&self.folder(id), id).is_ok()
    }
    fn download_bytes(&self, id: VoiceId) -> u64 {
        downloader::spec(id).bytes
    }
    fn install(&self, id: VoiceId, progress: &dyn Fn(u64)) -> AppResult<()> {
        fs::create_dir_all(&self.downloaded)?;
        let temp = tempfile::tempdir_in(&self.downloaded)?;
        let stage = temp.path().join("model");
        fs::create_dir(&stage)?;
        downloader::download(id, &stage, progress)?;
        verify_voice(&stage, id)?;
        let dest = self.folder(id);
        let old = temp.path().join("old");
        if dest.exists() {
            if self.installed(id) {
                return Ok(());
            }
            fs::rename(&dest, &old)?;
        }
        if let Err(err) = fs::rename(&stage, &dest) {
            if old.exists() && fs::rename(&old, &dest).is_err() {
                let _ = temp.keep();
            }
            return Err(err.into());
        }
        Ok(())
    }
    fn load(&self, id: VoiceId) -> AppResult<Arc<dyn TtsEngine>> {
        let folder = self.folder(id);
        verify_voice(&folder, id)?;
        match id {
            VoiceId::Daniel => Ok(Arc::new(Supertonic::open(&folder)?)),
            _ => {
                let model = folder.join(piper::model_name(id));
                Ok(Arc::new(Piper::open(&model, &folder.join("tokens.txt"))?))
            }
        }
    }
}
