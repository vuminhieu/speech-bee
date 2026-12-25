//! Replaces files so that the old ones can always be put back, even after a crash.
//!
//! Replaced files are moved to `.update/old`, under the same path as before. If that folder is there
//! when the app starts, without the mark that the replacement was finished, the old files go back.

use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

pub fn folder(root: &Path) -> PathBuf {
    root.join(".update")
}

pub struct Swap {
    root: PathBuf,
    /// Held while downloading and replacing, so that a second window keeps its hands off.
    _lock: File,
}

impl Swap {
    pub fn begin(root: &Path) -> Result<Self, String> {
        let swap = Self::lock(root).map_err(|e| format!("Không ghi được vào {}: {e}", root.display()))?;
        let swap = swap.ok_or("Một cửa sổ Speech Bee khác đang cập nhật.")?;
        swap.clean_up();
        if swap.old().exists() {
            // A library replaced earlier is still loaded.
            return Err("Hãy đóng rồi mở lại Speech Bee trước khi cập nhật tiếp.".into());
        }
        Ok(swap)
    }

    /// `None` when another window holds the lock.
    fn lock(root: &Path) -> io::Result<Option<Self>> {
        fs::create_dir_all(folder(root))?;
        let lock = File::create(folder(root).join("lock"))?;
        Ok(lock.try_lock().is_ok().then(|| Self { root: root.to_path_buf(), _lock: lock }))
    }

    pub fn downloads(&self) -> PathBuf {
        folder(&self.root).join("new")
    }

    pub fn unpacked(&self) -> PathBuf {
        folder(&self.root).join("unpacked")
    }

    fn old(&self) -> PathBuf {
        folder(&self.root).join("old")
    }

    fn finished_mark(&self) -> PathBuf {
        folder(&self.root).join("finished")
    }

    /// Moves each new file to its place below the root. Call `undo` or `finish` afterwards.
    pub fn replace(&self, files: &[(PathBuf, PathBuf)]) -> io::Result<()> {
        fs::create_dir_all(self.old())?;
        for (new, to) in files {
            let (target, old) = (self.root.join(to), self.old().join(to));
            if target.exists() {
                fs::create_dir_all(old.parent().expect("is below the folder"))?;
                rename(&target, &old)?;
            }
            fs::create_dir_all(target.parent().expect("is below the root"))?;
            rename(new, &target)?;
        }
        Ok(())
    }

    /// Puts the old files back. Files that are new and replaced nothing stay; they do no harm.
    pub fn undo(&self) -> io::Result<()> {
        let old = self.old();
        for path in files_below(&old)? {
            let target = self.root.join(path.strip_prefix(&old).expect("is below the folder"));
            // Replaces the new file.
            rename(&path, &target)?;
        }
        fs::remove_dir_all(old)
    }

    pub fn finish(&self) {
        // If the mark cannot be written, the old files come back at the next start, which is safe too.
        if File::create(self.finished_mark()).is_ok() {
            self.clean_up();
            let _ = fs::remove_dir_all(self.downloads());
            let _ = fs::remove_dir_all(self.unpacked());
        }
    }

    /// Settles what an earlier replacement left behind.
    fn clean_up(&self) {
        if self.finished_mark().exists() {
            // Fails while a replaced library is still loaded; the next start tries again.
            if !self.old().exists() || fs::remove_dir_all(self.old()).is_ok() {
                let _ = fs::remove_file(self.finished_mark());
            }
        } else if self.old().exists() {
            let _ = self.undo();
        }
    }
}

/// Call at start, before anything uses the engine or models.
pub fn recover(root: &crate::paths::DataRoot) {
    if folder(root.path()).is_dir() {
        if let Ok(Some(swap)) = Swap::lock(root.path()) {
            swap.clean_up();
        }
    }
}

fn files_below(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            files.extend(files_below(&entry.path())?);
        } else {
            files.push(entry.path());
        }
    }
    Ok(files)
}

/// Virus scanners hold on to new programs for a moment.
pub fn rename(from: &Path, to: &Path) -> io::Result<()> {
    for _ in 0..20 {
        match fs::rename(from, to) {
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied => thread::sleep(Duration::from_millis(100)),
            result => return result,
        }
    }
    fs::rename(from, to)
}
