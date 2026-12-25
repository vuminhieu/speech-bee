//! The videos the user asked for, on disk, and those being downloaded now.

use super::{
    link::{Link, Site},
    progress::Info,
};
use crate::dubbing::{
    exports::{move_away, Deleted, Export, FinishedVideo, Kept, Originals},
    job::Job,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
};
use tokio::sync::Semaphore;

/// How many videos are downloaded at the same time. The others wait. More would not be much faster,
/// and the sites block computers that ask for too much.
pub const AT_ONCE: u32 = 3;

/// Holds what is not finished, inside the folder for the videos: moving a file there then takes no time.
const PARTS: &str = ".dang-tai";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Download {
    pub id: String,
    pub site: Site,
    pub url: String,
    pub folder: PathBuf,
    /// Known once its page was read.
    #[serde(default)]
    pub info: Option<Info>,
    /// Empty until it is finished. A post can have several videos.
    #[serde(default)]
    pub files: Vec<PathBuf>,
    /// What the files looked like when they were finished. Only such files may be deleted from here.
    #[serde(default)]
    written: Vec<Export>,
    /// Why the last attempt failed.
    #[serde(default)]
    pub error: Option<String>,
    /// What yt-dlp said then. Only for looking into it.
    #[serde(default)]
    pub error_detail: Option<String>,
}

impl Download {
    pub fn parts(&self) -> PathBuf {
        self.folder.join(PARTS).join(&self.id)
    }

    pub fn finish(&mut self, files: Vec<PathBuf>) {
        self.written = files.iter().filter_map(|file| Export::of(file, None).ok()).collect();
        self.files = files;
    }

    /// The files that are still there, and which of them can be deleted.
    pub fn videos(&self, projects: &Path) -> Vec<FinishedVideo> {
        let originals = Originals::find(projects);
        self.written.iter().filter(|written| written.path.is_file()).map(|written| FinishedVideo::look(written, None, &originals)).collect()
    }

    /// The first file. `None` before the end, and when it was deleted or moved.
    pub fn file(&self) -> Option<&Path> {
        self.files.first().map(PathBuf::as_path).filter(|file| file.is_file())
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Saved {
    /// Where the user wants new videos.
    folder: Option<PathBuf>,
    /// The newest first.
    downloads: Vec<Download>,
}

pub struct Downloads {
    path: PathBuf,
    usual_folder: PathBuf,
    saved: Mutex<Saved>,
    running: Mutex<HashMap<String, Arc<Job>>>,
    pub places: Semaphore,
}

/// Keeps a download marked as running until it is dropped.
pub struct Running<'a> {
    downloads: &'a Downloads,
    id: String,
    pub job: Arc<Job>,
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        lock(&self.downloads.running).remove(&self.id);
    }
}

/// What became of pasted links.
#[derive(Debug, Default)]
pub struct Added {
    /// Have to be started.
    pub start: Vec<String>,
    /// Are there already, finished or on their way.
    pub known: usize,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

impl Downloads {
    /// `path` is the file with the list, and `usual_folder` the place for videos until the user chooses another one.
    pub fn load(path: PathBuf, usual_folder: PathBuf) -> Self {
        let saved = fs::read(&path).map_or_else(
            |_| Saved::default(),
            |json| {
                serde_json::from_slice(&json).unwrap_or_else(|_| {
                    // Kept for whoever wants to look into it, because the next change writes a new list.
                    let _ = fs::rename(&path, path.with_extension("damaged.json"));
                    Saved::default()
                })
            },
        );
        Self { path, usual_folder, saved: Mutex::new(saved), running: Mutex::default(), places: Semaphore::new(AT_ONCE as usize) }
    }

    pub fn folder(&self) -> PathBuf {
        lock(&self.saved).folder.clone().unwrap_or_else(|| self.usual_folder.clone())
    }

    pub fn all(&self) -> Vec<Download> {
        lock(&self.saved).downloads.clone()
    }

    pub fn get(&self, id: &str) -> Result<Download, String> {
        lock(&self.saved).downloads.iter().find(|download| download.id == id).cloned().ok_or_else(|| "Video này không còn trong danh sách.".into())
    }

    fn change<T>(&self, change: impl FnOnce(&mut Saved) -> T) -> Result<T, String> {
        let mut saved = lock(&self.saved);
        let result = change(&mut saved);
        let new = self.path.with_extension("json.new");
        let write = || -> std::io::Result<()> {
            fs::create_dir_all(self.path.parent().unwrap_or(Path::new("")))?;
            let mut file = File::create(&new)?;
            file.write_all(&serde_json::to_vec_pretty(&*saved)?)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&new, &self.path)
        };
        write().map_err(|e| format!("Không lưu được danh sách video: {e}"))?;
        Ok(result)
    }

    pub fn change_folder(&self, folder: PathBuf) -> Result<(), String> {
        self.change(|saved| saved.folder = Some(folder))
    }

    pub fn update(&self, id: &str, update: impl FnOnce(&mut Download)) -> Result<(), String> {
        self.change(|saved| {
            if let Some(download) = saved.downloads.iter_mut().find(|download| download.id == id) {
                update(download);
            }
        })
    }

    /// Puts new links on top, in their order. Known ones stay where they are; those that stopped, failed
    /// or lost their file are started again.
    pub fn add(&self, links: Vec<Link>) -> Result<Added, String> {
        let folder = self.folder();
        let running: Vec<String> = lock(&self.running).keys().cloned().collect();
        self.change(|saved| {
            let mut added = Added::default();
            let mut new: Vec<Download> = Vec::new();
            for Link { id, site, url } in links {
                if new.iter().any(|download| download.id == id) {
                    continue;
                }
                match saved.downloads.iter().find(|download| download.id == id) {
                    Some(download) if download.file().is_some() || running.contains(&id) => added.known += 1,
                    Some(_) => added.start.push(id),
                    None => {
                        added.start.push(id.clone());
                        new.push(Download { id, site, url, folder: folder.clone(), info: None, files: Vec::new(), written: Vec::new(), error: None, error_detail: None });
                    }
                }
            }
            saved.downloads.splice(0..0, new);
            added
        })
    }

    pub fn begin(&self, id: &str) -> Result<Running<'_>, String> {
        let mut running = lock(&self.running);
        if running.contains_key(id) {
            return Err("Video này đang được tải.".into());
        }
        let job = Arc::new(Job::default());
        running.insert(id.to_owned(), Arc::clone(&job));
        Ok(Running { downloads: self, id: id.to_owned(), job })
    }

    /// What is there already is kept for the next time.
    pub fn stop(&self, id: &str) {
        if let Some(job) = lock(&self.running).get(id) {
            job.cancel();
        }
    }

    pub fn stop_all(&self) {
        lock(&self.running).values().for_each(|job| job.cancel());
    }

    /// Takes a video off the list and deletes what is there of an unfinished one. Finished videos stay on the disk.
    pub fn remove(&self, id: &str) -> Result<(), String> {
        // Held to the end, so that it cannot be started meanwhile.
        let running = lock(&self.running);
        if running.contains_key(id) {
            return Err("Video này đang được tải. Hãy dừng trước.".into());
        }
        let parts = self.get(id)?.parts();
        if parts.is_dir() {
            fs::remove_dir_all(&parts).map_err(|e| format!("Không xóa được phần đang tải dở: {e}"))?;
            // Only goes when nothing else is in it.
            let _ = parts.parent().map(fs::remove_dir);
        }
        self.change(|saved| saved.downloads.retain(|download| download.id != id))
    }

    /// Moves the videos away with `trash` and takes the entry off the list. It stays when a video stays.
    /// `projects` has the dubbings, whose original videos are never moved.
    pub fn delete_videos(&self, id: &str, projects: &Path, trash: impl Fn(&Path) -> Result<(), String>) -> Result<Deleted, String> {
        // Held to the end, so that it cannot be started meanwhile.
        let running = lock(&self.running);
        if running.contains_key(id) {
            return Err("Video này đang được tải. Hãy dừng trước.".into());
        }
        let download = self.get(id)?;
        let videos = download.videos(projects);
        let kept: Vec<_> = videos.iter().filter_map(|video| Some(Kept { path: video.path.clone(), reason: video.kept_because.clone()? })).collect();
        let mut result = move_away(videos, trash);
        result.kept.extend(kept);
        // Not all of them were remembered: the list is from an older version, or the disk did not tell.
        let unknown: Vec<_> = download.files.iter().filter(|file| file.is_file() && !result.kept.iter().any(|kept| kept.path == **file)).cloned().collect();
        result.kept.extend(unknown.into_iter().map(|path| Kept { path, reason: "không chắc là tệp do ứng dụng tải về".into() }));
        result.deleted = result.kept.is_empty();
        self.change(|saved| {
            if result.deleted {
                saved.downloads.retain(|download| download.id != id);
            } else if let Some(download) = saved.downloads.iter_mut().find(|download| download.id == id) {
                download.files.retain(|file| !result.trashed.contains(file));
                download.written.retain(|written| !result.trashed.contains(&written.path));
            }
        })?;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Temp(PathBuf);

    impl Temp {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!("speech-bee-{}", uuid::Uuid::new_v4())))
        }

        fn load(&self) -> Downloads {
            Downloads::load(self.0.join("app").join("downloads.json"), self.0.join("videos"))
        }

        /// A finished video on the disk.
        fn finish(&self, downloads: &Downloads, id: &str) -> PathBuf {
            let file = self.0.join(format!("{id}.mp4"));
            fs::create_dir_all(&self.0).unwrap();
            fs::write(&file, "video").unwrap();
            downloads.update(id, |download| download.files = vec![file.clone()]).unwrap();
            file
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn links(posts: &[u32]) -> Vec<Link> {
        posts.iter().map(|n| Link::parse(&format!("https://x.com/i/status/{n}")).unwrap()).collect()
    }

    fn ids(downloads: &Downloads) -> Vec<String> {
        downloads.all().into_iter().map(|download| download.id).collect()
    }

    #[test]
    fn the_list_and_the_folder_survive_a_restart() {
        let temp = Temp::new();
        let downloads = temp.load();
        assert!(downloads.all().is_empty() && downloads.folder() == temp.0.join("videos"));
        assert_eq!(downloads.add(links(&[1, 2, 1])).unwrap().start, ["x-1", "x-2"]);
        downloads.change_folder(temp.0.join("phim")).unwrap();
        downloads.add(links(&[3])).unwrap();
        downloads.update("x-2", |download| download.error = Some("lỗi".into())).unwrap();

        let again = temp.load();
        assert_eq!(ids(&again), ["x-3", "x-1", "x-2"]);
        assert_eq!(again.get("x-2").unwrap().error.as_deref(), Some("lỗi"));
        assert!(again.get("x-3").unwrap().folder.ends_with("phim") && again.get("x-1").unwrap().folder.ends_with("videos"));
    }

    #[test]
    fn a_damaged_list_is_set_aside() {
        let temp = Temp::new();
        fs::create_dir_all(temp.0.join("app")).unwrap();
        fs::write(temp.0.join("app").join("downloads.json"), "{").unwrap();
        temp.load().add(links(&[1])).unwrap();
        assert_eq!(ids(&temp.load()), ["x-1"]);
        assert_eq!(fs::read_to_string(temp.0.join("app").join("downloads.damaged.json")).unwrap(), "{");
    }

    #[test]
    fn a_video_is_not_downloaded_twice() {
        let temp = Temp::new();
        let downloads = temp.load();
        downloads.add(links(&[1, 2, 3])).unwrap();
        let file = temp.finish(&downloads, "x-1");
        let running = downloads.begin("x-2").unwrap();
        assert!(downloads.begin("x-2").is_err());
        let added = downloads.add(links(&[1, 2, 3, 4])).unwrap();
        assert_eq!((added.start, added.known), (vec!["x-3".to_owned(), "x-4".to_owned()], 2));
        // Without its file, or once it stopped, it is wanted again.
        fs::remove_file(file).unwrap();
        drop(running);
        assert_eq!(downloads.add(links(&[1, 2])).unwrap().start, ["x-1", "x-2"]);
        assert_eq!(ids(&downloads), ["x-4", "x-1", "x-2", "x-3"]);
    }

    #[test]
    fn videos_are_moved_away_unless_a_dubbing_needs_them() {
        use crate::dubbing::project::{Kind, Project};
        let temp = Temp::new();
        let downloads = temp.load();
        let projects = temp.0.join("dubbing");
        fs::create_dir_all(&projects).unwrap();
        downloads.add(links(&[1, 2, 3, 4])).unwrap();
        let file = |name: &str| {
            let path = temp.0.join(name);
            fs::write(&path, name).unwrap();
            path
        };
        let finish = |id: &str, files: Vec<PathBuf>| downloads.update(id, |download| download.finish(files)).unwrap();
        let delete = |id: &str| downloads.delete_videos(id, &projects, |path| fs::remove_file(path).map_err(|e| e.to_string())).unwrap();

        let both = [file("a.mp4"), file("b.mp4")];
        finish("x-1", both.to_vec());
        let running = downloads.begin("x-1").unwrap();
        assert!(downloads.delete_videos("x-1", &projects, |_| panic!()).is_err());
        drop(running);
        assert!(delete("x-1").deleted && both.iter().all(|file| !file.exists()) && downloads.get("x-1").is_err());

        // One of two is being dubbed: the entry stays with that one.
        let (free, needed) = (file("c.mp4"), file("d.mp4"));
        finish("x-2", vec![free.clone(), needed.clone()]);
        Project::new(needed.clone(), Kind::Film, "voice".into()).save(&projects).unwrap();
        let result = delete("x-2");
        assert!(!result.deleted && result.trashed == [free] && result.kept[0].reason.contains("video gốc") && needed.is_file());
        assert_eq!(temp.load().get("x-2").unwrap().files, [needed]);

        // Another file under the same name, and one from an older list.
        let replaced = file("e.mp4");
        finish("x-3", vec![replaced.clone()]);
        fs::write(&replaced, "something else").unwrap();
        assert!(!delete("x-3").deleted && replaced.is_file());
        let old = temp.finish(&downloads, "x-4");
        assert!(!delete("x-4").deleted && old.is_file());
        fs::remove_file(old).unwrap();
        assert!(delete("x-4").deleted);
    }

    #[test]
    fn stopping_reaches_only_the_one_meant() {
        let temp = Temp::new();
        let downloads = temp.load();
        let (one, two) = (downloads.begin("x-1").unwrap(), downloads.begin("x-2").unwrap());
        downloads.stop("x-1");
        downloads.stop("x-9");
        assert!(one.job.is_cancelled() && !two.job.is_cancelled());
        drop(one);
        // The next attempt does not inherit the stopping.
        assert!(!downloads.begin("x-1").unwrap().job.is_cancelled());
        downloads.stop_all();
        assert!(two.job.is_cancelled());
    }

    #[test]
    fn removing_keeps_videos_and_deletes_only_its_own_parts() {
        let temp = Temp::new();
        let downloads = temp.load();
        downloads.add(links(&[1, 2, 3])).unwrap();
        let file = temp.finish(&downloads, "x-1");
        let parts = ["x-2", "x-3"].map(|id| downloads.get(id).unwrap().parts());
        for part in &parts {
            fs::create_dir_all(part).unwrap();
            fs::write(part.join("a.mp4.part"), "half").unwrap();
        }
        let running = downloads.begin("x-2").unwrap();
        assert!(downloads.remove("x-2").is_err() && parts[0].is_dir());
        drop(running);
        downloads.remove("x-1").unwrap();
        downloads.remove("x-2").unwrap();
        assert!(file.is_file() && !parts[0].exists() && parts[1].is_dir());
        downloads.remove("x-3").unwrap();
        assert!(!parts[1].parent().unwrap().exists() && downloads.folder().is_dir());
        assert!(ids(&downloads).is_empty() && downloads.remove("x-3").is_err());
    }
}
