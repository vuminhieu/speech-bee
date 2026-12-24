//! Downloads one pinned file, going on where an earlier attempt stopped.

use super::{hex, sha256, PinnedFile};
use reqwest::{header::RANGE, Client, StatusCode};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

const ATTEMPTS: u32 = 4;
/// Doubled after every failure.
const FIRST_WAIT: Duration = Duration::from_millis(if cfg!(test) { 10 } else { 2000 });

/// Returns the checked file inside `folder`, named after its content.
pub async fn fetch(client: &Client, url: &str, file: &PinnedFile, folder: &Path, on_bytes: impl Fn(u64)) -> Result<PathBuf, String> {
    let done = folder.join(&file.sha256);
    if done.is_file() && sha256(&done).is_ok_and(|sum| sum == file.sha256) {
        on_bytes(file.size);
        return Ok(done);
    }
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let part = folder.join(format!("{}.part", file.sha256));
    let mut attempt = 1;
    loop {
        match fetch_rest(client, url, file, &part, &on_bytes).await {
            Ok(()) => break,
            Err(e) if attempt == ATTEMPTS => return Err(e),
            Err(_) => tokio::time::sleep(FIRST_WAIT * (1 << (attempt - 1))).await,
        }
        attempt += 1;
    }
    fs::rename(&part, &done).map_err(|e| e.to_string())?;
    Ok(done)
}

async fn fetch_rest(client: &Client, url: &str, file: &PinnedFile, part: &Path, on_bytes: &impl Fn(u64)) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("không ghi được tệp ({e})");
    let mut hash = Sha256::new();
    let mut have = read_into(part, &mut hash);
    if have < file.size {
        let mut request = client.get(url);
        if have > 0 {
            request = request.header(RANGE, format!("bytes={have}-"));
        }
        let mut response = request.send().await.map_err(network)?.error_for_status().map_err(network)?;
        if response.status() != StatusCode::PARTIAL_CONTENT {
            // The whole file comes from the start.
            (have, hash) = (0, Sha256::new());
        }
        let mut out = OpenOptions::new().create(true).write(true).append(have > 0).truncate(have == 0).open(part).map_err(failed)?;
        on_bytes(have);
        while let Some(chunk) = response.chunk().await.map_err(network)? {
            have += chunk.len() as u64;
            if have > file.size {
                break;
            }
            out.write_all(&chunk).map_err(failed)?;
            hash.update(&chunk);
            on_bytes(have);
        }
        out.sync_all().map_err(failed)?;
        if have < file.size {
            return Err("kết nối bị ngắt giữa chừng".into());
        }
    }
    if have != file.size || hex(hash) != file.sha256 {
        let _ = fs::remove_file(part);
        return Err("tệp nhận được không đúng bản đã kiểm tra".into());
    }
    Ok(())
}

/// Adds what is already there to the hash and returns its length.
fn read_into(part: &Path, hash: &mut Sha256) -> u64 {
    let Ok(mut file) = File::open(part) else { return 0 };
    let mut buffer = vec![0; 1 << 20];
    let mut length = 0;
    while let Ok(read @ 1..) = file.read(&mut buffer) {
        hash.update(&buffer[..read]);
        length += read as u64;
    }
    length
}

fn network(e: reqwest::Error) -> String {
    match e.status() {
        Some(status) => format!("máy chủ trả về {}", status.as_u16()),
        None => "không kết nối được, hãy kiểm tra mạng".into(),
    }
}
