use super::*;
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    sync::mpsc,
    time::Duration,
};
use tauri::async_runtime::block_on;

struct TempRoot(PathBuf);

impl TempRoot {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn write(&self, path: &str, text: &str) -> PathBuf {
        let path = self.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    fn read(&self, path: &str) -> Option<String> {
        fs::read_to_string(self.0.join(path)).ok()
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn pinned(content: &str) -> PinnedFile {
    let sum = hex(Sha256::new_with_prefix(content));
    PinnedFile { path: "a".into(), to: "models/a".into(), sha256: sum, size: content.len() as u64, packaged: true }
}

fn content(text: &str) -> Content {
    Content { sha256: hex(Sha256::new_with_prefix(text)), size: text.len() as u64 }
}

/// Answers one request after another with the given raw responses and reports the `Range` headers.
fn serve(responses: Vec<String>) -> (String, mpsc::Receiver<Option<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/a", listener.local_addr().unwrap());
    let (send, ranges) = mpsc::channel();
    std::thread::spawn(move || {
        for response in responses {
            let (mut stream, _) = listener.accept().unwrap();
            let lines = BufReader::new(&stream).lines().map_while(Result::ok).take_while(|line| !line.is_empty());
            let range = lines.filter_map(|line| line.to_lowercase().strip_prefix("range: ").map(str::to_owned)).last();
            send.send(range).unwrap();
            stream.write_all(response.as_bytes()).unwrap();
        }
    });
    (url, ranges)
}

#[test]
fn the_list_is_complete() {
    assert_eq!(COMPONENTS.iter().filter(|c| c.is_engine()).count(), 1);
    for component in COMPONENTS.iter() {
        assert!(component.version.len() >= 8 || matches!(component.source, Source::GithubRelease));
        for file in &component.files {
            assert!(file.size > 0 && file.sha256.len() == 64, "{}", file.to);
            assert!(!file.to.contains("..") && (file.to.starts_with("engines/") || file.to.starts_with("models/")), "{}", file.to);
        }
    }
}

#[test]
fn an_interrupted_download_goes_on() {
    let root = TempRoot::new();
    let (url, ranges) = serve(vec![
        "HTTP/1.1 200 OK\r\nContent-Length: 10\r\nConnection: close\r\n\r\n0123".into(),
        "HTTP/1.1 206 Partial Content\r\nContent-Length: 6\r\nConnection: close\r\n\r\n456789".into(),
    ]);
    let client = http::client().no_proxy().build().unwrap();
    let path = block_on(download::fetch(&client, &url, &content("0123456789"), &root.0, |_| {})).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "0123456789");
    assert_eq!((ranges.recv().unwrap(), ranges.recv().unwrap()), (None, Some("bytes=4-".into())));
}

#[test]
fn a_download_cut_off_again_and_again_still_arrives() {
    let root = TempRoot::new();
    let cut = |i: usize| format!("HTTP/1.1 206 Partial Content\r\nContent-Length: 10\r\nConnection: close\r\n\r\n{i}");
    let (url, _ranges) = serve((0..10).map(cut).collect());
    let client = http::client().no_proxy().build().unwrap();
    let path = block_on(download::fetch(&client, &url, &content("0123456789"), &root.0, |_| {})).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "0123456789");
}

#[test]
fn a_wrong_file_is_not_kept() {
    let root = TempRoot::new();
    let file = content("đúng");
    let wrong = "x".repeat(file.size as usize);
    let response = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{wrong}", wrong.len());
    let (url, _ranges) = serve(vec![response; 4]);
    let client = http::client().no_proxy().build().unwrap();
    assert!(block_on(download::fetch(&client, &url, &file, &root.0, |_| {})).is_err());
    assert_eq!(fs::read_dir(&root.0).unwrap().count(), 0);
}

#[test]
fn replaced_files_can_be_put_back() {
    let root = TempRoot::new();
    root.write("models/a", "cũ");
    let files = [(root.write("moi/a", "mới"), "models/a".into()), (root.write("moi/b", "mới"), "models/b".into())];
    let swap = Swap::begin(&root.0).unwrap();
    assert!(Swap::begin(&root.0).is_err(), "a second window has to wait");
    swap.replace(&files).unwrap();
    assert_eq!(root.read("models/a").unwrap(), "mới");
    swap.undo().unwrap();
    assert_eq!(root.read("models/a").unwrap(), "cũ");
}

#[test]
fn a_replacement_that_was_cut_off_is_undone_at_start() {
    let root = TempRoot::new();
    root.write("models/a", "cũ");
    // The second file does not exist, as if the power failed between the two.
    let files = [(root.write("moi/a", "mới"), "models/a".into()), (root.0.join("moi/b"), "models/b".into())];
    let swap = Swap::begin(&root.0).unwrap();
    assert!(swap.replace(&files).is_err());
    drop(swap);
    recover(&DataRoot::at(&root.0));
    assert_eq!(root.read("models/a").unwrap(), "cũ");
    assert!(!root.0.join(".update/old").exists());
}

#[test]
fn a_finished_replacement_stays() {
    let root = TempRoot::new();
    root.write("models/a", "cũ");
    let files = [(root.write("moi/a", "mới"), "models/a".into())];
    let swap = Swap::begin(&root.0).unwrap();
    swap.replace(&files).unwrap();
    swap.finish();
    drop(swap);
    recover(&DataRoot::at(&root.0));
    assert_eq!(root.read("models/a").unwrap(), "mới");
    assert!(!root.0.join(".update/old").exists() && !root.0.join(".update/finished").exists());
}

#[test]
fn a_changed_file_is_noticed() {
    let root = TempRoot::new();
    let (data, file) = (DataRoot::at(&root.0), pinned("0123456789"));
    let matches = || {
        let mut verified = Verified::load(&data);
        let result = verified.matches(&data, &file);
        verified.save();
        result
    };
    assert!(!matches());
    root.write("models/a", "0123456789");
    assert!(matches() && matches());
    let path = root.write("models/a", "012345678x");
    File::options().write(true).open(path).unwrap().set_modified(UNIX_EPOCH + Duration::from_secs(1)).unwrap();
    assert!(!matches());
}
