use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_BYTES: u64 = 50 * 1024 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub enum StoreError {
    TooLarge,
    NotAFile,
    NotFound,
    Io(String),
}

impl StoreError {
    pub fn code(&self) -> String {
        match self {
            StoreError::TooLarge => "too_large".to_string(),
            StoreError::NotAFile => "not_a_file".to_string(),
            StoreError::NotFound => "not_found".to_string(),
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

// The counter keeps ids unique when two files land in the same millisecond.
fn new_dir(root: &Path) -> Result<std::path::PathBuf, StoreError> {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let dir = root.join(format!("{ms}-{}", COUNTER.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn saved(path: &Path, name: String, size: u64) -> SavedFile {
    SavedFile {
        path: path.to_string_lossy().into_owned(),
        name,
        size,
    }
}

pub fn store_bytes(root: &Path, name: &str, bytes: &[u8]) -> Result<SavedFile, StoreError> {
    check_size(bytes.len() as u64)?;
    let name = reduce_name(name);
    let path = new_dir(root)?.join(&name);
    fs::write(&path, bytes)?;
    Ok(saved(&path, name, bytes.len() as u64))
}

pub fn store_copy(root: &Path, source: &Path) -> Result<SavedFile, StoreError> {
    let meta = fs::metadata(source)?;
    if !meta.is_file() {
        return Err(StoreError::NotAFile);
    }
    check_size(meta.len())?;
    let name = reduce_name(
        &source
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
    );
    let path = new_dir(root)?.join(&name);
    let size = fs::copy(source, &path)?;
    // The file may have grown since the metadata check.
    if let Err(e) = check_size(size) {
        if let Some(dir) = path.parent() {
            let _ = fs::remove_dir_all(dir);
        }
        return Err(e);
    }
    Ok(saved(&path, name, size))
}

/// Folders younger than this may still be in use, so clearing leaves them.
pub const CLEAR_AFTER_MS: u128 = 60 * 60 * 1000;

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
/// A symlinked child is skipped: only real folders under `root` qualify.
pub fn clear_candidates(root: &Path, now_ms: u128, in_use: &HashSet<String>) -> Vec<Candidate> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let ms = folder_ms(&name)?;
            if now_ms.saturating_sub(ms) < CLEAR_AFTER_MS || in_use.contains(&name) {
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
    clear_candidates(root, now_ms, in_use)
        .into_iter()
        .filter(|c| fs::remove_dir_all(&c.path).is_ok())
        .map(|c| c.bytes)
        .sum()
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

    #[test]
    fn reduces_names_to_the_last_component() {
        for (given, want) in [
            ("../x.png", "x.png"),
            ("a/b.png", "b.png"),
            ("a\\b.png", "b.png"),
            ("", "file"),
            ("..", "file"),
            (".", "file"),
            ("ảnh chụp.png", "ảnh chụp.png"),
        ] {
            let dir = root();
            let saved = store_bytes(dir.path(), given, b"x").unwrap();
            assert_eq!(saved.name, want, "for {given:?}");
            assert!(saved.path.ends_with(want));
        }
    }

    #[test]
    fn same_name_twice_gets_different_paths_and_both_stay() {
        let dir = root();
        let a = store_bytes(dir.path(), "a.txt", b"one").unwrap();
        let b = store_bytes(dir.path(), "a.txt", b"two").unwrap();
        assert_ne!(a.path, b.path);
        assert_eq!(fs::read(&a.path).unwrap(), b"one");
        assert_eq!(fs::read(&b.path).unwrap(), b"two");
    }

    #[test]
    fn stores_the_bytes_and_reports_size() {
        let dir = root();
        let saved = store_bytes(dir.path(), "a.bin", &[1, 2, 3]).unwrap();
        assert_eq!(fs::read(&saved.path).unwrap(), vec![1, 2, 3]);
        assert_eq!(saved.size, 3);
        assert!(Path::new(&saved.path).starts_with(dir.path()));
    }

    #[test]
    fn check_size_accepts_the_limit_and_rejects_one_over() {
        assert_eq!(check_size(MAX_BYTES), Ok(()));
        assert_eq!(check_size(MAX_BYTES + 1), Err(StoreError::TooLarge));
    }

    #[test]
    fn copy_keeps_the_source_and_the_content() {
        let dir = root();
        let src = dir.path().join("src.txt");
        fs::write(&src, "hello").unwrap();
        let saved = store_copy(&dir.path().join("store"), &src).unwrap();
        assert_eq!(saved.name, "src.txt");
        assert_eq!(saved.size, 5);
        assert_eq!(fs::read_to_string(&saved.path).unwrap(), "hello");
        assert_eq!(fs::read_to_string(&src).unwrap(), "hello");
    }

    #[test]
    fn copy_accepts_exactly_the_limit_and_rejects_one_over() {
        let dir = root();
        let ok = dir.path().join("ok.bin");
        File::create(&ok).unwrap().set_len(MAX_BYTES).unwrap();
        let big = dir.path().join("big.bin");
        File::create(&big).unwrap().set_len(MAX_BYTES + 1).unwrap();
        let store = dir.path().join("store");
        assert_eq!(store_copy(&store, &ok).unwrap().size, MAX_BYTES);
        assert_eq!(store_copy(&store, &big), Err(StoreError::TooLarge));
    }

    #[test]
    fn copy_of_a_folder_is_not_a_file() {
        let dir = root();
        assert_eq!(
            store_copy(&dir.path().join("s"), dir.path()),
            Err(StoreError::NotAFile)
        );
    }

    #[test]
    fn copy_of_a_missing_path_is_not_found() {
        let dir = root();
        assert_eq!(
            store_copy(&dir.path().join("s"), &dir.path().join("nope")),
            Err(StoreError::NotFound)
        );
    }

    #[cfg(unix)]
    #[test]
    fn copy_follows_a_symlink_to_a_file() {
        let dir = root();
        let target = dir.path().join("t.txt");
        fs::write(&target, "linked").unwrap();
        let link = dir.path().join("l.txt");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let saved = store_copy(&dir.path().join("s"), &link).unwrap();
        assert_eq!(saved.name, "l.txt");
        assert_eq!(fs::read_to_string(&saved.path).unwrap(), "linked");
        assert!(
            !fs::symlink_metadata(&saved.path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }

    #[test]
    fn codes_are_the_wire_strings() {
        assert_eq!(StoreError::TooLarge.code(), "too_large");
        assert_eq!(StoreError::NotAFile.code(), "not_a_file");
        assert_eq!(StoreError::NotFound.code(), "not_found");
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

    #[test]
    fn folder_of_names_the_parent_folder() {
        let dir = root();
        let saved = store_bytes(dir.path(), "a.txt", b"x").unwrap();
        let name = folder_of(&saved).unwrap();
        assert!(dir.path().join(name).is_dir());
    }
}
