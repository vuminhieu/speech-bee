use super::*;
use crate::dubbing::tools::{CHINESE_TOOLS, JAPANESE_TOOLS, TOOLS};
use sha2::{Digest, Sha256};
use tauri::async_runtime::block_on;

/// With letters that only exist in Vietnamese, as in many user names.
struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("speech-bee Nguyễn Thị Hiếu {}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, text: &str) -> PathBuf {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sum(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A file as if it had just been downloaded.
fn downloaded(temp: &Temp, data: &[u8]) -> PathBuf {
    let path = temp.0.join(WORK).join(sum(data));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, data).unwrap();
    path
}

fn list(sha256: &str, size: usize, unpack: &str) -> Tools {
    Tools::new(&format!(
        r#"[{{"name":"Bộ thử","source":"github-release","repo":"a/b","version":"v1","files":[{{"path":"a","to":"models/a.bin","sha256":"{sha256}","size":{size}{unpack}}}]}}]"#
    ))
}

#[test]
fn everything_is_missing_at_first() {
    let status = TOOLS.status(Path::new("nowhere"));
    assert!(status.missing.len() == 6 && status.missing.iter().any(|name| name.contains("ffmpeg")), "{status:?}");
    assert!(status.total_bytes > 13_000_000_000 && status.done_bytes == 0);
    // Kept apart, so that English videos do not need them.
    let chinese = CHINESE_TOOLS.status(Path::new("nowhere"));
    assert!(chinese.missing.len() == 5 && (1_000_000_000..1_100_000_000).contains(&chinese.total_bytes), "{chinese:?}");
    let japanese = JAPANESE_TOOLS.status(Path::new("nowhere"));
    assert!(japanese.missing.len() == 1 && (680_000_000..690_000_000).contains(&japanese.total_bytes), "{japanese:?}");
}

#[test]
fn the_list_is_safe_to_install() {
    for file in TOOLS.0.iter().chain(&CHINESE_TOOLS.0).chain(&JAPANESE_TOOLS.0).flat_map(|component| &component.files) {
        assert!(file.size > 0 && file.sha256.len() == 64, "{}", file.to);
        for path in [Some(&file.to), file.unpack.as_ref().map(|unpack| &unpack.to)].into_iter().flatten() {
            // The uninstaller deletes these, so none may be a folder that holds other things too.
            assert!(!path.contains("..") && path.split('/').count() >= 2 && !["engines/vieneu", "models/stt"].contains(&path.as_str()), "{path}");
        }
    }
}

#[test]
fn an_earlier_download_counts() {
    let temp = Temp::new();
    let tools = list(&sum(b"0123456789"), 10, "");
    temp.write(&format!("{WORK}/{}.part", sum(b"0123456789")), "0123");
    let status = tools.status(&temp.0);
    assert_eq!((status.total_bytes, status.done_bytes), (10, 4));
}

#[test]
fn a_file_goes_to_its_place() {
    let temp = Temp::new();
    let tools = list(&sum(b"model"), 5, "");
    // Already downloaded, so nothing asks the network.
    downloaded(&temp, b"model");
    let (_keep, never) = watch::channel(false);
    assert!(block_on(tools.install(&[], &temp.0, Path::new("nowhere"), never, |_| {})).unwrap());
    assert!(tools.status(&temp.0).missing.is_empty() && !temp.0.join(WORK).exists());
}

#[test]
fn paused_downloads_of_other_lists_stay() {
    let temp = Temp::new();
    let [tools, other, third] = [&b"model"[..], b"0123456789", b"third"].map(|data| list(&sum(data), data.len(), ""));
    downloaded(&temp, b"model");
    temp.write(&format!("{WORK}/{}.part", sum(b"0123456789")), "0123");
    temp.write(&format!("{WORK}/cũ.part"), "cũ");
    let (_keep, never) = watch::channel(false);
    assert!(block_on(tools.install(&[&tools, &other, &third], &temp.0, Path::new("nowhere"), never, |_| {})).unwrap());
    assert_eq!(other.status(&temp.0).done_bytes, 4);
    assert_eq!(fs::read_dir(temp.0.join(WORK)).unwrap().count(), 1);
}

#[test]
fn progress_never_falls_behind_what_was_downloaded_before() {
    let temp = Temp::new();
    let file = |name: &str, data: &[u8]| format!(r#"{{"path":"a","to":"models/{name}","sha256":"{}","size":{}}}"#, sum(data), data.len());
    let files = format!("{},{}", file("a", b"small"), file("b", b"much larger"));
    let tools = Tools::new(&format!(r#"[{{"name":"Bộ thử","source":"huggingface","repo":"a/b","version":"v1","files":[{files}]}}]"#));
    downloaded(&temp, b"small");
    downloaded(&temp, b"much larger");
    let (_keep, never) = watch::channel(false);
    let seen = std::cell::RefCell::new(Vec::new());
    assert!(block_on(tools.install(&[], &temp.0, Path::new("nowhere"), never, |p| seen.borrow_mut().push((p.done_bytes, p.total_bytes)))).unwrap());
    assert_eq!(seen.into_inner(), [(16, 16), (16, 16)]);
}

#[cfg(windows)]
#[test]
fn an_archive_replaces_an_older_version_and_gets_the_runtime() {
    let temp = Temp::new();
    for name in ["tool.exe", "extra.exe"] {
        temp.write(&format!("nguồn/tool-1.0/bin/{name}"), name);
    }
    let made = Command::new(tar()).current_dir(temp.0.join("nguồn")).args(["-a", "-cf", "tool.zip", "tool-1.0"]).status().unwrap();
    assert!(made.success());
    let archive = fs::read(temp.0.join("nguồn/tool.zip")).unwrap();
    let tools = list(&sum(&archive), archive.len(), r#","unpack":{"to":"engines/tool","strip":2,"only":["*/bin/tool.exe"],"needs":["tool.exe"]}"#);
    temp.write("engines/tool/tool.exe", "cũ");
    temp.write("engines/tool/.unpacked-from", "cũ");
    temp.write("ứng dụng/vcruntime140.dll", "thư viện");
    assert_eq!(tools.status(&temp.0).missing.len(), 1);
    downloaded(&temp, &archive);
    let (_keep, never) = watch::channel(false);
    assert!(block_on(tools.install(&[], &temp.0, &temp.0.join("ứng dụng"), never, |_| {})).unwrap());
    let read = |name: &str| fs::read_to_string(temp.0.join("engines/tool").join(name)).ok();
    assert_eq!((read("tool.exe").as_deref(), read("vcruntime140.dll").as_deref(), read("extra.exe")), (Some("tool.exe"), Some("thư viện"), None));
    assert!(tools.status(&temp.0).missing.is_empty());
}

#[test]
fn a_full_disk_is_noticed_before_the_download() {
    assert!(check_room(10, 10, Path::new("D:/app")).is_ok());
    let error = check_room(19 << 30, 3 << 29, Path::new("D:/app")).unwrap_err();
    assert!(error.contains("1,5 GB") && error.contains("19,0 GB"), "{error}");
}

/// The real archives, already downloaded into the source tree.
#[test]
#[ignore = "needs the downloaded dubbing tools"]
fn real_archives_are_unpacked() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let temp = Temp::new();
    fs::create_dir_all(temp.0.join(WORK)).unwrap();
    for file in TOOLS.0.iter().chain(&CHINESE_TOOLS.0).chain(&JAPANESE_TOOLS.0).flat_map(|component| &component.files).filter(|file| file.unpack.is_some()) {
        let archive = temp.0.join(WORK).join(&file.sha256);
        fs::copy(source.join(&file.to), &archive).unwrap();
        put_in_place(file, &archive, &temp.0, &source.join("engines/vieneu")).unwrap();
        assert!(file.is_installed(&temp.0) && !archive.exists(), "{}", file.to);
    }
    let run = |program: &str, option: &str| Command::new(temp.0.join(program)).arg(option).output().unwrap().status.success();
    assert!(run("engines/llama/llama-server.exe", "--version") && run("engines/ffmpeg/ffmpeg.exe", "-version"));
}
