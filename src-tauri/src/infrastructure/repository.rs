use super::{downloader, piper::Piper};
use crate::{
    error::{AppError, AppResult},
    speech::TtsEngine,
    voices::{VoiceId, VoiceRepository},
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct FileVoiceRepository {
    bundled: PathBuf,
    downloaded: PathBuf,
}

impl FileVoiceRepository {
    pub fn new(bundled: PathBuf, downloaded: PathBuf) -> Self {
        Self {
            bundled,
            downloaded,
        }
    }

    fn folder(&self, id: VoiceId) -> PathBuf {
        let root = if id == VoiceId::Denis {
            &self.bundled
        } else {
            &self.downloaded
        };
        root.join(id.key())
    }
}

fn verify(path: &Path, expected: &str) -> AppResult<()> {
    let mut file = File::open(path).map_err(|_| AppError::NotInstalled)?;
    let mut sha = Sha256::new();
    let mut buf = vec![0; 65536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    if hex::encode(sha.finalize()) != expected {
        return Err(AppError::InvalidModel);
    }
    Ok(())
}

fn verify_voice(folder: &Path, id: VoiceId) -> AppResult<(PathBuf, PathBuf)> {
    let model = folder.join(format!("ru_RU-{}-medium.onnx", id.key()));
    let tokens = folder.join("tokens.txt");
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
    };
    verify(&tokens, token_hash)?;
    verify(&model, model_hash)?;
    Ok((model, tokens))
}

impl VoiceRepository for FileVoiceRepository {
    fn installed(&self, id: VoiceId) -> bool {
        verify_voice(&self.folder(id), id).is_ok()
    }
    fn download_bytes(&self, id: VoiceId) -> u64 {
        downloader::spec(id).map_or(0, |archive| archive.bytes)
    }
    fn install(&self, id: VoiceId, progress: &dyn Fn(u8)) -> AppResult<()> {
        if id == VoiceId::Denis {
            return Err(AppError::InvalidModel);
        }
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
        let (model, tokens) = verify_voice(&self.folder(id), id)?;
        Ok(Arc::new(Piper::open(&model, &tokens)?))
    }
}
