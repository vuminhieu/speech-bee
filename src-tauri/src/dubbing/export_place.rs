//! Safe destination selection, overwrite checks, atomic final placement, and crash recovery for exported videos.

use super::{
    exports::{Export, Originals},
    job::Job,
    library::Library,
    project::{Adds, Project, Step},
    read_lines::{lines_to_read, reads_other_words},
    remake::{new_place as default_new_place, without_number},
    studio::{name_for, Studio},
    video_names::is_reserved,
    write_video::{is_same_file, long_path},
};
use crate::{ffmpeg::{is_app_temp_part, Video}, pronunciation::Words};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

/// Windows path length ceiling for user-typed custom names, leaving room for numbering suffixes and `.part`/`.srt`.
const MAX_PATH_UTF16: usize = 240;

/// How long final placement retries on transient sharing violations (e.g., antivirus scan holding a file briefly).
const PLACE_RETRY_LIMIT: Duration = Duration::from_secs(3);

/// Fingerprint of a file on disk at the moment the user inspected it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileMark {
    pub bytes: u64,
    pub modified: SystemTime,
}

impl FileMark {
    pub fn of(path: &Path) -> io::Result<Self> {
        let meta = fs::metadata(long_path(path))?;
        Ok(Self { bytes: meta.len(), modified: meta.modified()? })
    }
}

/// User-specified folder and file stem (without extension) for a new video.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedPlace {
    pub folder: PathBuf,
    pub stem: String,
}

/// Where the user wants the exported video to go.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Place {
    /// `None`: app chooses automatically (follows film renames while waiting in queue).
    New { at: Option<NamedPlace> },
    /// Overwrites the exact file and fingerprint the user saw in the dialog.
    Replace { path: PathBuf, seen: FileMark },
}

/// Full export choice sent from the UI to `export_dubbing`.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportChoice {
    pub adds: Adds,
    pub burn_subtitles: bool,
    pub place: Place,
}

/// Machine-readable reason why an export destination or overwrite is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RefusalCode {
    Gone,
    ChangedOutside,
    InUse,
    ReadOnly,
    OtherKind,
    OriginalVideo,
    NothingChanged,
    NotOurs,
    Unsure,
    OtherContainer,
    FolderGone,
    BadName,
    NoSpace,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Refusal {
    pub code: RefusalCode,
    pub message: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReplacePlan {
    pub path: PathBuf,
    pub seen: Option<FileMark>,
    pub refusal: Option<Refusal>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportPlan {
    pub new_place: PathBuf,
    pub name_taken: bool,
    /// `None` when this project has never produced a video yet.
    pub replace: Option<ReplacePlan>,
    /// Refusal for the specific `place` checked, or disk space shortage.
    pub refusal: Option<Refusal>,
    pub lines_to_read: usize,
    pub lines_read_aloud: usize,
    pub outdated_words: bool,
    pub needed_bytes: u64,
    pub free_bytes: Option<u64>,
}

pub fn refuse(code: RefusalCode) -> Refusal {
    let message = match code {
        RefusalCode::Gone => "Bản cũ không còn ở thư mục đã lưu. Hãy lưu thành tệp mới.",
        RefusalCode::ChangedOutside => "Tệp cũ đã thay đổi bởi chương trình khác nên không ghi đè để tránh mất dữ liệu.",
        RefusalCode::InUse => "Tệp đang mở ở chương trình khác. Hãy đóng chương trình đó rồi thử lại, hoặc chọn Lưu thành tệp mới.",
        RefusalCode::ReadOnly => "Tệp cũ đang ở chế độ chỉ đọc nên không ghi đè được. Hãy lưu thành tệp mới hoặc bỏ chỉ đọc của tệp.",
        RefusalCode::OtherKind => "Bản cũ là kiểu video khác, hãy lưu thành tệp mới.",
        RefusalCode::OriginalVideo => "Không thể ghi đè lên video gốc của dự án. Hãy chọn tên hoặc thư mục khác.",
        RefusalCode::NothingChanged => "Chưa có gì thay đổi so với bản cũ.",
        RefusalCode::NotOurs => "Tệp này không do ứng dụng tạo ra nên không thể ghi đè. Hãy lưu thành tệp mới.",
        RefusalCode::Unsure => "Không kiểm tra được hết các dự án khác để chắc chắn tệp này không phải video gốc. Hãy lưu thành tệp mới.",
        RefusalCode::OtherContainer => "Video gốc đã đổi sang định dạng khác bản xuất cũ (ví dụ .mp4 và .mkv), nên chỉ lưu được thành tệp mới.",
        RefusalCode::FolderGone => "Thư mục này không còn tồn tại. Hãy bấm “Chọn thư mục…” để chọn nơi khác.",
        RefusalCode::BadName => "Tên tệp không hợp lệ. Tránh ký tự \\ / : * ? \" < > | và tên dành riêng của Windows.",
        RefusalCode::NoSpace => "Ổ đĩa không đủ chỗ. Hãy dọn bớt hoặc đổi chỗ lưu.",
    };
    Refusal { code, message: message.to_owned() }
}

pub fn refuse_no_space(needed: u64, free: u64) -> Refusal {
    Refusal {
        code: RefusalCode::NoSpace,
        message: format!("Ổ đĩa không đủ chỗ (cần khoảng {}, còn trống {}). Hãy dọn bớt hoặc đổi chỗ lưu.", format_size(needed), format_size(free)),
    }
}

fn format_size(bytes: u64) -> String {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes as f64 >= GIB {
        format!("{:.1} GB", bytes as f64 / GIB).replace('.', ",")
    } else {
        format!("{} MB", (bytes as f64 / MIB).ceil().max(1.0) as u64)
    }
}

/// Checks whether the newest exported video of `project` can be safely overwritten.
///
/// `project` should already have `change_result(adds, burn_subtitles)` applied for the chosen export options.
pub fn check_replace(projects: &Path, project: &Project, video: &Video, seen: Option<(&Path, &FileMark)>) -> Result<PathBuf, Refusal> {
    let Some(last) = project.exports.last() else {
        return Err(refuse(if project.output.as_ref().is_some_and(|p| long_path(p).is_file()) {
            RefusalCode::NotOurs
        } else {
            RefusalCode::Gone
        }));
    };
    if let Some((seen_path, _)) = seen {
        if last.path != seen_path && !is_same_file(&last.path, seen_path) {
            return Err(refuse(RefusalCode::ChangedOutside));
        }
    }
    let meta = match fs::symlink_metadata(long_path(&last.path)) {
        Ok(meta) => meta,
        Err(_) => return Err(refuse(RefusalCode::Gone)),
    };
    if meta.file_type().is_symlink() {
        return Err(refuse(RefusalCode::ChangedOutside));
    }
    if !meta.is_file() {
        return Err(refuse(RefusalCode::Gone));
    }
    let modified = meta.modified().map_err(|_| refuse(RefusalCode::ChangedOutside))?;
    let current = FileMark { bytes: meta.len(), modified };
    let recorded = FileMark { bytes: last.bytes, modified: last.modified };
    if current != recorded {
        return Err(refuse(RefusalCode::ChangedOutside));
    }
    if seen.is_some_and(|(_, mark)| current != *mark) {
        return Err(refuse(RefusalCode::ChangedOutside));
    }
    // Check current project's own original video (even if project is not yet saved on disk).
    if is_same_file(&last.path, &project.video)
        || (!long_path(&project.video).is_file()
            && project.source.as_ref().is_some_and(|s| s.bytes == current.bytes && s.modified == current.modified))
    {
        return Err(refuse(RefusalCode::OriginalVideo));
    }
    let originals = Originals::find(projects);
    if originals.match_original(&last.path, Some((current.bytes, current.modified))).is_some() {
        return Err(refuse(RefusalCode::OriginalVideo));
    }
    if originals.incomplete {
        return Err(refuse(RefusalCode::Unsure));
    }
    let same_container = last
        .path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case(video.container.extension()));
    if !same_container {
        return Err(refuse(RefusalCode::OtherContainer));
    }
    let same_kind = match last.adds {
        Some(adds) => adds == project.adds,
        None => name_for(&last.path, project.adds) == last.path,
    };
    if !same_kind {
        return Err(refuse(RefusalCode::OtherKind));
    }
    if meta.permissions().readonly() {
        return Err(refuse(RefusalCode::ReadOnly));
    }
    if project.is_finished(Step::Write) {
        return Err(refuse(RefusalCode::NothingChanged));
    }
    Ok(last.path.clone())
}

/// Checks whether another program currently holds `path` open, retrying briefly so antivirus scans pass.
///
/// Called when the user clicks Export (not during final placement, where a viewer with delete-share should not abort a long encode).
pub fn check_free_to_replace(path: &Path) -> Result<(), Refusal> {
    check_free_to_replace_with_cancel(path, Duration::from_secs(1), None)
}

/// Like `check_free_to_replace`, stopping immediately if `job` is cancelled during the retry window.
pub fn check_free_to_replace_with_cancel(path: &Path, retry_limit: Duration, job: Option<&Job>) -> Result<(), Refusal> {
    let target = long_path(path);
    let meta = match fs::symlink_metadata(&target) {
        Ok(meta) => meta,
        Err(_) => return Err(refuse(RefusalCode::Gone)),
    };
    if meta.file_type().is_symlink() {
        return Err(refuse(RefusalCode::ChangedOutside));
    }
    if !meta.is_file() {
        return Err(refuse(RefusalCode::Gone));
    }
    if meta.permissions().readonly() {
        return Err(refuse(RefusalCode::ReadOnly));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const DELETE: u32 = 0x0001_0000;
        const FILE_READ_ATTRIBUTES: u32 = 0x0080;
        const ERROR_ACCESS_DENIED: i32 = 5;
        const ERROR_SHARING_VIOLATION: i32 = 32;

        let started = Instant::now();
        loop {
            if job.is_some_and(Job::is_cancelled) {
                return Ok(());
            }
            match fs::OpenOptions::new().access_mode(DELETE | FILE_READ_ATTRIBUTES).share_mode(0).open(&target) {
                Ok(_) => return Ok(()),
                Err(e) if e.kind() == io::ErrorKind::NotFound => return Err(refuse(RefusalCode::Gone)),
                Err(e) if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => {
                    if started.elapsed() >= retry_limit {
                        return Err(refuse(RefusalCode::InUse));
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(e) if e.raw_os_error() == Some(ERROR_ACCESS_DENIED) => return Err(refuse(RefusalCode::ReadOnly)),
                Err(_) => return Err(refuse(RefusalCode::InUse)),
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (retry_limit, job);
        Ok(())
    }
}

#[cfg(test)]
pub(crate) fn check_free_to_replace_for(path: &Path, retry_limit: Duration) -> Result<(), Refusal> {
    check_free_to_replace_with_cancel(path, retry_limit, None)
}

/// Resolves a guaranteed-free output path for a new video. Returns `(path, name_taken)`.
pub fn resolve_new(project: &Project, video: &Video, at: Option<&NamedPlace>) -> Result<(PathBuf, bool), Refusal> {
    let Some(named) = at else {
        return Ok((default_new_place(project, video), false));
    };
    let is_film_folder = project.film.as_ref().is_some_and(|film| film.folder == named.folder);
    let folder_ok = named.folder.is_absolute() && (long_path(&named.folder).is_dir() || is_film_folder);
    if !folder_ok {
        return Err(refuse(RefusalCode::FolderGone));
    }
    let stem = validate_stem(&named.stem)?;
    let ext = video.container.extension();
    let wanted = named.folder.join(format!("{stem}.{ext}"));
    if wanted.to_string_lossy().encode_utf16().count() > MAX_PATH_UTF16 {
        return Err(Refusal {
            code: RefusalCode::BadName,
            message: "Tên tệp cộng với đường dẫn thư mục quá dài. Hãy đặt tên ngắn hơn.".into(),
        });
    }
    if path_exists(&wanted) {
        let next = next_free_name(&wanted, project.adds);
        Ok((next, true))
    } else {
        Ok((wanted, false))
    }
}

fn validate_stem(raw: &str) -> Result<&str, Refusal> {
    let stem = raw.trim();
    if stem.is_empty() {
        return Err(Refusal { code: RefusalCode::BadName, message: "Hãy nhập tên tệp.".into() });
    }
    if stem == "." || stem == ".." || stem.ends_with('.') {
        return Err(refuse(RefusalCode::BadName));
    }
    if stem.chars().any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c)) {
        return Err(refuse(RefusalCode::BadName));
    }
    let first = stem.split('.').next().unwrap_or_default().trim_end();
    if is_reserved(first) {
        return Err(refuse(RefusalCode::BadName));
    }
    Ok(stem)
}

fn path_exists(path: &Path) -> bool {
    fs::symlink_metadata(long_path(path)).is_ok()
}

/// Computes the next free numbered path from `wanted`, continuing cleanly after `(<label> N)` without producing `"2 2"`.
fn next_free_name(wanted: &Path, adds: Adds) -> PathBuf {
    let base = without_number(wanted, adds);
    let start = existing_number(wanted, adds).map_or(2, |n| n.saturating_add(1));
    free_name_from(&base, start)
}

fn existing_number(path: &Path, adds: Adds) -> Option<u32> {
    let stem = path.file_stem()?.to_string_lossy();
    let label = adds.label();
    stem.strip_suffix(')')?.rsplit_once(&format!(" ({label} "))?.1.parse::<u32>().ok()
}

fn free_name_from(base: &Path, start: u32) -> PathBuf {
    let stem = base.file_stem().unwrap_or_default().to_string_lossy();
    let extension = base.extension().unwrap_or_default().to_string_lossy();
    let (stem, end) = stem.strip_suffix(')').map_or((&*stem, ""), |stem| (stem, ")"));
    (start..)
        .map(|i| base.with_file_name(format!("{stem} {i}{end}.{extension}")))
        .find(|path| !path_exists(path))
        .unwrap_or_default()
}

/// Builds a read-only `ExportPlan` for the Export dialog (or for validation on click).
pub fn build_plan(
    studio: &Studio,
    projects: &Path,
    project: &Project,
    video: &Video,
    words: &Words,
    adds: Adds,
    burn_subtitles: bool,
    place: Option<&Place>,
) -> ExportPlan {
    let mut trial = project.clone();
    trial.change_result(adds, burn_subtitles);
    let folder = projects.join(&project.id);
    let (to_read, read_aloud) = lines_to_read(&folder, &trial, words);
    let outdated_words = trial.adds.voice() && reads_other_words(&folder, &trial, words);
    let replace = plan_replace(projects, &trial, video);

    let (new_place, name_taken, target_folder, mut refusal) = match place {
        None => {
            let new_place = default_new_place(&trial, video);
            let folder = new_place.parent().unwrap_or(trial.first_folder()).to_path_buf();
            (new_place, false, folder, None)
        }
        Some(Place::New { at }) => match resolve_new(&trial, video, at.as_ref()) {
            Ok((path, taken)) => {
                let folder = path.parent().unwrap_or(trial.first_folder()).to_path_buf();
                (path, taken, folder, None)
            }
            Err(err) => {
                let fallback = default_new_place(&trial, video);
                let folder = at
                    .as_ref()
                    .filter(|n| n.folder.is_absolute() && long_path(&n.folder).is_dir())
                    .map(|n| n.folder.clone())
                    .unwrap_or_else(|| fallback.parent().unwrap_or(trial.first_folder()).to_path_buf());
                (fallback, false, folder, Some(err))
            }
        },
        Some(Place::Replace { path, seen }) => {
            let new_place = default_new_place(&trial, video);
            let folder = path.parent().unwrap_or(trial.first_folder()).to_path_buf();
            let err = check_replace(projects, &trial, video, Some((path, seen)))
                .and_then(|verified| check_free_to_replace(&verified))
                .err();
            (new_place, false, folder, err)
        }
    };

    let (needed_bytes, free_bytes, space_refusal) = studio.space_for_export(&trial, &target_folder);
    if refusal.is_none() {
        refusal = space_refusal;
    }

    ExportPlan {
        new_place,
        name_taken,
        replace,
        refusal,
        lines_to_read: to_read,
        lines_read_aloud: read_aloud,
        outdated_words,
        needed_bytes,
        free_bytes,
    }
}

fn plan_replace(projects: &Path, trial: &Project, video: &Video) -> Option<ReplacePlan> {
    let Some(last) = trial.exports.last() else {
        let path = trial.output.as_ref().filter(|p| long_path(p).is_file())?;
        return Some(ReplacePlan { path: path.clone(), seen: None, refusal: Some(refuse(RefusalCode::NotOurs)) });
    };
    match check_replace(projects, trial, video, None) {
        Ok(path) => Some(ReplacePlan {
            path,
            seen: Some(FileMark { bytes: last.bytes, modified: last.modified }),
            refusal: None,
        }),
        Err(refusal) => Some(ReplacePlan { path: last.path.clone(), seen: None, refusal: Some(refusal) }),
    }
}

/// Atomically moves `part` into place, returning the actual final path.
///
/// - When `replaces` is `None`: never overwrites any existing file; retries with the next free number on collision
///   and retries briefly on transient sharing violations (antivirus scans).
/// - When `replaces` is `Some(seen)`: performs a full final safety check right before replacing `out`,
///   retrying briefly on transient sharing violations with full re-verification on each retry.
pub fn put_in_place(
    part: &Path,
    out: &Path,
    adds: Adds,
    replaces: Option<&FileMark>,
    job: Option<&Job>,
    check: impl Fn() -> Result<(), Refusal>,
) -> Result<PathBuf, String> {
    put_in_place_for(part, out, adds, replaces, PLACE_RETRY_LIMIT, job, check)
}

pub(crate) fn put_in_place_for(
    part: &Path,
    out: &Path,
    adds: Adds,
    replaces: Option<&FileMark>,
    retry_limit: Duration,
    job: Option<&Job>,
    check: impl Fn() -> Result<(), Refusal>,
) -> Result<PathBuf, String> {
    match replaces {
        None => put_new(part, out, adds, retry_limit, job),
        Some(seen) => put_replace(part, out, seen, retry_limit, job, check),
    }
}

fn cancelled_err() -> String {
    "Đã dừng.".into()
}

fn put_new(part: &Path, out: &Path, adds: Adds, retry_limit: Duration, job: Option<&Job>) -> Result<PathBuf, String> {
    let mut candidate = out.to_path_buf();
    let base = without_number(out, adds);
    let mut next_number = existing_number(out, adds).map_or(2, |n| n.saturating_add(1));
    let started = Instant::now();
    for _ in 0..100 {
        loop {
            if job.is_some_and(Job::is_cancelled) {
                return Err(cancelled_err());
            }
            match move_no_replace(part, &candidate) {
                Ok(()) => return Ok(candidate),
                Err(e) if is_already_exists(&e) => {
                    candidate = free_name_from(&base, next_number);
                    next_number = existing_number(&candidate, adds).unwrap_or(next_number).saturating_add(1);
                    break;
                }
                Err(e) if is_sharing_violation(&e) && started.elapsed() < retry_limit => {
                    std::thread::sleep(Duration::from_millis(50));
                    if job.is_some_and(Job::is_cancelled) {
                        return Err(cancelled_err());
                    }
                }
                Err(e) => return Err(format!("Không ghi được {}: {e}", candidate.display())),
            }
        }
    }
    Err("Không tìm được tên tệp còn trống để lưu video.".into())
}

#[cfg(windows)]
fn move_no_replace(part: &Path, dst: &Path) -> io::Result<()> {
    use super::write_video::windows_wide_path;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVE_FILE_FLAGS};

    let src_w = windows_wide_path(part);
    let dst_w = windows_wide_path(dst);
    unsafe { MoveFileExW(PCWSTR(src_w.as_ptr()), PCWSTR(dst_w.as_ptr()), MOVE_FILE_FLAGS(0)) }
        .map_err(|_| io::Error::last_os_error())
}

#[cfg(not(windows))]
fn move_no_replace(part: &Path, dst: &Path) -> io::Result<()> {
    fs::hard_link(part, dst)?;
    let _ = fs::remove_file(part);
    Ok(())
}

fn is_already_exists(e: &io::Error) -> bool {
    if e.kind() == io::ErrorKind::AlreadyExists {
        return true;
    }
    #[cfg(windows)]
    {
        matches!(e.raw_os_error(), Some(80 | 183))
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn is_sharing_violation(e: &io::Error) -> bool {
    #[cfg(windows)]
    {
        e.raw_os_error() == Some(32)
    }
    #[cfg(not(windows))]
    {
        let _ = e;
        false
    }
}

#[cfg(windows)]
fn put_replace(
    part: &Path,
    out: &Path,
    seen: &FileMark,
    retry_limit: Duration,
    job: Option<&Job>,
    check: impl Fn() -> Result<(), Refusal>,
) -> Result<PathBuf, String> {
    let started = Instant::now();
    loop {
        if job.is_some_and(Job::is_cancelled) {
            return Err(cancelled_err());
        }
        match put_replace_once(part, out, seen, job, &check) {
            Ok(path) => return Ok(path),
            Err((true, _)) if started.elapsed() < retry_limit => {
                std::thread::sleep(Duration::from_millis(50));
                if job.is_some_and(Job::is_cancelled) {
                    return Err(cancelled_err());
                }
            }
            Err((_, message)) => return Err(message),
        }
    }
}

/// Single attempt to safely replace `out`. Error bool is `true` only when a transient sharing violation (error 32) occurred.
#[cfg(windows)]
fn put_replace_once(
    part: &Path,
    out: &Path,
    seen: &FileMark,
    job: Option<&Job>,
    check: &impl Fn() -> Result<(), Refusal>,
) -> Result<PathBuf, (bool, String)> {
    use super::write_video::windows_wide_path;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_NORMAL,
        FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ, OPEN_EXISTING,
    };

    const DELETE: u32 = 0x0001_0000;
    const ERROR_ACCESS_DENIED: i32 = 5;
    const ERROR_SHARING_VIOLATION: i32 = 32;

    struct Guard(HANDLE);
    impl Drop for Guard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }

    let part_long = long_path(part);
    let out_long = long_path(out);

    let meta = fs::symlink_metadata(&out_long).map_err(|_| (false, refuse(RefusalCode::Gone).message))?;
    if meta.file_type().is_symlink() {
        return Err((false, refuse(RefusalCode::ChangedOutside).message));
    }
    if meta.permissions().readonly() {
        return Err((false, refuse(RefusalCode::ReadOnly).message));
    }

    let wide = windows_wide_path(out);
    // Hold DELETE | FILE_READ_ATTRIBUTES with only READ | DELETE sharing so nobody can open for writing while we check.
    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            DELETE | FILE_READ_ATTRIBUTES.0,
            FILE_SHARE_READ | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )
    }
    .map_err(|_| {
        let e = io::Error::last_os_error();
        match e.raw_os_error() {
            Some(ERROR_SHARING_VIOLATION) => (true, refuse(RefusalCode::InUse).message),
            Some(ERROR_ACCESS_DENIED) => (false, refuse(RefusalCode::ReadOnly).message),
            _ if e.kind() == io::ErrorKind::NotFound => (false, refuse(RefusalCode::Gone).message),
            _ => (false, format!("Không ghi được {}: {e}", out.display())),
        }
    })?;
    if handle == INVALID_HANDLE_VALUE {
        return Err((false, refuse(RefusalCode::Gone).message));
    }
    let guard = Guard(handle);

    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(guard.0, &mut info) }.map_err(|_| (false, refuse(RefusalCode::ChangedOutside).message))?;
    let handle_mark = file_mark_from_info(&info).ok_or_else(|| (false, refuse(RefusalCode::ChangedOutside).message))?;
    if &handle_mark != seen {
        return Err((false, refuse(RefusalCode::ChangedOutside).message));
    }
    let handle_id = super::write_video::file_id_from_parts(info.dwVolumeSerialNumber, info.nFileIndexHigh, info.nFileIndexLow);
    check().map_err(|r| (false, r.message))?;
    // Re-verify path identity and mark immediately before rename so an atomic swap during `check()` cannot be overwritten.
    verify_target_path(&out_long, out, &handle_mark, handle_id)?;
    if job.is_some_and(Job::is_cancelled) {
        return Err((false, cancelled_err()));
    }

    match fs::rename(&part_long, &out_long) {
        Ok(()) => Ok(out.to_path_buf()),
        Err(e) if e.raw_os_error() == Some(ERROR_ACCESS_DENIED) => {
            // Network shares (UNC) reject rename while the target handle is open: release, re-check, and rename immediately.
            drop(guard);
            put_replace_unc_fallback_with_id(&part_long, &out_long, out, seen, handle_id, job, check)
        }
        Err(e) if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => Err((true, refuse(RefusalCode::InUse).message)),
        Err(e) => Err((false, format!("Không ghi được {}: {e}", out.display()))),
    }
}

/// Re-verifies that `out` on disk still refers to the same non-symlink regular file with the expected `FileMark` and file ID.
#[cfg(windows)]
fn verify_target_path(
    out_long: &Path,
    out: &Path,
    expected_mark: &FileMark,
    expected_id: Option<(u32, u32, u32)>,
) -> Result<(), (bool, String)> {
    let meta = fs::symlink_metadata(out_long).map_err(|_| (false, refuse(RefusalCode::Gone).message))?;
    if meta.file_type().is_symlink() {
        return Err((false, refuse(RefusalCode::ChangedOutside).message));
    }
    if !meta.is_file() {
        return Err((false, refuse(RefusalCode::Gone).message));
    }
    if meta.permissions().readonly() {
        return Err((false, refuse(RefusalCode::ReadOnly).message));
    }
    let modified = meta.modified().map_err(|_| (false, refuse(RefusalCode::ChangedOutside).message))?;
    let current = FileMark { bytes: meta.len(), modified };
    if &current != expected_mark {
        return Err((false, refuse(RefusalCode::ChangedOutside).message));
    }
    if super::write_video::file_id(out) != expected_id {
        return Err((false, refuse(RefusalCode::ChangedOutside).message));
    }
    Ok(())
}

/// Network-share fallback test entry point: captures the current file ID and delegates to the full check-and-rename path.
#[cfg(all(windows, test))]
pub(crate) fn put_replace_unc_fallback(
    part_long: &Path,
    out_long: &Path,
    out: &Path,
    seen: &FileMark,
    job: Option<&Job>,
    check: &impl Fn() -> Result<(), Refusal>,
) -> Result<PathBuf, (bool, String)> {
    let expected_id = super::write_video::file_id(out);
    put_replace_unc_fallback_with_id(part_long, out_long, out, seen, expected_id, job, check)
}

#[cfg(windows)]
fn put_replace_unc_fallback_with_id(
    part_long: &Path,
    out_long: &Path,
    out: &Path,
    seen: &FileMark,
    expected_id: Option<(u32, u32, u32)>,
    job: Option<&Job>,
    check: &impl Fn() -> Result<(), Refusal>,
) -> Result<PathBuf, (bool, String)> {
    const ERROR_ACCESS_DENIED: i32 = 5;
    const ERROR_SHARING_VIOLATION: i32 = 32;

    verify_target_path(out_long, out, seen, expected_id)?;
    check().map_err(|r| (false, r.message))?;
    verify_target_path(out_long, out, seen, expected_id)?;
    if job.is_some_and(Job::is_cancelled) {
        return Err((false, cancelled_err()));
    }
    fs::rename(part_long, out_long).map(|()| out.to_path_buf()).map_err(|e| match e.raw_os_error() {
        Some(ERROR_SHARING_VIOLATION) => (true, refuse(RefusalCode::InUse).message),
        // The server also says so when somebody reads the file. That it is not read-only was seen just now.
        Some(ERROR_ACCESS_DENIED) => classify_unc_rename_access_denied(out_long, out, &e),
        _ => (false, format!("Không ghi được {}: {e}", out.display())),
    })
}

#[cfg(windows)]
pub(crate) fn classify_unc_rename_access_denied(out_long: &Path, out: &Path, rename_err: &io::Error) -> (bool, String) {
    use std::os::windows::fs::OpenOptionsExt;
    const ERROR_SHARING_VIOLATION: i32 = 32;

    match fs::OpenOptions::new().access_mode(0x0001_0080).share_mode(0).open(out_long) {
        Err(e) if e.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => (true, refuse(RefusalCode::InUse).message),
        // The reader may have closed between `fs::rename` and this probe: retry so the next attempt can succeed,
        // while keeping the real write error if retries expire (e.g., folder ACL denies rename).
        Ok(_) => (true, format!("Không ghi được {}: {rename_err}", out.display())),
        _ => (false, format!("Không ghi được {}: {rename_err}", out.display())),
    }
}

#[cfg(windows)]
pub(crate) fn file_mark_from_info(info: &windows::Win32::Storage::FileSystem::BY_HANDLE_FILE_INFORMATION) -> Option<FileMark> {
    /// 100-nanosecond ticks between 1601-01-01 (Windows FILETIME epoch) and 1970-01-01 (Unix epoch).
    const WINDOWS_TO_UNIX_TICKS: u64 = 116_444_736_000_000_000;
    const TICKS_PER_SECOND: u64 = 10_000_000;

    let bytes = ((info.nFileSizeHigh as u64) << 32) | (info.nFileSizeLow as u64);
    let ticks = ((info.ftLastWriteTime.dwHighDateTime as u64) << 32) | (info.ftLastWriteTime.dwLowDateTime as u64);
    let unix_ticks = ticks.checked_sub(WINDOWS_TO_UNIX_TICKS)?;
    let modified = SystemTime::UNIX_EPOCH + Duration::new(unix_ticks / TICKS_PER_SECOND, ((unix_ticks % TICKS_PER_SECOND) * 100) as u32);
    Some(FileMark { bytes, modified })
}

#[cfg(not(windows))]
fn put_replace(
    part: &Path,
    out: &Path,
    seen: &FileMark,
    _retry_limit: Duration,
    job: Option<&Job>,
    check: impl Fn() -> Result<(), Refusal>,
) -> Result<PathBuf, String> {
    if job.is_some_and(Job::is_cancelled) {
        return Err(cancelled_err());
    }
    let meta = fs::symlink_metadata(out).map_err(|_| refuse(RefusalCode::Gone).message)?;
    if meta.file_type().is_symlink() {
        return Err(refuse(RefusalCode::ChangedOutside).message);
    }
    if meta.permissions().readonly() {
        return Err(refuse(RefusalCode::ReadOnly).message);
    }
    let current = FileMark::of(out).map_err(|_| refuse(RefusalCode::Gone).message)?;
    if &current != seen {
        return Err(refuse(RefusalCode::ChangedOutside).message);
    }
    check().map_err(|r| r.message)?;
    if job.is_some_and(Job::is_cancelled) {
        return Err(cancelled_err());
    }
    fs::rename(part, out).map(|()| out.to_path_buf()).map_err(|e| format!("Không ghi được {}: {e}", out.display()))
}

/// Returns true only when the project's latest recorded exported video still exists on disk with its exact FileMark.
pub(crate) fn latest_export_intact(projects: &Path, id: &str) -> bool {
    Project::open(projects, id)
        .ok()
        .and_then(|project| project.exports.last().cloned())
        .is_some_and(|last| FileMark::of(&last.path).ok() == Some(FileMark { bytes: last.bytes, modified: last.modified }))
}

/// Returns true when `path` is a UNC network path (`\\server\share\...` or `\\?\UNC\...`).
fn is_unc_path(path: &Path) -> bool {
    let raw = path.as_os_str().to_string_lossy();
    raw.starts_with(r"\\") && !raw.starts_with(r"\\?\") || raw.starts_with(r"\\?\UNC\")
}

/// Synchronous variant for deterministic unit tests.
#[cfg(test)]
pub(crate) fn recover_pending_exports_sync(library: &Library) {
    let to_clean = prepare_recovery(library);
    if !to_clean.is_empty() {
        cleanup_recorded_parts(library, to_clean);
    }
}

/// Fast synchronous startup phase: finalizes exports that crashed right after rename, restores `before` settings,
/// drops invalid non-app entries from `stale_parts`, and collects valid `speech-bee-<8hex>.part` files for background cleanup.
/// Never touches previous exported video files on startup (so offline mapped/network drives cannot stall window creation).
pub fn prepare_recovery(library: &Library) -> Vec<(String, PathBuf)> {
    let mut to_clean = Vec::new();
    for mut project in library.projects() {
        let mut dirty = false;

        let before_len = project.stale_parts.len();
        project.stale_parts.retain(|path| is_app_temp_part(path));
        if project.stale_parts.len() != before_len {
            dirty = true;
        }
        for stale in &project.stale_parts {
            to_clean.push((project.id.clone(), stale.clone()));
        }

        if let Some(mut pending) = project.pending_export.clone() {
            if !pending.recovered {
                // If the app exited in the tiny window after rename but before the immediate save, recognize the placed video.
                let placed_after_rename = pending
                    .target
                    .as_ref()
                    .zip(pending.part_mark.as_ref())
                    .filter(|(target, _)| !is_unc_path(target))
                    .and_then(|(target, mark)| (FileMark::of(target).ok().as_ref() == Some(mark)).then(|| target.clone()));

                if let Some(placed) = placed_after_rename {
                    project.output = Some(placed.clone());
                    project.adds = pending.adds;
                    project.burn_subtitles = pending.burn_subtitles;
                    project.replaces = None;
                    if let Ok(export) = Export::of(&placed, None).map(|e| e.with_adds(pending.adds)) {
                        project.remember_export(export);
                    }
                    project.finish(Step::Write);
                    project.pending_export = None;
                } else {
                    project.restore_before_export(&pending.before);
                    pending.recovered = true;
                    project.pending_export = Some(pending);
                }
                dirty = true;
            }
        }

        if dirty {
            let _ = project.save(&library.projects);
        }
    }
    to_clean
}

/// Deletes recorded `speech-bee-<8hex>.part` files and forgets each path ONLY after it is confirmed removed
/// (or its parent folder exists and the file is already absent).
pub fn cleanup_recorded_parts(library: &Library, items: Vec<(String, PathBuf)>) {
    for (id, part) in items {
        if !remove_recorded_part(&part) {
            continue;
        }
        let _ = library.change(&id, |project| {
            project.stale_parts.retain(|p| p != &part);
            Ok(())
        });
    }
}

/// Returns `true` when `part` can safely be forgotten (deleted, invalid non-app name, or absent inside an existing folder).
/// Returns `false` when deletion failed (e.g., locked file or disconnected drive) so the next start will retry.
fn remove_recorded_part(part: &Path) -> bool {
    if !is_app_temp_part(part) {
        // Never delete paths that do not match `speech-bee-<8hex>.part`; forget the bogus entry.
        return true;
    }
    let target = long_path(part);
    match fs::symlink_metadata(&target) {
        Ok(meta) if meta.is_file() => fs::remove_file(&target).is_ok(),
        Ok(_) => true,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            // Only forget when the parent folder actually exists (distinguishes already-deleted from unplugged USB/offline share).
            part.parent().is_some_and(|dir| long_path(dir).is_dir())
        }
        Err(_) => false,
    }
}

#[cfg(test)]
#[path = "export_place_tests.rs"]
mod tests;
