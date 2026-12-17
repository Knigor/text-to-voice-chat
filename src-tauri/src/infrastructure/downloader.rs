use crate::{
    error::{AppError, AppResult},
    voices::VoiceId,
};
use bzip2::read::BzDecoder;
use reqwest::blocking::Client;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, Write},
    path::Path,
    time::Duration,
};

pub struct ArchiveSpec {
    pub bytes: u64,
    sha256: &'static str,
}

pub fn spec(id: VoiceId) -> ArchiveSpec {
    let (bytes, sha256) = match id {
        VoiceId::Denis => (
            67190991,
            "efa4c18e0b5e32b81d1b6df36b9d312831e5d545200e27848ef926a4cd930300",
        ),
        VoiceId::Dmitri => (
            67188551,
            "c86d0803737de13d441923ff3b3f309482fab8d7af3ec85949942809eb9a3660",
        ),
        VoiceId::Irina => (
            67153308,
            "1fc0f54e5e084fe287c07909f2f6e0ba6d857864cf800e3ab80286a4e8233008",
        ),
        VoiceId::Ruslan => (
            67210684,
            "0690b1cad01f86e8db9ba988af24898bdc1af774e23cb2e46b9c730269b6fd83",
        ),
    };
    ArchiveSpec { bytes, sha256 }
}

pub fn download(id: VoiceId, dir: &Path, progress: &dyn Fn(u8)) -> AppResult<()> {
    let spec = spec(id);
    let name = format!("vits-piper-ru_RU-{}-medium", id.key());
    let url = format!(
        "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/{name}.tar.bz2"
    );
    let response = Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(360))
        .build()
        .and_then(|client| client.get(url).send())
        .and_then(|response| response.error_for_status())
        .map_err(|_| AppError::DownloadFailed)?;
    let mut temp = tempfile::tempfile_in(dir)?;
    copy_verified(response, &mut temp, &spec, progress)?;
    temp.rewind()?;
    unpack(temp, id, dir)?;
    Ok(())
}

fn copy_verified(
    mut src: impl Read,
    mut dst: impl Write,
    spec: &ArchiveSpec,
    progress: &dyn Fn(u8),
) -> AppResult<()> {
    let mut hash = Sha256::new();
    let mut read = 0;
    let mut percent = 0;
    let mut buf = vec![0; 65536];
    loop {
        let n = src.read(&mut buf).map_err(|_| AppError::DownloadFailed)?;
        if n == 0 {
            break;
        }
        read += n as u64;
        if read > spec.bytes {
            return Err(AppError::InvalidModel);
        }
        hash.update(&buf[..n]);
        dst.write_all(&buf[..n])?;
        let next = (read * 100 / spec.bytes) as u8;
        if next > percent {
            progress(next);
            percent = next;
        }
    }
    if read != spec.bytes || hex::encode(hash.finalize()) != spec.sha256 {
        return Err(AppError::InvalidModel);
    }
    Ok(())
}

fn unpack(file: File, id: VoiceId, dir: &Path) -> AppResult<()> {
    let base = format!("ru_RU-{}-medium", id.key());
    let source = format!("vits-piper-{base}");
    let names = [
        format!("{base}.onnx"),
        "tokens.txt".into(),
        "MODEL_CARD".into(),
    ];
    let mut archive = tar::Archive::new(BzDecoder::new(file));
    for entry in archive.entries()? {
        let mut entry = entry?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry.path()?;
        let Some(name) = names
            .iter()
            .find(|name| path == Path::new(&source).join(name))
        else {
            continue;
        };
        if entry.size() > 70_000_000 {
            return Err(AppError::InvalidModel);
        }
        let mut dest = fs::File::create_new(dir.join(name))?;
        io::copy(&mut entry, &mut dest)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_truncated_oversized_and_modified_content() {
        let spec = ArchiveSpec {
            bytes: 3,
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        };
        let mut bytes = vec![];
        copy_verified(&b"abc"[..], &mut bytes, &spec, &|_| {}).unwrap();
        assert_eq!(bytes, b"abc");
        for bad in [&b"ab"[..], &b"abcd"[..], &b"abd"[..]] {
            assert_eq!(
                copy_verified(bad, io::sink(), &spec, &|_| {}),
                Err(AppError::InvalidModel)
            );
        }
    }
}
