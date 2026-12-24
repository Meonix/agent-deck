use std::collections::HashSet;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum StoreError {
    TooLarge,
    NotAFile,
    NotFound,
    Cancelled,
    /// No attach in progress under that id.
    Unknown,
    Io(String),
}

impl StoreError {
    pub fn code(&self) -> String {
        match self {
            StoreError::TooLarge => "too_large".to_string(),
            StoreError::NotAFile => "not_a_file".to_string(),
            StoreError::NotFound => "not_found".to_string(),
            StoreError::Cancelled => "cancelled".to_string(),
            StoreError::Unknown => "unknown_upload".to_string(),
            StoreError::Io(text) => text.clone(),
        }
    }
}

impl From<io::Error> for StoreError {
    fn from(e: io::Error) -> Self {
        if e.kind() == io::ErrorKind::NotFound {
            StoreError::NotFound
        } else {
            StoreError::Io(e.to_string())
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SavedFile {
    pub path: String,
    pub name: String,
    pub size: u64,
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub(crate) fn check_size(len: u64) -> Result<(), StoreError> {
    if len > MAX_BYTES {
        Err(StoreError::TooLarge)
    } else {
        Ok(())
    }
}

fn reduce_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or("");
    match last {
        "" | "." | ".." => "file".to_string(),
        other => other.to_string(),
    }
}

/// The name a dropped or picked path is stored under.
pub fn name_of(source: &Path) -> String {
    reduce_name(
        &source
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    )
}

// The counter keeps ids unique when two files land in the same millisecond.
fn new_dir(root: &Path) -> Result<PathBuf, StoreError> {
    let dir = root.join(format!("{}-{}", now_ms(), COUNTER.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

const PART: &str = ".part";

/// The extension of an image told by its first bytes (SRS-FR-215).
fn image_extension(head: &[u8]) -> Option<&'static str> {
    if head.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if head.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a") {
        Some("gif")
    } else if head.len() >= 12 && head.starts_with(b"RIFF") && &head[8..12] == b"WEBP" {
        Some("webp")
    } else {
        None
    }
}

/// A Prompt File being written into its own folder; its final name appears only at `finish`.
pub struct Staged {
    dir: PathBuf,
    name: String,
    file: fs::File,
    written: u64,
}

impl Staged {
    pub fn begin(root: &Path, name: &str, size: u64) -> Result<Staged, StoreError> {
        check_size(size)?;
        let dir = new_dir(root)?;
        let file = match fs::File::create(dir.join(PART)) {
            Ok(file) => file,
            Err(e) => {
                let _ = fs::remove_dir_all(&dir);
                return Err(e.into());
            }
        };
        Ok(Staged { dir, name: reduce_name(name), file, written: 0 })
    }

    /// The folder name, which ties the file to the pane that attached it.
    pub fn folder(&self) -> String {
        self.dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    }

    /// Returns the bytes written so far.
    pub fn append(&mut self, bytes: &[u8]) -> Result<u64, StoreError> {
        check_size(self.written + bytes.len() as u64)?;
        self.file.write_all(bytes)?;
        self.written += bytes.len() as u64;
        Ok(self.written)
    }

    /// Copies `source` in steps of `step` bytes, telling `progress` the bytes done after each one, and
    /// stops with `Cancelled` once `cancelled` says so.
    pub fn copy_from(
        &mut self,
        source: &Path,
        step: usize,
        mut progress: impl FnMut(u64),
        cancelled: impl Fn() -> bool,
    ) -> Result<(), StoreError> {
        let meta = fs::metadata(source)?;
        if !meta.is_file() {
            return Err(StoreError::NotAFile);
        }
        check_size(meta.len())?;
        let mut input = fs::File::open(source)?;
        let mut buf = vec![0u8; step];
        loop {
            if cancelled() {
                return Err(StoreError::Cancelled);
            }
            let read = input.read(&mut buf)?;
            if read == 0 {
                return Ok(());
            }
            // The file may have grown since the metadata check.
            self.append(&buf[..read])?;
            progress(self.written);
        }
    }

    pub fn finish(mut self) -> Result<SavedFile, StoreError> {
        self.file.flush()?;
        let part = self.dir.join(PART);
        let mut head = [0u8; 12];
        let read = fs::File::open(&part)?.read(&mut head)?;
        let stored = match image_extension(&head[..read]) {
            Some(ext) => format!("{}.{ext}", uuid::Uuid::new_v4().simple()),
            None => self.name.clone(),
        };
        let path = self.dir.join(stored);
        drop(self.file);
        fs::rename(&part, &path)?;
        Ok(SavedFile { path: path.to_string_lossy().into_owned(), name: self.name, size: self.written })
    }

    pub fn discard(self) {
        drop(self.file);
        let _ = fs::remove_dir_all(&self.dir);
    }
}

pub(crate) const HOUR_MS: u128 = 60 * 60 * 1000;

/// Folders younger than this may still be in use, so clearing leaves them.
pub const CLEAR_AFTER_MS: u128 = HOUR_MS;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub path: std::path::PathBuf,
    pub bytes: u64,
}

fn folder_ms(name: &str) -> Option<u128> {
    name.split('-').next()?.parse().ok()
}

// symlink_metadata never follows a link, so a link counts as its own few bytes at most.
fn tree_bytes(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.is_dir() {
        fs::read_dir(path)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| tree_bytes(&e.path()))
            .sum()
    } else if meta.is_file() {
        meta.len()
    } else {
        0
    }
}

/// Direct child folders of `root` at least an hour old whose name is not in `in_use`.
pub fn clear_candidates(root: &Path, now_ms: u128, in_use: &HashSet<String>) -> Vec<Candidate> {
    candidates(root, now_ms, CLEAR_AFTER_MS, in_use)
}

/// A symlinked child is skipped: only real folders under `root` qualify.
fn candidates(root: &Path, now_ms: u128, age_ms: u128, in_use: &HashSet<String>) -> Vec<Candidate> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let ms = folder_ms(&name)?;
            if now_ms.saturating_sub(ms) < age_ms || in_use.contains(&name) {
                return None;
            }
            let path = e.path();
            let bytes = tree_bytes(&path);
            Some(Candidate { path, bytes })
        })
        .collect()
}

/// Deletes the candidates and returns the bytes freed; a folder that cannot be removed frees nothing.
pub fn clear(root: &Path, now_ms: u128, in_use: &HashSet<String>) -> u64 {
    remove(clear_candidates(root, now_ms, in_use))
}

/// Prompt Files live this long unless an open pane still uses them (SRS-FR-253).
pub const EXPIRE_AFTER_MS: u128 = 7 * 24 * HOUR_MS;

pub fn expire(root: &Path, now_ms: u128, in_use: &HashSet<String>) -> u64 {
    remove(candidates(root, now_ms, EXPIRE_AFTER_MS, in_use))
}

fn remove(found: Vec<Candidate>) -> u64 {
    found.into_iter().filter(|c| fs::remove_dir_all(&c.path).is_ok()).map(|c| c.bytes).sum()
}

pub fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

/// The folder name a saved file lives in, which is how clearing finds its owner.
pub fn folder_of(saved: &SavedFile) -> Option<String> {
    Path::new(&saved.path)
        .parent()?
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    fn root() -> tempfile::TempDir {
        tempfile::tempdir().unwrap()
    }

    fn store(root: &Path, name: &str, bytes: &[u8]) -> Result<SavedFile, StoreError> {
        let mut staged = Staged::begin(root, name, bytes.len() as u64)?;
        staged.append(bytes)?;
        staged.finish()
    }

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";

    #[test]
    fn the_limit_is_the_window_s_50_mb() {
        // MAX_ATTACH_MB in src/components/attachments.ts must say the same.
        assert_eq!(MAX_BYTES, 50 * 1024 * 1024);
    }

    #[test]
    fn expiry_is_a_week_of_hours() {
        assert_eq!(CLEAR_AFTER_MS, HOUR_MS);
        assert_eq!(EXPIRE_AFTER_MS, 7 * 24 * HOUR_MS);
    }

    #[test]
    fn reduces_names_to_the_last_component() {
        for (given, want) in [
            ("../x.txt", "x.txt"),
            ("a/b.txt", "b.txt"),
            ("a\\b.txt", "b.txt"),
            ("", "file"),
            ("..", "file"),
            (".", "file"),
            ("ảnh chụp.txt", "ảnh chụp.txt"),
        ] {
            let dir = root();
            let saved = store(dir.path(), given, b"x").unwrap();
            assert_eq!(saved.name, want, "for {given:?}");
            assert!(saved.path.ends_with(want));
        }
    }

    #[test]
    fn same_name_twice_gets_different_paths_and_both_stay() {
        let dir = root();
        let a = store(dir.path(), "a.txt", b"one").unwrap();
        let b = store(dir.path(), "a.txt", b"two").unwrap();
        assert_ne!(a.path, b.path);
        assert_eq!(fs::read(&a.path).unwrap(), b"one");
        assert_eq!(fs::read(&b.path).unwrap(), b"two");
    }

    #[test]
    fn stores_the_appended_bytes_and_reports_size() {
        let dir = root();
        let mut staged = Staged::begin(dir.path(), "a.bin", 3).unwrap();
        assert_eq!(staged.append(&[1, 2]).unwrap(), 2);
        assert_eq!(staged.append(&[3]).unwrap(), 3);
        let saved = staged.finish().unwrap();
        assert_eq!(fs::read(&saved.path).unwrap(), vec![1, 2, 3]);
        assert_eq!(saved.size, 3);
        assert!(Path::new(&saved.path).starts_with(dir.path()));
    }

    #[test]
    fn the_final_name_shows_only_once_finished() {
        let dir = root();
        let mut staged = Staged::begin(dir.path(), "a.txt", 2).unwrap();
        staged.append(b"hi").unwrap();
        let folder = dir.path().join(staged.folder());
        assert!(!folder.join("a.txt").exists());
        staged.finish().unwrap();
        assert!(folder.join("a.txt").exists());
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    }

    #[test]
    fn an_image_is_named_by_its_first_bytes() {
        let webp = b"RIFF\0\0\0\0WEBPVP8 ";
        for (bytes, ext) in [
            (PNG, "png"),
            (&b"\xFF\xD8\xFF\xE0rest"[..], "jpg"),
            (&b"GIF87a...."[..], "gif"),
            (&b"GIF89a...."[..], "gif"),
            (&webp[..], "webp"),
        ] {
            let dir = root();
            let saved = store(dir.path(), "a.jpg", bytes).unwrap();
            let file = Path::new(&saved.path).file_name().unwrap().to_string_lossy().into_owned();
            let (stem, got) = file.split_once('.').unwrap();
            assert_eq!(got, ext, "for {ext}");
            assert_eq!(stem.len(), 32);
            assert!(stem.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
            assert_eq!(saved.name, "a.jpg");
        }
    }

    #[test]
    fn a_file_that_is_no_image_keeps_its_name() {
        let dir = root();
        let saved = store(dir.path(), "notes.png", b"just text").unwrap();
        assert!(saved.path.ends_with("notes.png"));
    }

    #[test]
    fn begin_refuses_a_declared_size_over_the_limit() {
        let dir = root();
        assert_eq!(Staged::begin(dir.path(), "a", MAX_BYTES + 1).err(), Some(StoreError::TooLarge));
        assert!(Staged::begin(dir.path(), "a", MAX_BYTES).is_ok());
    }

    #[test]
    fn appending_past_the_limit_is_too_large() {
        let dir = root();
        let mut staged = Staged::begin(dir.path(), "a", 1).unwrap();
        staged.append(&vec![0u8; MAX_BYTES as usize]).unwrap();
        assert_eq!(staged.append(&[0]), Err(StoreError::TooLarge));
    }

    #[test]
    fn a_discarded_store_leaves_nothing() {
        let dir = root();
        let mut staged = Staged::begin(dir.path(), "a.txt", 2).unwrap();
        staged.append(b"hi").unwrap();
        staged.discard();
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    fn copy(root: &Path, source: &Path) -> Result<SavedFile, StoreError> {
        let mut staged = Staged::begin(root, &name_of(source), 0)?;
        match staged.copy_from(source, 4, |_| {}, || false) {
            Ok(()) => staged.finish(),
            Err(e) => {
                staged.discard();
                Err(e)
            }
        }
    }

    #[test]
    fn copy_keeps_the_source_and_reports_each_step() {
        let dir = root();
        let src = dir.path().join("src.txt");
        fs::write(&src, "hello world").unwrap();
        let store = dir.path().join("store");
        let mut staged = Staged::begin(&store, &name_of(&src), 0).unwrap();
        let mut steps = Vec::new();
        staged.copy_from(&src, 4, |done| steps.push(done), || false).unwrap();
        assert_eq!(steps, vec![4, 8, 11]);
        let saved = staged.finish().unwrap();
        assert_eq!(saved.name, "src.txt");
        assert_eq!(saved.size, 11);
        assert_eq!(fs::read_to_string(&saved.path).unwrap(), "hello world");
        assert_eq!(fs::read_to_string(&src).unwrap(), "hello world");
    }

    #[test]
    fn a_cancelled_copy_stops_and_leaves_nothing() {
        let dir = root();
        let src = dir.path().join("src.txt");
        fs::write(&src, "hello world").unwrap();
        let store = dir.path().join("store");
        let mut staged = Staged::begin(&store, "src.txt", 0).unwrap();
        let steps = std::cell::Cell::new(0);
        let result = staged.copy_from(&src, 4, |_| steps.set(steps.get() + 1), || steps.get() >= 1);
        assert_eq!(result, Err(StoreError::Cancelled));
        assert_eq!(steps.get(), 1);
        staged.discard();
        assert_eq!(fs::read_dir(&store).unwrap().count(), 0);
    }

    #[test]
    fn copy_accepts_exactly_the_limit_and_rejects_one_over() {
        let dir = root();
        let ok = dir.path().join("ok.bin");
        File::create(&ok).unwrap().set_len(MAX_BYTES).unwrap();
        let big = dir.path().join("big.bin");
        File::create(&big).unwrap().set_len(MAX_BYTES + 1).unwrap();
        let store = dir.path().join("store");
        assert_eq!(copy(&store, &ok).unwrap().size, MAX_BYTES);
        assert_eq!(copy(&store, &big), Err(StoreError::TooLarge));
        assert_eq!(fs::read_dir(&store).unwrap().count(), 1);
    }

    #[test]
    fn copy_of_a_folder_is_not_a_file() {
        let dir = root();
        assert_eq!(copy(&dir.path().join("s"), dir.path()), Err(StoreError::NotAFile));
    }

    #[test]
    fn copy_of_a_missing_path_is_not_found() {
        let dir = root();
        assert_eq!(copy(&dir.path().join("s"), &dir.path().join("nope")), Err(StoreError::NotFound));
    }

    #[test]
    fn a_copied_image_is_named_by_its_first_bytes() {
        let dir = root();
        let src = dir.path().join("shot.jpg");
        fs::write(&src, PNG).unwrap();
        let saved = copy(&dir.path().join("s"), &src).unwrap();
        assert!(saved.path.ends_with(".png"));
        assert_eq!(saved.name, "shot.jpg");
    }

    #[cfg(unix)]
    #[test]
    fn copy_follows_a_symlink_to_a_file() {
        let dir = root();
        let target = dir.path().join("t.txt");
        fs::write(&target, "linked").unwrap();
        let link = dir.path().join("l.txt");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let saved = copy(&dir.path().join("s"), &link).unwrap();
        assert_eq!(saved.name, "l.txt");
        assert_eq!(fs::read_to_string(&saved.path).unwrap(), "linked");
        assert!(!fs::symlink_metadata(&saved.path).unwrap().file_type().is_symlink());
    }

    #[test]
    fn codes_are_the_wire_strings() {
        assert_eq!(StoreError::TooLarge.code(), "too_large");
        assert_eq!(StoreError::NotAFile.code(), "not_a_file");
        assert_eq!(StoreError::NotFound.code(), "not_found");
        assert_eq!(StoreError::Cancelled.code(), "cancelled");
        assert_eq!(StoreError::Io("disk full".into()).code(), "disk full");
    }

    const HOUR: u128 = CLEAR_AFTER_MS;
    const NOW: u128 = 10_000_000_000;

    fn folder(root: &Path, name: &str, bytes: usize) -> std::path::PathBuf {
        let dir = root.join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("f.bin"), vec![0u8; bytes]).unwrap();
        dir
    }

    fn none() -> HashSet<String> {
        HashSet::new()
    }

    #[test]
    fn clears_at_exactly_one_hour_and_keeps_younger() {
        let dir = root();
        let old = folder(dir.path(), &format!("{}-0", NOW - HOUR), 1);
        let young = folder(dir.path(), &format!("{}-1", NOW - HOUR + 1), 1);
        let found = clear_candidates(dir.path(), NOW, &none());
        assert_eq!(
            found.iter().map(|c| &c.path).collect::<Vec<_>>(),
            vec![&old]
        );
        clear(dir.path(), NOW, &none());
        assert!(!old.exists());
        assert!(young.exists());
    }

    #[test]
    fn an_old_folder_of_an_open_pane_stays_but_unknown_owner_goes() {
        let dir = root();
        let open = format!("{}-0", NOW - 2 * HOUR);
        let unknown = format!("{}-1", NOW - 2 * HOUR);
        folder(dir.path(), &open, 1);
        folder(dir.path(), &unknown, 1);
        let in_use = HashSet::from([open.clone()]);
        clear(dir.path(), NOW, &in_use);
        assert!(dir.path().join(&open).exists());
        assert!(!dir.path().join(&unknown).exists());
    }

    #[test]
    fn frees_the_bytes_of_what_it_deleted() {
        let dir = root();
        folder(dir.path(), &format!("{}-0", NOW - 2 * HOUR), 100);
        folder(dir.path(), &format!("{}-1", NOW - 3 * HOUR), 23);
        folder(dir.path(), &format!("{}-2", NOW), 999);
        let summary: u64 = clear_candidates(dir.path(), NOW, &none())
            .iter()
            .map(|c| c.bytes)
            .sum();
        assert_eq!(summary, 123);
        assert_eq!(clear(dir.path(), NOW, &none()), 123);
    }

    #[test]
    fn ignores_names_without_an_epoch_and_loose_files() {
        let dir = root();
        folder(dir.path(), "notes", 1);
        fs::write(dir.path().join(format!("{}-0", NOW - 2 * HOUR)), "file").unwrap();
        assert!(clear_candidates(dir.path(), NOW, &none()).is_empty());
        assert_eq!(clear(dir.path(), NOW, &none()), 0);
        assert!(dir.path().join("notes").exists());
    }

    #[test]
    fn a_missing_root_has_nothing_to_clear() {
        let dir = root();
        assert_eq!(clear(&dir.path().join("nope"), NOW, &none()), 0);
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_never_lead_outside_the_root() {
        let dir = root();
        let store = dir.path().join("prompt-files");
        let outside = dir.path().join("outside");
        fs::create_dir_all(&store).unwrap();
        let victim = folder(&outside, "keep", 5);
        let old = format!("{}-0", NOW - 2 * HOUR);
        std::os::unix::fs::symlink(&victim, store.join(&old)).unwrap();
        let inner = folder(&store, &format!("{}-1", NOW - 2 * HOUR), 1);
        std::os::unix::fs::symlink(&victim, inner.join("link")).unwrap();
        assert_eq!(clear(&store, NOW, &none()), 1);
        assert!(!inner.exists());
        assert!(victim.join("f.bin").exists());
    }

    const DAY: u128 = 24 * HOUR;

    #[test]
    fn expires_after_seven_days_unless_in_use() {
        let dir = root();
        let old = folder(dir.path(), &format!("{}-0", NOW - 8 * DAY), 1);
        let used = format!("{}-1", NOW - 8 * DAY);
        folder(dir.path(), &used, 1);
        let young = folder(dir.path(), &format!("{}-2", NOW - 6 * DAY), 1);
        expire(dir.path(), NOW, &HashSet::from([used.clone()]));
        assert!(!old.exists());
        assert!(dir.path().join(&used).exists());
        assert!(young.exists());
    }

    #[test]
    fn expires_at_exactly_seven_days() {
        let dir = root();
        let edge = folder(dir.path(), &format!("{}-0", NOW - 7 * DAY), 1);
        let inside = folder(dir.path(), &format!("{}-1", NOW - 7 * DAY + 1), 1);
        expire(dir.path(), NOW, &none());
        assert!(!edge.exists());
        assert!(inside.exists());
    }

    #[test]
    fn expiring_a_missing_root_is_no_error() {
        let dir = root();
        let missing = dir.path().join("nope");
        expire(&missing, NOW, &none());
        assert!(!missing.exists());
    }

    #[test]
    fn folder_of_names_the_parent_folder() {
        let dir = root();
        let saved = store(dir.path(), "a.txt", b"x").unwrap();
        let name = folder_of(&saved).unwrap();
        assert!(dir.path().join(name).is_dir());
    }
}
