//! Dọn bộ nhớ (SRS-FR-179, SRS-FR-180, SRS-FR-233): what each cleanup group would free, and deleting the chosen ones for good.

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::Serialize;

use crate::prompt_files::tree_bytes;

/// The fixed folders a clear may touch; the window only ever names groups, never a path.
#[derive(Debug, Clone, Default)]
pub struct Roots {
    /// `~/.Trash` on macOS; Windows has no trash group (SRS-FR-233).
    pub trash: Option<PathBuf>,
    /// The app's `prompt-files`.
    pub prompt_files: Option<PathBuf>,
    /// Claude Code's temp folder: `%TEMP%\claude` or `/tmp/claude-<uid>`.
    pub claude_tmp: Option<PathBuf>,
    pub shell_snapshots: Option<PathBuf>,
    pub todos: Option<PathBuf>,
    pub file_history: Option<PathBuf>,
    /// Where a transcript shows a conversation is alive.
    pub projects: Option<PathBuf>,
}

/// What the app still holds, so a clear leaves it alone.
#[derive(Debug, Clone, Default)]
pub struct Keep {
    /// The conversation of every Session Book entry.
    pub conversations: HashSet<String>,
    /// Unix seconds; a shell snapshot written since may belong to a running session.
    pub earliest_created: Option<u64>,
    /// Prompt File folders an open pane uses.
    pub prompt_folders_in_use: HashSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Total {
    pub group: &'static str,
    pub items: u64,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cleared {
    #[serde(flatten)]
    pub total: Total,
    pub failed: u64,
}

pub const GROUPS: [&str; 6] = ["trash", "prompt_files", "claude_tmp", "shell_snapshots", "todos", "file_history"];

const DAY: Duration = Duration::from_secs(24 * 3600);
const ID_LEN: usize = 36;

#[cfg(unix)]
fn euid() -> u32 {
    // SAFETY: `geteuid` takes no arguments and cannot fail.
    unsafe { libc::geteuid() }
}

/// The folder Claude Code's temp root sits in: the user's temp folder on Windows, `/tmp` elsewhere.
#[cfg(windows)]
pub fn system_temp() -> PathBuf {
    std::env::temp_dir()
}

#[cfg(unix)]
pub fn system_temp() -> PathBuf {
    PathBuf::from("/tmp")
}

#[cfg(windows)]
fn claude_tmp_name() -> String {
    "claude".to_string()
}

#[cfg(unix)]
fn claude_tmp_name() -> String {
    format!("claude-{}", euid())
}

/// Where the app's own groups live; a missing or relative `home` leaves out the trash.
pub fn system_roots(prompt_files: &Path, home: Option<&Path>, tmp: &Path) -> Roots {
    let trash = if cfg!(target_os = "macos") { home.filter(|h| h.is_absolute()).map(|h| h.join(".Trash")) } else { None };
    Roots { trash, prompt_files: Some(prompt_files.to_path_buf()), claude_tmp: Some(tmp.join(claude_tmp_name())), ..Roots::default() }
}

/// The groups that live in a profile's config folder.
pub fn config_roots(config_dir: &Path) -> Roots {
    Roots {
        shell_snapshots: Some(config_dir.join("shell-snapshots")),
        todos: Some(config_dir.join("todos")),
        file_history: Some(config_dir.join("file-history")),
        projects: Some(config_dir.join("projects")),
        ..Roots::default()
    }
}

/// The groups Dọn bộ nhớ lists, in `GROUPS` order: the trash only where there is one.
pub fn offered(roots: &Roots) -> Vec<&'static str> {
    GROUPS.into_iter().filter(|g| *g != "trash" || roots.trash.is_some()).collect()
}

/// The conversation id of a todo file named `<id>.json` or `<id>-agent-<id>.json`; anything else is not ours to judge.
fn todo_id(name: &str) -> Option<&str> {
    let id = name.get(..ID_LEN)?;
    let shaped = id.bytes().enumerate().all(|(i, b)| if matches!(i, 8 | 13 | 18 | 23) { b == b'-' } else { b.is_ascii_hexdigit() });
    let rest = &name[ID_LEN..];
    (shaped && (rest.is_empty() || rest == ".json" || rest.starts_with("-agent-"))).then_some(id)
}

fn is_old(meta: &fs::Metadata, now: SystemTime, floor: Duration) -> bool {
    meta.modified().ok().and_then(|at| now.duration_since(at).ok()).is_some_and(|age| age > floor)
}

/// Older than `floor` itself and in everything inside it: writing a nested file does not bump the folder's own time.
fn is_old_tree(path: &Path, meta: &fs::Metadata, now: SystemTime, floor: Duration) -> bool {
    is_old(meta, now, floor) && (!meta.is_dir() || entries(path).iter().all(|(inner, inner_meta)| is_old_tree(inner, inner_meta, now, floor)))
}

fn unix_secs(at: SystemTime) -> Option<u64> {
    at.duration_since(SystemTime::UNIX_EPOCH).ok().map(|d| d.as_secs())
}

#[cfg(windows)]
fn is_private_root(root: &Path) -> bool {
    fs::symlink_metadata(root).is_ok_and(|m| m.is_dir())
}

/// `/tmp` is shared: its `claude-<uid>` folder is ours only when it is a real folder of this user that nobody else can write.
#[cfg(unix)]
fn is_private_root(root: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    fs::symlink_metadata(root).is_ok_and(|m| m.is_dir() && m.uid() == euid() && m.mode() & 0o022 == 0)
}

/// The entries of `dir`; empty when it is missing or is itself a link, so a swapped-in link cannot widen the walk.
fn entries(dir: &Path) -> Vec<(PathBuf, fs::Metadata)> {
    if !fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
        return Vec::new();
    }
    let Ok(read) = fs::read_dir(dir) else { return Vec::new() };
    read.flatten().filter_map(|e| fs::symlink_metadata(e.path()).ok().map(|m| (e.path(), m))).collect()
}

fn name_of(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or_default()
}

/// The project folders under `projects`; `None` when they cannot be told for sure (a link, unreadable), so nothing is judged dead.
fn project_folders(projects: &Path) -> Option<Vec<PathBuf>> {
    match fs::symlink_metadata(projects) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Some(Vec::new()),
        Ok(m) if m.is_dir() => {}
        _ => return None,
    }
    let mut folders = Vec::new();
    for entry in fs::read_dir(projects).ok()? {
        let path = entry.ok()?.path();
        let meta = fs::symlink_metadata(&path).ok()?;
        if meta.file_type().is_symlink() || (meta.is_dir() && fs::read_dir(&path).is_err()) {
            return None;
        }
        if meta.is_dir() {
            folders.push(path);
        }
    }
    Some(folders)
}

/// The project folders of every profile; one that cannot be told makes the whole answer unknown.
fn all_project_folders<'a>(roots: impl Iterator<Item = &'a Roots>) -> Option<Vec<PathBuf>> {
    let mut all = Vec::new();
    for projects in roots.filter_map(|r| r.projects.as_ref()) {
        all.extend(project_folders(projects)?);
    }
    Some(all)
}

fn ms_of(now: SystemTime) -> u128 {
    now.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

/// The paths `group` would delete in one set of roots, each with its size.
fn candidates(group: &str, roots: &Roots, keep: &Keep, now: SystemTime, folders: &Option<Vec<PathBuf>>) -> Vec<(PathBuf, u64)> {
    if group == "prompt_files" {
        return roots.prompt_files.iter().flat_map(|root| crate::prompt_files::clear_candidates(root, ms_of(now), &keep.prompt_folders_in_use)).map(|c| (c.path, c.bytes)).collect();
    }
    paths(group, roots, keep, now, folders).into_iter().map(|p| { let bytes = tree_bytes(&p); (p, bytes) }).collect()
}

fn paths(group: &str, roots: &Roots, keep: &Keep, now: SystemTime, folders: &Option<Vec<PathBuf>>) -> Vec<PathBuf> {
    let under = |root: &Option<PathBuf>| root.iter().flat_map(|dir| entries(dir)).collect::<Vec<_>>();
    let dead = |id: &str| folders.as_ref().is_some_and(|folders| !keep.conversations.contains(id) && !folders.iter().any(|f| f.join(format!("{id}.jsonl")).is_file()));
    match group {
        "trash" => under(&roots.trash).into_iter().map(|(p, _)| p).collect(),
        "claude_tmp" => roots
            .claude_tmp
            .iter()
            .filter(|root| is_private_root(root))
            .flat_map(|root| entries(root))
            .filter(|(_, project)| project.is_dir())
            .flat_map(|(project, _)| entries(&project))
            .filter(|(path, m)| is_old_tree(path, m, now, DAY) && !keep.conversations.contains(name_of(path)))
            .map(|(p, _)| p)
            .collect(),
        "shell_snapshots" => under(&roots.shell_snapshots)
            .into_iter()
            .filter(|(_, m)| is_old(m, now, DAY) && keep.earliest_created.is_none_or(|created| m.modified().ok().and_then(unix_secs).is_some_and(|at| at < created)))
            .map(|(p, _)| p)
            .collect(),
        "todos" => under(&roots.todos).into_iter().filter(|(path, m)| is_old(m, now, DAY) && todo_id(name_of(path)).is_some_and(dead)).map(|(p, _)| p).collect(),
        "file_history" => under(&roots.file_history).into_iter().filter(|(path, m)| m.is_dir() && is_old_tree(path, m, now, DAY) && dead(name_of(path))).map(|(p, _)| p).collect(),
        _ => Vec::new(),
    }
}

/// An entry already gone counts as removed; nothing is removed through a parent that has become a link.
fn remove(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        match fs::symlink_metadata(parent) {
            Ok(meta) if meta.is_dir() => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            _ => return Err(io::Error::other("parent is not a plain folder")),
        }
    }
    let removed = match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(path),
        // A Windows link to a folder (junction or symlink) goes with remove_dir, which leaves its target alone.
        Ok(meta) if meta.file_type().is_symlink() => fs::remove_file(path).or_else(|_| fs::remove_dir(path)),
        Ok(_) => fs::remove_file(path),
        Err(e) => Err(e),
    };
    match removed {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// What a clear of each offered group would delete now, over `roots` and each profile's config folder; deletes nothing.
pub fn scan(roots: &Roots, profiles: &[Roots], keep: &Keep, now: SystemTime) -> Vec<Total> {
    let folders = all_project_folders(std::iter::once(roots).chain(profiles));
    offered(roots)
        .into_iter()
        .map(|group| {
            let found: Vec<(PathBuf, u64)> = std::iter::once(roots).chain(profiles).flat_map(|r| candidates(group, r, keep, now, &folders)).collect();
            Total { group, items: found.len() as u64, bytes: found.iter().map(|(_, bytes)| bytes).sum() }
        })
        .collect()
}

/// Deletes, for good, what `scan` lists for each offered group in `chosen`. An entry that fails is counted and the rest go on.
pub fn clear(roots: &Roots, profiles: &[Roots], keep: &Keep, now: SystemTime, chosen: &[String]) -> Vec<Cleared> {
    let folders = all_project_folders(std::iter::once(roots).chain(profiles));
    offered(roots)
        .into_iter()
        .filter(|group| chosen.iter().any(|c| c == group))
        .map(|group| {
            let mut done = Cleared { total: Total { group, items: 0, bytes: 0 }, failed: 0 };
            for (path, bytes) in std::iter::once(roots).chain(profiles).flat_map(|r| candidates(group, r, keep, now, &folders)) {
                match remove(&path) {
                    Ok(()) => {
                        done.total.items += 1;
                        done.total.bytes += bytes;
                    }
                    Err(_) => done.failed += 1,
                }
            }
            done
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::time::Duration;

    use super::*;

    const HOUR: u64 = 3600;
    const C1: &str = "5d1c1c1e-62d7-4d7e-8d0a-0a3f5b9f8e11";
    const C2: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

    #[cfg(windows)]
    fn open_for_times(path: &Path) -> fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_WRITE_ATTRIBUTES: u32 = 0x100;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        fs::OpenOptions::new().access_mode(FILE_WRITE_ATTRIBUTES).custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).open(path).unwrap()
    }

    #[cfg(unix)]
    fn open_for_times(path: &Path) -> fs::File {
        fs::File::open(path).unwrap()
    }

    fn age(path: &Path, secs: u64) {
        open_for_times(path).set_modified(SystemTime::now() - Duration::from_secs(secs)).unwrap();
    }

    /// A file of `len` bytes last modified `secs` ago; parents are made.
    fn file(path: &Path, len: usize, secs: u64) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![b'x'; len]).unwrap();
        age(path, secs);
    }

    fn folder(path: &Path, secs: u64) {
        fs::create_dir_all(path).unwrap();
        file(&path.join("inside.txt"), 5, secs);
        age(path, secs);
    }

    #[cfg(windows)]
    fn link_dir(target: &Path, at: &Path) {
        junction::create(target, at).unwrap();
    }

    #[cfg(unix)]
    fn link_dir(target: &Path, at: &Path) {
        std::os::unix::fs::symlink(target, at).unwrap();
    }

    struct Home {
        dir: tempfile::TempDir,
    }

    impl Home {
        fn new() -> Self {
            Home { dir: tempfile::tempdir().unwrap() }
        }

        fn at(&self, rel: &str) -> PathBuf {
            self.dir.path().join(rel)
        }

        fn roots(&self) -> Roots {
            let tmp = self.at("tmp/claude");
            #[cfg(unix)]
            if fs::symlink_metadata(&tmp).is_ok_and(|m| m.is_dir()) {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755)).unwrap();
            }
            Roots { trash: Some(self.at("Trash")), prompt_files: Some(self.at("data/prompt-files")), claude_tmp: Some(tmp), ..config_roots(&self.at("claude")) }
        }

        fn without_trash(&self) -> Roots {
            Roots { trash: None, ..self.roots() }
        }
    }

    fn all() -> Vec<String> {
        GROUPS.iter().map(|g| g.to_string()).collect()
    }

    fn total(totals: &[Total], group: &str) -> (u64, u64) {
        let t = totals.iter().find(|t| t.group == group).unwrap();
        (t.items, t.bytes)
    }

    fn cleared(done: &[Cleared], group: &str) -> (u64, u64, u64) {
        let c = done.iter().find(|c| c.total.group == group).unwrap();
        (c.total.items, c.total.bytes, c.failed)
    }

    fn keep_none() -> Keep {
        Keep::default()
    }

    fn scan1(home: &Home, keep: &Keep) -> Vec<Total> {
        scan(&home.roots(), &[], keep, SystemTime::now())
    }

    fn clear1(home: &Home, keep: &Keep) -> Vec<Cleared> {
        clear(&home.roots(), &[], keep, SystemTime::now(), &all())
    }

    fn prompt_folder(home: &Home, hours_ago: u64) -> String {
        let ms = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() - u128::from(hours_ago * HOUR * 1000);
        let name = format!("{ms}-1");
        file(&home.at(&format!("data/prompt-files/{name}/a.txt")), 3, 0);
        name
    }

    #[cfg(windows)]
    #[test]
    fn windows_roots_have_no_trash_and_use_the_claude_folder_of_the_temp_dir() {
        let roots = system_roots(Path::new(r"C:\d\prompt-files"), Some(Path::new(r"C:\Users\u")), Path::new(r"C:\t"));
        assert_eq!(roots.trash, None);
        assert_eq!(roots.prompt_files, Some(PathBuf::from(r"C:\d\prompt-files")));
        assert_eq!(roots.claude_tmp, Some(PathBuf::from(r"C:\t\claude")));
        assert_eq!(offered(&roots), ["prompt_files", "claude_tmp", "shell_snapshots", "todos", "file_history"]);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_roots_have_the_trash_first() {
        let roots = system_roots(Path::new("/d/prompt-files"), Some(Path::new("/Users/u")), Path::new("/tmp"));
        assert_eq!(roots.trash, Some(PathBuf::from("/Users/u/.Trash")));
        assert_eq!(offered(&roots), GROUPS);
    }

    #[test]
    fn the_window_gets_group_items_bytes_and_failed_flat() {
        let done = Cleared { total: Total { group: "todos", items: 1, bytes: 2 }, failed: 3 };
        assert_eq!(serde_json::to_value(done).unwrap(), serde_json::json!({ "group": "todos", "items": 1, "bytes": 2, "failed": 3 }));
    }

    #[test]
    fn config_roots_name_the_claude_code_folders_of_a_profile() {
        let roots = config_roots(Path::new("c"));
        assert_eq!(roots.shell_snapshots, Some(PathBuf::from("c").join("shell-snapshots")));
        assert_eq!(roots.todos, Some(PathBuf::from("c").join("todos")));
        assert_eq!(roots.file_history, Some(PathBuf::from("c").join("file-history")));
        assert_eq!(roots.projects, Some(PathBuf::from("c").join("projects")));
        assert_eq!((roots.trash, roots.prompt_files, roots.claude_tmp), (None, None, None));
    }

    #[test]
    fn scan_counts_without_deleting() {
        let home = Home::new();
        for name in ["a", "b", "c"] {
            file(&home.at(&format!("Trash/{name}")), 10, 0);
        }
        prompt_folder(&home, 2);
        let seen = scan1(&home, &keep_none());
        assert_eq!(total(&seen, "trash"), (3, 30));
        assert_eq!(total(&seen, "prompt_files"), (1, 3));
        assert_eq!(seen.iter().map(|t| t.group).collect::<Vec<_>>(), GROUPS);
        assert!(home.at("Trash/a").exists());
        assert_eq!(fs::read_dir(home.at("data/prompt-files")).unwrap().count(), 1);
    }

    #[test]
    fn without_a_trash_root_there_is_no_trash_group() {
        let home = Home::new();
        let seen = scan(&home.without_trash(), &[], &keep_none(), SystemTime::now());
        assert!(seen.iter().all(|t| t.group != "trash"));
        assert_eq!(seen.len(), 5);
    }

    #[test]
    fn nothing_to_clean_when_no_root_exists() {
        let home = Home::new();
        assert!(scan1(&home, &keep_none()).iter().all(|t| t.items == 0 && t.bytes == 0));
        assert!(clear1(&home, &keep_none()).iter().all(|c| c.total.items == 0 && c.total.bytes == 0 && c.failed == 0));
        assert!(!home.at("Trash").exists());
    }

    #[test]
    fn only_the_chosen_groups_are_cleared() {
        let home = Home::new();
        file(&home.at("Trash/a.txt"), 10, 0);
        prompt_folder(&home, 2);
        folder(&home.at("tmp/claude/p/c-9"), 3 * 24 * HOUR);
        let chosen = ["prompt_files".to_string(), "claude_tmp".to_string(), "unknown".to_string()];
        let done = clear(&home.roots(), &[], &keep_none(), SystemTime::now(), &chosen);
        assert_eq!(done.iter().map(|c| c.total.group).collect::<Vec<_>>(), ["prompt_files", "claude_tmp"]);
        assert_eq!(cleared(&done, "prompt_files"), (1, 3, 0));
        assert_eq!(cleared(&done, "claude_tmp"), (1, 5, 0));
        assert!(home.at("Trash/a.txt").exists());
    }

    #[test]
    fn the_trash_group_is_never_cleared_where_it_is_not_offered() {
        let home = Home::new();
        file(&home.at("Trash/a.txt"), 10, 0);
        let done = clear(&home.without_trash(), &[], &keep_none(), SystemTime::now(), &all());
        assert!(done.iter().all(|c| c.total.group != "trash"));
        assert!(home.at("Trash/a.txt").exists());
    }

    #[test]
    fn emptying_the_trash_leaves_the_folder_and_counts_the_bytes() {
        let home = Home::new();
        file(&home.at("Trash/a.txt"), 10, 0);
        folder(&home.at("Trash/proj"), 0);
        let done = clear1(&home, &keep_none());
        assert_eq!(cleared(&done, "trash"), (2, 15, 0));
        assert_eq!(fs::read_dir(home.at("Trash")).unwrap().count(), 0);
    }

    #[test]
    fn a_prompt_file_of_an_open_pane_or_younger_than_an_hour_stays() {
        let home = Home::new();
        let open = prompt_folder(&home, 2);
        let young = prompt_folder(&home, 0);
        let keep = Keep { prompt_folders_in_use: [open.clone()].into(), ..Keep::default() };
        let done = clear1(&home, &keep);
        assert_eq!(cleared(&done, "prompt_files"), (0, 0, 0));
        assert!(home.at(&format!("data/prompt-files/{open}")).exists());
        assert!(home.at(&format!("data/prompt-files/{young}")).exists());
    }

    #[cfg(windows)]
    fn hold_locked(path: &Path) -> fs::File {
        use std::os::windows::fs::OpenOptionsExt;
        fs::OpenOptions::new().read(true).share_mode(0).open(path).unwrap()
    }

    #[test]
    fn an_entry_that_cannot_be_deleted_is_counted_and_the_others_still_go() {
        let home = Home::new();
        file(&home.at("tmp/claude/p/c-1/inner.txt"), 6, 3 * 24 * HOUR);
        age(&home.at("tmp/claude/p/c-1"), 3 * 24 * HOUR);
        folder(&home.at("tmp/claude/p/c-2"), 3 * 24 * HOUR);
        #[cfg(windows)]
        let held = hold_locked(&home.at("tmp/claude/p/c-1/inner.txt"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if unsafe { libc::geteuid() } == 0 {
                return;
            }
            fs::set_permissions(home.at("tmp/claude/p/c-1"), fs::Permissions::from_mode(0o500)).unwrap();
        }
        let done = clear1(&home, &keep_none());
        #[cfg(windows)]
        drop(held);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(home.at("tmp/claude/p/c-1"), fs::Permissions::from_mode(0o700)).unwrap();
        }
        assert_eq!(cleared(&done, "claude_tmp"), (1, 5, 1));
        assert!(!home.at("tmp/claude/p/c-2").exists());
        assert!(home.at("tmp/claude/p/c-1/inner.txt").exists());
    }

    #[test]
    fn the_temp_folder_of_a_held_conversation_stays() {
        let home = Home::new();
        folder(&home.at("tmp/claude/p/c-1"), 3 * 24 * HOUR);
        let keep = Keep { conversations: ["c-1".to_string()].into(), ..Keep::default() };
        assert_eq!(total(&scan1(&home, &keep), "claude_tmp"), (0, 0));
        clear1(&home, &keep);
        assert!(home.at("tmp/claude/p/c-1").exists());
    }

    #[test]
    fn an_old_temp_folder_of_a_gone_conversation_goes() {
        let home = Home::new();
        folder(&home.at("tmp/claude/p/c-9"), 3 * 24 * HOUR);
        let done = clear1(&home, &keep_none());
        assert_eq!(cleared(&done, "claude_tmp"), (1, 5, 0));
        assert!(!home.at("tmp/claude/p/c-9").exists());
        assert!(home.at("tmp/claude/p").exists(), "only the second level goes");
    }

    #[test]
    fn recent_claude_code_data_stays() {
        let home = Home::new();
        folder(&home.at("tmp/claude/p/c-9"), 2 * HOUR);
        file(&home.at("claude/shell-snapshots/snapshot-bash-1-a.sh"), 4, 2 * HOUR);
        assert!(scan1(&home, &keep_none()).iter().all(|t| t.items == 0));
        clear1(&home, &keep_none());
        assert!(home.at("tmp/claude/p/c-9").exists());
        assert!(home.at("claude/shell-snapshots/snapshot-bash-1-a.sh").exists());
    }

    #[test]
    fn a_shell_snapshot_goes_only_when_older_than_a_day_and_than_the_launch() {
        let home = Home::new();
        let now_secs = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs();
        file(&home.at("claude/shell-snapshots/older.sh"), 1, 5 * 24 * HOUR);
        file(&home.at("claude/shell-snapshots/during.sh"), 1, 2 * 24 * HOUR);
        let keep = Keep { earliest_created: Some(now_secs - 3 * 24 * HOUR), ..Keep::default() };
        let done = clear1(&home, &keep);
        assert_eq!(cleared(&done, "shell_snapshots"), (1, 1, 0));
        assert!(!home.at("claude/shell-snapshots/older.sh").exists());
        assert!(home.at("claude/shell-snapshots/during.sh").exists());
    }

    #[test]
    fn the_history_and_todos_of_a_living_conversation_stay() {
        let home = Home::new();
        folder(&home.at(&format!("claude/file-history/{C1}")), 3 * 24 * HOUR);
        folder(&home.at(&format!("claude/file-history/{C2}")), 3 * 24 * HOUR);
        file(&home.at(&format!("claude/projects/x/{C1}.jsonl")), 1, 0);
        file(&home.at(&format!("claude/todos/{C1}-agent-{C1}.json")), 2, 3 * 24 * HOUR);
        file(&home.at(&format!("claude/todos/{C2}-agent-{C2}.json")), 2, 3 * 24 * HOUR);
        file(&home.at("claude/todos/not-a-conversation.json"), 2, 3 * 24 * HOUR);
        let done = clear1(&home, &keep_none());
        assert_eq!(cleared(&done, "file_history"), (1, 5, 0));
        assert_eq!(cleared(&done, "todos"), (1, 2, 0));
        assert!(home.at(&format!("claude/file-history/{C1}")).exists());
        assert!(!home.at(&format!("claude/file-history/{C2}")).exists());
        assert!(home.at(&format!("claude/todos/{C1}-agent-{C1}.json")).exists());
        assert!(!home.at(&format!("claude/todos/{C2}-agent-{C2}.json")).exists());
        assert!(home.at("claude/todos/not-a-conversation.json").exists());
    }

    #[test]
    fn the_todos_of_every_profile_are_counted_and_cleared() {
        let home = Home::new();
        file(&home.at(&format!("claude/todos/{C2}-agent-{C2}.json")), 2, 3 * 24 * HOUR);
        file(&home.at(&format!("p2/todos/{C2}-agent-{C2}.json")), 3, 3 * 24 * HOUR);
        let others = [config_roots(&home.at("p2"))];
        let now = SystemTime::now();
        assert_eq!(total(&scan(&home.roots(), &others, &keep_none(), now), "todos"), (2, 5));
        let done = clear(&home.roots(), &others, &keep_none(), now, &all());
        assert_eq!(cleared(&done, "todos"), (2, 5, 0));
        assert!(!home.at(&format!("p2/todos/{C2}-agent-{C2}.json")).exists());
    }

    #[test]
    fn a_transcript_in_another_profile_keeps_the_history() {
        let home = Home::new();
        folder(&home.at(&format!("p2/file-history/{C2}")), 3 * 24 * HOUR);
        file(&home.at(&format!("claude/projects/x/{C2}.jsonl")), 1, 0);
        let others = [config_roots(&home.at("p2"))];
        clear(&home.roots(), &others, &keep_none(), SystemTime::now(), &all());
        assert!(home.at(&format!("p2/file-history/{C2}")).exists());
    }

    #[test]
    fn a_profile_folder_that_is_missing_counts_nothing() {
        let home = Home::new();
        file(&home.at(&format!("claude/todos/{C2}-agent-{C2}.json")), 2, 3 * 24 * HOUR);
        let others = [config_roots(&home.at("gone"))];
        assert_eq!(total(&scan(&home.roots(), &others, &keep_none(), SystemTime::now()), "todos"), (1, 2));
    }

    #[test]
    fn the_history_and_todos_of_a_recent_conversation_stay_without_a_transcript() {
        let home = Home::new();
        folder(&home.at(&format!("claude/file-history/{C2}")), 2 * HOUR);
        file(&home.at(&format!("claude/todos/{C2}-agent-{C2}.json")), 2, 2 * HOUR);
        assert!(scan1(&home, &keep_none()).iter().all(|t| t.items == 0));
        clear1(&home, &keep_none());
        assert!(home.at(&format!("claude/file-history/{C2}")).exists());
        assert!(home.at(&format!("claude/todos/{C2}-agent-{C2}.json")).exists());
    }

    #[test]
    fn the_data_of_a_session_book_conversation_stays_without_a_transcript() {
        let home = Home::new();
        folder(&home.at(&format!("claude/file-history/{C2}")), 3 * 24 * HOUR);
        file(&home.at(&format!("claude/todos/{C2}.json")), 2, 3 * 24 * HOUR);
        let keep = Keep { conversations: [C2.to_string()].into(), ..Keep::default() };
        clear1(&home, &keep);
        assert!(home.at(&format!("claude/file-history/{C2}")).exists());
        assert!(home.at(&format!("claude/todos/{C2}.json")).exists());
    }

    #[test]
    fn a_linked_folder_is_removed_as_a_link_and_not_followed() {
        let home = Home::new();
        file(&home.at("outside/keep.txt"), 1000, 0);
        fs::create_dir_all(home.at("Trash/dir")).unwrap();
        link_dir(&home.at("outside"), &home.at("Trash/dir/to-folder"));
        link_dir(&home.at("outside"), &home.at("Trash/folder-link"));
        let (items, bytes) = total(&scan1(&home, &keep_none()), "trash");
        assert_eq!(items, 2);
        assert!(bytes < 1000, "{bytes}");
        let done = clear1(&home, &keep_none());
        assert_eq!(cleared(&done, "trash").2, 0);
        assert_eq!(fs::read_dir(home.at("Trash")).unwrap().count(), 0);
        assert!(home.at("outside/keep.txt").exists());
    }

    /// Ages the junction itself, which only the Windows helper can do.
    #[cfg(windows)]
    #[test]
    fn a_link_in_the_temp_folder_is_removed_and_its_target_kept() {
        let home = Home::new();
        file(&home.at("outside/keep.txt"), 1, 3 * 24 * HOUR);
        fs::create_dir_all(home.at("tmp/claude/p")).unwrap();
        link_dir(&home.at("outside"), &home.at("tmp/claude/p/c-9"));
        age(&home.at("tmp/claude/p/c-9"), 3 * 24 * HOUR);
        let done = clear1(&home, &keep_none());
        assert_eq!(cleared(&done, "claude_tmp").2, 0);
        assert!(!home.at("tmp/claude/p/c-9").exists());
        assert!(home.at("outside/keep.txt").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_file_link_is_removed_and_not_followed() {
        let home = Home::new();
        file(&home.at("outside/keep.txt"), 9, 0);
        fs::create_dir_all(home.at("Trash")).unwrap();
        std::os::unix::fs::symlink(home.at("outside/keep.txt"), home.at("Trash/link")).unwrap();
        clear1(&home, &keep_none());
        assert!(!home.at("Trash/link").exists());
        assert!(home.at("outside/keep.txt").exists());
    }

    #[test]
    fn an_old_folder_with_a_young_nested_file_stays() {
        let home = Home::new();
        folder(&home.at("tmp/claude/p/c-9"), 3 * 24 * HOUR);
        file(&home.at("tmp/claude/p/c-9/deep/er/new.txt"), 3, 60);
        age(&home.at("tmp/claude/p/c-9/deep/er"), 3 * 24 * HOUR);
        age(&home.at("tmp/claude/p/c-9/deep"), 3 * 24 * HOUR);
        age(&home.at("tmp/claude/p/c-9"), 3 * 24 * HOUR);
        folder(&home.at(&format!("claude/file-history/{C2}")), 3 * 24 * HOUR);
        file(&home.at(&format!("claude/file-history/{C2}/new.json")), 3, 60);
        age(&home.at(&format!("claude/file-history/{C2}")), 3 * 24 * HOUR);
        assert!(scan1(&home, &keep_none()).iter().all(|t| t.items == 0));
        clear1(&home, &keep_none());
        assert!(home.at("tmp/claude/p/c-9/deep/er/new.txt").exists());
        assert!(home.at(&format!("claude/file-history/{C2}/new.json")).exists());
    }

    #[test]
    fn todos_and_history_stay_when_the_projects_folder_is_a_link() {
        let home = Home::new();
        folder(&home.at(&format!("claude/file-history/{C2}")), 3 * 24 * HOUR);
        file(&home.at(&format!("claude/todos/{C2}-agent-{C2}.json")), 2, 3 * 24 * HOUR);
        file(&home.at("elsewhere/x"), 1, 0);
        link_dir(&home.at("elsewhere"), &home.at("claude/projects"));
        let seen = scan1(&home, &keep_none());
        assert_eq!((total(&seen, "todos"), total(&seen, "file_history")), ((0, 0), (0, 0)));
        clear1(&home, &keep_none());
        assert!(home.at(&format!("claude/file-history/{C2}")).exists());
    }

    #[test]
    fn a_linked_project_folder_makes_the_lookup_unknown_so_history_stays() {
        let home = Home::new();
        folder(&home.at(&format!("claude/file-history/{C2}")), 3 * 24 * HOUR);
        file(&home.at(&format!("claude/projects/real/{C1}.jsonl")), 1, 0);
        file(&home.at(&format!("elsewhere/{C2}.jsonl")), 1, 0);
        link_dir(&home.at("elsewhere"), &home.at("claude/projects/linked"));
        clear1(&home, &keep_none());
        assert!(home.at(&format!("claude/file-history/{C2}")).exists());
    }

    #[test]
    fn a_todo_counts_only_when_a_uuid_is_followed_by_the_end_json_or_agent() {
        let home = Home::new();
        let long = format!("{C2}-but-a-long-other-name.txt");
        for name in [C2.to_string(), format!("{C2}.json"), format!("{C2}-agent-{C1}.json"), long.clone(), "zzzzzzzz-zzzz-zzzz-zzzz-zzzzzzzzzzzz.json".to_string(), format!("{C2}x.json")] {
            file(&home.at(&format!("claude/todos/{name}")), 1, 3 * 24 * HOUR);
        }
        let done = clear1(&home, &keep_none());
        assert_eq!(cleared(&done, "todos"), (3, 3, 0));
        assert!(home.at(&format!("claude/todos/{long}")).exists());
        assert!(home.at("claude/todos/zzzzzzzz-zzzz-zzzz-zzzz-zzzzzzzzzzzz.json").exists());
        assert!(home.at(&format!("claude/todos/{C2}x.json")).exists());
    }

    #[test]
    fn an_entry_already_gone_is_a_success() {
        let home = Home::new();
        assert!(remove(&home.at("nothing/here")).is_ok());
        fs::create_dir_all(home.at("dir")).unwrap();
        assert!(remove(&home.at("dir/missing")).is_ok());
    }

    #[test]
    fn nothing_is_removed_through_a_parent_that_became_a_link() {
        let home = Home::new();
        file(&home.at("outside/keep.txt"), 1, 0);
        link_dir(&home.at("outside"), &home.at("swapped"));
        assert!(remove(&home.at("swapped/keep.txt")).is_err());
        assert!(home.at("outside/keep.txt").exists());
    }

    #[test]
    fn a_temp_root_that_is_a_link_is_skipped() {
        let home = Home::new();
        folder(&home.at("real/p/c-9"), 3 * 24 * HOUR);
        fs::create_dir_all(home.at("tmp")).unwrap();
        link_dir(&home.at("real"), &home.at("tmp/claude"));
        assert_eq!(total(&scan1(&home, &keep_none()), "claude_tmp"), (0, 0));
        clear1(&home, &keep_none());
        assert!(home.at("real/p/c-9").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_temp_root_writable_by_others_is_skipped() {
        use std::os::unix::fs::PermissionsExt;
        let home = Home::new();
        folder(&home.at("tmp/claude/p/c-9"), 3 * 24 * HOUR);
        let roots = home.roots();
        assert_eq!(total(&scan(&roots, &[], &keep_none(), SystemTime::now()), "claude_tmp"), (1, 5));
        fs::set_permissions(home.at("tmp/claude"), fs::Permissions::from_mode(0o770)).unwrap();
        assert_eq!(total(&scan(&roots, &[], &keep_none(), SystemTime::now()), "claude_tmp"), (0, 0));
    }

    #[test]
    fn a_root_that_is_a_link_is_not_walked() {
        let home = Home::new();
        file(&home.at("elsewhere/f.sh"), 3, 5 * 24 * HOUR);
        fs::create_dir_all(home.at("claude")).unwrap();
        link_dir(&home.at("elsewhere"), &home.at("claude/shell-snapshots"));
        assert_eq!(total(&scan1(&home, &keep_none()), "shell_snapshots"), (0, 0));
        clear1(&home, &keep_none());
        assert!(home.at("elsewhere/f.sh").exists());
    }
}
