//! Copies the one transcript file of a conversation from one profile's `projects` folder to
//! another's, so a session of another profile can continue under the active one (SRS-FR-240).
//! Nothing else of the source profile is read or copied.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const COMPARE_CHUNK: usize = 64 * 1024;
const COPY_SUFFIX: &str = ".copy";
const TRANSCRIPT_EXTENSION: &str = "jsonl";

#[derive(Debug, PartialEq, Eq)]
pub enum CopyError {
    /// The source profile holds no transcript of the conversation.
    SourceMissing,
    /// The target holds a file that is not an earlier part of the source: copying would lose it.
    Exists,
    Failed(String),
}

/// `<projects>/<folder>/<conversation>.jsonl`, in whichever folder holds it.
pub fn find_transcript(projects: &Path, conversation: &str) -> Option<PathBuf> {
    let name = format!("{conversation}.{TRANSCRIPT_EXTENSION}");
    fs::read_dir(projects).ok()?.flatten().map(|e| e.path().join(&name)).find(|p| p.symlink_metadata().is_ok())
}

/// The target is replaced only when its bytes are the first bytes of the source, which is what an
/// earlier copy leaves after the conversation went on in the other profile. The source never
/// changes. A link on the transcript's own path, on either side, is refused.
pub fn copy_transcript(source_projects: &Path, target_projects: &Path, conversation: &str) -> Result<(), CopyError> {
    let source = find_transcript(source_projects, conversation).ok_or(CopyError::SourceMissing)?;
    let relative = source.strip_prefix(source_projects).map_err(|e| CopyError::Failed(e.to_string()))?;
    let target = target_projects.join(relative);
    let failed = |e: io::Error| CopyError::Failed(e.to_string());
    for root in [source_projects, target_projects] {
        if root.symlink_metadata().is_ok() {
            require_real_folder(root)?;
        }
    }
    require_real_folder(source.parent().expect("a transcript path has a folder"))?;
    require_regular_file(&source)?;
    let folder = target.parent().ok_or_else(|| CopyError::Failed("the target has no folder".into()))?;
    if folder.symlink_metadata().is_ok() {
        require_real_folder(folder)?;
    }
    if target.symlink_metadata().is_ok() {
        require_regular_file(&target)?;
        if !is_prefix(&target, &source).map_err(failed)? {
            return Err(CopyError::Exists);
        }
    }
    fs::create_dir_all(folder).map_err(failed)?;
    let mut name = target.file_name().expect("a transcript path ends in a file name").to_os_string();
    name.push(format!(".{}{COPY_SUFFIX}", uuid::Uuid::new_v4()));
    let temp = folder.join(name);
    let copied = copy_without_following(&source, &temp).and_then(|_| fs::rename(&temp, &target));
    if let Err(e) = copied {
        let _ = fs::remove_file(&temp);
        return Err(failed(e));
    }
    Ok(())
}

/// A folder, not a link or junction to one.
fn require_real_folder(folder: &Path) -> Result<(), CopyError> {
    match fs::symlink_metadata(folder) {
        Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => Ok(()),
        Ok(_) => Err(CopyError::Failed(format!("{} is not a plain folder", folder.display()))),
        Err(e) => Err(CopyError::Failed(e.to_string())),
    }
}

fn require_regular_file(file: &Path) -> Result<(), CopyError> {
    match fs::symlink_metadata(file) {
        Ok(meta) if meta.is_file() && !meta.file_type().is_symlink() => Ok(()),
        Ok(_) => Err(CopyError::Failed(format!("{} is not a plain file", file.display()))),
        Err(e) => Err(CopyError::Failed(e.to_string())),
    }
}

/// Opens the source without following a link that appeared since the check (Unix), and the temp file only if new.
fn copy_without_following(source: &Path, temp: &Path) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let mut from = options.open(source)?;
    let mut to = OpenOptions::new().write(true).create_new(true).open(temp)?;
    io::copy(&mut from, &mut to)?;
    #[cfg(unix)]
    to.set_permissions(from.metadata()?.permissions())?;
    to.sync_all()
}

/// Whether `shorter` holds exactly the first bytes of `longer`.
fn is_prefix(shorter: &Path, longer: &Path) -> io::Result<bool> {
    if fs::metadata(shorter)?.len() > fs::metadata(longer)?.len() {
        return Ok(false);
    }
    let (mut a, mut b) = (File::open(shorter)?, File::open(longer)?);
    let (mut left, mut right) = (vec![0u8; COMPARE_CHUNK], vec![0u8; COMPARE_CHUNK]);
    loop {
        let read = a.read(&mut left)?;
        if read == 0 {
            return Ok(true);
        }
        b.read_exact(&mut right[..read])?;
        if left[..read] != right[..read] {
            return Ok(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONVERSATION: &str = "8c102687-0b2a-44ee-8f64-bb9981560b42";
    const SLUG: &str = "-home-u-ezplan";

    struct Pair {
        source: tempfile::TempDir,
        target: tempfile::TempDir,
    }

    impl Pair {
        fn new(content: &str) -> Pair {
            let pair = Pair { source: tempfile::tempdir().unwrap(), target: tempfile::tempdir().unwrap() };
            fs::create_dir_all(pair.source.path().join(SLUG)).unwrap();
            fs::write(pair.source_file(), content).unwrap();
            pair
        }

        fn source_file(&self) -> PathBuf {
            self.source.path().join(SLUG).join(format!("{CONVERSATION}.jsonl"))
        }

        fn target_file(&self) -> PathBuf {
            self.target.path().join(SLUG).join(format!("{CONVERSATION}.jsonl"))
        }

        fn put_target(&self, content: &str) {
            fs::create_dir_all(self.target.path().join(SLUG)).unwrap();
            fs::write(self.target_file(), content).unwrap();
        }

        fn copy(&self) -> Result<(), CopyError> {
            copy_transcript(self.source.path(), self.target.path(), CONVERSATION)
        }
    }

    #[test]
    fn finds_the_transcript_in_its_folder() {
        let pair = Pair::new("one\n");
        assert_eq!(find_transcript(pair.source.path(), CONVERSATION), Some(pair.source_file()));
        assert_eq!(find_transcript(pair.target.path(), CONVERSATION), None);
    }

    #[test]
    fn copies_the_file_to_the_same_relative_path_and_leaves_the_source() {
        let pair = Pair::new("one\ntwo\n");
        pair.copy().unwrap();
        assert_eq!(fs::read_to_string(pair.target_file()).unwrap(), "one\ntwo\n");
        assert_eq!(fs::read_to_string(pair.source_file()).unwrap(), "one\ntwo\n");
    }

    #[test]
    fn copies_nothing_but_the_transcript() {
        let pair = Pair::new("one\n");
        fs::write(pair.source.path().join(SLUG).join("other.jsonl"), "x").unwrap();
        fs::write(pair.source.path().join(".credentials.json"), "SECRET").unwrap();
        pair.copy().unwrap();
        let copied: Vec<_> = fs::read_dir(pair.target.path().join(SLUG)).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        assert_eq!(copied, vec![format!("{CONVERSATION}.jsonl")]);
        assert!(!pair.target.path().join(".credentials.json").exists());
    }

    #[test]
    fn an_earlier_part_of_the_source_is_replaced() {
        let pair = Pair::new("one\ntwo\nthree\n");
        pair.put_target("one\ntwo\n");
        pair.copy().unwrap();
        assert_eq!(fs::read_to_string(pair.target_file()).unwrap(), "one\ntwo\nthree\n");
    }

    #[test]
    fn a_diverged_target_is_refused_and_left_alone() {
        let pair = Pair::new("one\ntwo\n");
        pair.put_target("one\nELSE\n");
        assert_eq!(pair.copy(), Err(CopyError::Exists));
        assert_eq!(fs::read_to_string(pair.target_file()).unwrap(), "one\nELSE\n");
    }

    #[test]
    fn a_longer_target_is_refused() {
        let pair = Pair::new("one\n");
        pair.put_target("one\ntwo\n");
        assert_eq!(pair.copy(), Err(CopyError::Exists));
    }

    #[test]
    fn a_conversation_the_source_does_not_hold_is_missing() {
        let pair = Pair::new("one\n");
        assert_eq!(copy_transcript(pair.source.path(), pair.target.path(), "11111111-1111-4111-8111-111111111111"), Err(CopyError::SourceMissing));
    }

    #[test]
    fn a_target_folder_that_is_a_file_fails_and_leaves_nothing_else() {
        let pair = Pair::new("one\n");
        fs::write(pair.target.path().join(SLUG), "in the way").unwrap();
        assert!(matches!(pair.copy(), Err(CopyError::Failed(_))));
        assert_eq!(fs::read_to_string(pair.target.path().join(SLUG)).unwrap(), "in the way");
        assert_eq!(fs::read_dir(pair.target.path()).unwrap().count(), 1);
    }

    #[test]
    fn two_copies_at_once_do_not_share_a_temp_file() {
        let pair = Pair::new("one\ntwo\n");
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| pair.copy().unwrap());
            }
        });
        assert_eq!(fs::read_to_string(pair.target_file()).unwrap(), "one\ntwo\n");
        assert_eq!(fs::read_dir(pair.target.path().join(SLUG)).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_source_that_is_a_link_is_refused_and_nothing_is_copied() {
        let pair = Pair::new("one\n");
        let secret = pair.source.path().join("secret.txt");
        fs::write(&secret, "TOKEN").unwrap();
        fs::remove_file(pair.source_file()).unwrap();
        std::os::unix::fs::symlink(&secret, pair.source_file()).unwrap();
        assert!(matches!(pair.copy(), Err(CopyError::Failed(_))));
        assert!(!pair.target_file().exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_target_file_that_is_a_link_is_refused_and_its_destination_untouched() {
        let pair = Pair::new("one\ntwo\n");
        let elsewhere = tempfile::tempdir().unwrap();
        let victim = elsewhere.path().join("victim.txt");
        fs::write(&victim, "one\n").unwrap();
        fs::create_dir_all(pair.target.path().join(SLUG)).unwrap();
        std::os::unix::fs::symlink(&victim, pair.target_file()).unwrap();
        assert!(matches!(pair.copy(), Err(CopyError::Failed(_))));
        assert_eq!(fs::read_to_string(&victim).unwrap(), "one\n");
    }

    #[cfg(windows)]
    #[test]
    fn a_target_folder_that_is_a_junction_is_never_written_through() {
        let pair = Pair::new("one\n");
        let elsewhere = tempfile::tempdir().unwrap();
        junction::create(elsewhere.path(), pair.target.path().join(SLUG)).unwrap();
        assert!(matches!(pair.copy(), Err(CopyError::Failed(_))));
        assert_eq!(fs::read_dir(elsewhere.path()).unwrap().count(), 0);
    }
}
