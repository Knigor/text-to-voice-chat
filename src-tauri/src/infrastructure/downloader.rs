use super::{piper, supertonic};
use crate::{
    error::{AppError, AppResult},
    voices::VoiceId,
};
use bzip2::read::BzDecoder;
use reqwest::{
    StatusCode,
    blocking::{Client, Response},
    header::{ACCEPT_ENCODING, CONTENT_RANGE, RANGE},
};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Read, Seek, SeekFrom, Write},
    ops::Range,
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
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
        VoiceId::Daniel => (
            128774318,
            "82fa96f91c4ef8abaae3a14a3f4153facf88bed821d1f7331cec2700f432c427",
        ),
    };
    ArchiveSpec { bytes, sha256 }
}

fn archive_name(id: VoiceId) -> String {
    match id {
        VoiceId::Daniel => "sherpa-onnx-supertonic-3-tts-int8-2026-05-11".into(),
        _ => format!("vits-piper-ru_RU-{}-medium", id.key()),
    }
}

pub fn download(id: VoiceId, dir: &Path, progress: &dyn Fn(u64)) -> AppResult<()> {
    let spec = spec(id);
    let name = archive_name(id);
    let url = format!(
        "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/{name}.tar.bz2"
    );
    let client = Client::builder()
        .https_only(true)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(900))
        .build()
        .map_err(|_| AppError::DownloadFailed)?;
    let temp = tempfile::NamedTempFile::new_in(dir)?;
    fetch(&url, &temp, spec.bytes, progress, &|url, range| {
        request(&client, url, range)
    })?;
    let mut file = temp.into_file();
    verify_sha256(&mut file, spec.sha256)?;
    file.rewind()?;
    unpack(file, id, dir)
}

fn request(client: &Client, url: &str, range: Range<u64>) -> AppResult<Response> {
    let get = || client.get(url).header(ACCEPT_ENCODING, "identity");
    let response = get()
        .header(RANGE, format!("bytes={}-{}", range.start, range.end - 1))
        .send()
        .map_err(|_| AppError::DownloadFailed)?;
    if range.start == 0
        && matches!(
            response.status(),
            StatusCode::RANGE_NOT_SATISFIABLE
                | StatusCode::BAD_REQUEST
                | StatusCode::NOT_IMPLEMENTED
        )
    {
        return get().send().map_err(|_| AppError::DownloadFailed);
    }
    Ok(response)
}

fn validate(response: &Response, range: Range<u64>, total: u64) -> AppResult<()> {
    match response.status() {
        StatusCode::OK if range == (0..total) => (),
        StatusCode::PARTIAL_CONTENT => {
            let expected = format!("bytes {}-{}/{total}", range.start, range.end - 1);
            if response
                .headers()
                .get(CONTENT_RANGE)
                .and_then(|v| v.to_str().ok())
                != Some(&expected)
            {
                return Err(AppError::InvalidModel);
            }
        }
        _ => return Err(AppError::DownloadFailed),
    }
    if response
        .content_length()
        .is_some_and(|len| len > range.end - range.start)
    {
        return Err(AppError::InvalidModel);
    }
    Ok(())
}

fn fetch(
    url: &str,
    temp: &tempfile::NamedTempFile,
    total: u64,
    progress: &dyn Fn(u64),
    get: &(impl Fn(&str, Range<u64>) -> AppResult<Response> + Sync),
) -> AppResult<()> {
    const CONNECTIONS: u64 = 4;
    let mut part_size = total.div_ceil(CONNECTIONS);
    let response = get(url, 0..part_size)?;
    if response.status() == StatusCode::OK {
        part_size = total;
    }
    validate(&response, 0..part_size, total)?;
    let source = response.url().clone();
    let mut first = Some(response);
    thread::scope(|scope| {
        let (sender, receiver) = mpsc::sync_channel(32);
        for start in (0..total).step_by(part_size as usize) {
            let end = (start + part_size).min(total);
            let mut file = temp.reopen()?;
            file.seek(SeekFrom::Start(start))?;
            let sender = sender.clone();
            let mut first_response = first.take();
            let source = source.as_str();
            scope.spawn(move || {
                let mut transfer = |offset: &mut u64| {
                    let body = match first_response.take() {
                        Some(body) => body,
                        None => {
                            let body = get(source, *offset..end)?;
                            validate(&body, *offset..end, total)?;
                            body
                        }
                    };
                    write_part(body, &mut file, offset, end, &sender)
                };
                let mut offset = start;
                let mut result = transfer(&mut offset);
                if matches!(result, Err(AppError::DownloadFailed))
                    && offset < end
                    && part_size < total
                {
                    result = transfer(&mut offset);
                }
                if let Err(err) = result {
                    let _ = sender.send(Err(err));
                }
            });
        }
        drop(sender);
        let mut received = 0;
        let mut last_update = Instant::now();
        for update in receiver {
            received += update?;
            if received == total || last_update.elapsed() >= Duration::from_millis(250) {
                progress(received);
                last_update = Instant::now();
            }
        }
        if received != total {
            return Err(AppError::InvalidModel);
        }
        Ok(())
    })
}

fn write_part(
    mut src: impl Read,
    dst: &mut impl Write,
    offset: &mut u64,
    end: u64,
    sender: &mpsc::SyncSender<AppResult<u64>>,
) -> AppResult<()> {
    let mut buf = vec![0; 65536];
    loop {
        let n = src.read(&mut buf).map_err(|_| AppError::DownloadFailed)?;
        if n == 0 {
            break;
        }
        if *offset + n as u64 > end {
            return Err(AppError::InvalidModel);
        }
        dst.write_all(&buf[..n])?;
        *offset += n as u64;
        sender.send(Ok(n as u64)).map_err(|_| AppError::Worker)?;
    }
    if *offset != end {
        return Err(AppError::DownloadFailed);
    }
    Ok(())
}

pub(super) fn verify_sha256(mut src: impl Read, expected: &str) -> AppResult<()> {
    let mut hash = Sha256::new();
    let mut buf = vec![0; 65536];
    loop {
        let n = src.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
    }
    if hex::encode(hash.finalize()) != expected {
        return Err(AppError::InvalidModel);
    }
    Ok(())
}

fn unpack(file: File, id: VoiceId, dir: &Path) -> AppResult<()> {
    let source = archive_name(id);
    let piper_model = piper::model_name(id);
    let mut archive = tar::Archive::new(BzDecoder::new(file));
    for entry in archive.entries()? {
        let mut entry = entry?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry.path()?;
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if path.parent() != Some(Path::new(&source)) {
            continue;
        }
        let valid_size = match id {
            VoiceId::Daniel if matches!(name, "LICENSE" | "README.md") => entry.size() <= 100_000,
            VoiceId::Daniel => {
                let Some((_, size, _)) =
                    supertonic::FILES.iter().find(|(file, _, _)| *file == name)
                else {
                    continue;
                };
                entry.size() == *size
            }
            _ if name == piper_model || matches!(name, "tokens.txt" | "MODEL_CARD") => {
                entry.size() <= 70_000_000
            }
            _ => continue,
        };
        if !valid_size {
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
    use std::{cell::RefCell, sync::Mutex};
    use tauri::http::Response as HttpResponse;

    #[test]
    fn combines_uneven_parts_and_resumes_only_the_missing_bytes() {
        let data = b"abcdefghijk";
        let temp = tempfile::NamedTempFile::new().unwrap();
        let ranges = Mutex::new(Vec::new());
        let progress = RefCell::new(Vec::new());
        fetch(
            "",
            &temp,
            11,
            &|n| progress.borrow_mut().push(n),
            &|_, range| {
                ranges.lock().unwrap().push(range.clone());
                let end = if range.start == 3 { 4 } else { range.end };
                Ok(HttpResponse::builder()
                    .status(206)
                    .header(
                        CONTENT_RANGE,
                        format!("bytes {}-{}/11", range.start, range.end - 1),
                    )
                    .body(&data[range.start as usize..end as usize])
                    .unwrap()
                    .into())
            },
        )
        .unwrap();
        let mut ranges = ranges.into_inner().unwrap();
        ranges.sort_by_key(|r| r.start);
        assert_eq!(ranges, [0..3, 3..6, 4..6, 6..9, 9..11]);
        assert_eq!(fs::read(temp.path()).unwrap(), data);
        let progress = progress.into_inner();
        assert!(progress.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(progress.last(), Some(&11));
    }

    #[test]
    fn uses_one_response_when_server_ignores_range() {
        let temp = tempfile::NamedTempFile::new().unwrap();
        fetch("", &temp, 8, &|_| {}, &|_, range| {
            assert_eq!(range, 0..2);
            Ok(HttpResponse::new("abcdefgh").into())
        })
        .unwrap();
        assert_eq!(fs::read(temp.path()).unwrap(), b"abcdefgh");
    }

    #[test]
    fn rejects_a_response_for_another_range_or_archive() {
        for header in ["bytes 2-3/8", "bytes 0-1/9", "bytes 0-2/8"] {
            let response = HttpResponse::builder()
                .status(206)
                .header(CONTENT_RANGE, header)
                .body("ab")
                .unwrap()
                .into();
            assert_eq!(validate(&response, 0..2, 8), Err(AppError::InvalidModel));
        }
    }

    #[test]
    fn daniel_skips_unknown_files_and_rejects_an_incomplete_model() {
        let id = VoiceId::Daniel;
        let folder = tempfile::tempdir().unwrap();
        let file = tempfile::tempfile().unwrap();
        let encoder = bzip2::write::BzEncoder::new(file, bzip2::Compression::fast());
        let mut archive = tar::Builder::new(encoder);
        for name in [
            "README.md",
            "other.onnx",
            "nested/LICENSE",
            "vector_estimator.int8.onnx",
        ] {
            let mut header = tar::Header::new_gnu();
            header.set_size(3);
            header.set_mode(0o644);
            archive
                .append_data(
                    &mut header,
                    Path::new(&archive_name(id)).join(name),
                    &b"abc"[..],
                )
                .unwrap();
        }
        let mut file = archive.into_inner().unwrap().finish().unwrap();
        file.rewind().unwrap();
        assert_eq!(unpack(file, id, folder.path()), Err(AppError::InvalidModel));
        assert_eq!(fs::read(folder.path().join("README.md")).unwrap(), b"abc");
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    }

    #[test]
    fn rejects_truncated_oversized_and_modified_content() {
        let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        verify_sha256(&b"abc"[..], digest).unwrap();
        assert_eq!(
            verify_sha256(&b"abd"[..], digest),
            Err(AppError::InvalidModel)
        );
        let (sender, _receiver) = mpsc::sync_channel(2);
        for bad in [&b"ab"[..], &b"abcd"[..]] {
            let mut offset = 0;
            assert!(write_part(bad, &mut io::sink(), &mut offset, 3, &sender).is_err());
        }
    }
}
