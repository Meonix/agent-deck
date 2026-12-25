//! An added profile shares the owner's setup of `~/.claude` (SRS-FR-239): one link per skill,
//! `settings.json` and the plugin lists. macOS links each with a symlink; Windows links a folder
//! with a junction and copies a file. Login files and `.claude.json` stay the profile's own and
//! are never opened.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const SKILLS_FOLDER: &str = "skills";
const SETTINGS_FILE: &str = "settings.json";
const PLUGINS_FOLDER: &str = "plugins";
/// Both hold absolute paths into the owner's `plugins/`, and a plugin listed without its marketplace fails to load.
const SHARED_PLUGIN_FILES: [&str; 2] = ["installed_plugins.json", "known_marketplaces.json"];
/// Claude Code's own per-account folders inside `skills/`.
const ACCOUNT_SKILL_FOLDERS: [&str; 2] = ["synced", ".trash"];
const HIDDEN_PREFIX: char = '.';
const MOVED_ASIDE_SUFFIX: &str = "before-share";
/// Where the hash of each file the share copied is kept, so a later change made inside the profile is told apart.
const COPIES_FILE: &str = ".agent-deck-share.json";

pub type Secs = u64;

pub fn unix_now() -> Secs {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Makes `profile` share `owner`'s setup. Each entry is tried on its own; the first error is
/// returned after all were tried, so one blocked entry leaves the others in place.
pub fn share(owner: &Path, profile: &Path, now: Secs) -> Result<(), String> {
    let skills = skill_names(&owner.join(SKILLS_FOLDER));
    let plugin_files: Vec<PathBuf> = SHARED_PLUGIN_FILES.iter().map(|f| owner.join(PLUGINS_FOLDER).join(f)).collect();
    let sources = skills.iter().map(|n| owner.join(SKILLS_FOLDER).join(n)).chain([owner.join(SETTINGS_FILE)]).chain(plugin_files);
    let fence = Fence::around(owner, profile, sources)?;
    let mut copies = Copies::load(&fence.profile);
    let mut first_error = None;
    let mut keep = |result: Result<(), String>| {
        if let Err(e) = result {
            first_error.get_or_insert(e);
        }
    };
    keep(share_skills(&fence, &mut copies, &skills, &owner.join(SKILLS_FOLDER), &profile.join(SKILLS_FOLDER), now));
    keep(place_if_source(&fence, &mut copies, &owner.join(SETTINGS_FILE), &profile.join(SETTINGS_FILE), &Aside::Beside, now));
    for file in SHARED_PLUGIN_FILES {
        let in_plugins = |home: &Path| home.join(PLUGINS_FOLDER).join(file);
        keep(place_if_source(&fence, &mut copies, &in_plugins(owner), &in_plugins(profile), &Aside::Beside, now));
    }
    keep(copies.save(&fence));
    first_error.map_or(Ok(()), Err)
}

/// The rule every write obeys: the folder it writes in really lies inside the profile, wherever
/// links lead. It also watches where each shared owner entry resolves, and a change after which
/// one of them resolves elsewhere is undone.
struct Fence {
    profile: PathBuf,
    watched: Vec<(PathBuf, PathBuf)>,
}

impl Fence {
    /// Refuses a profile whose real folder lies inside one of the owner's real folders, or holds one.
    fn around(owner: &Path, profile: &Path, sources: impl Iterator<Item = PathBuf>) -> Result<Fence, String> {
        let profile = real(profile).map_err(|e| format!("cannot resolve {}: {e}", profile.display()))?;
        let owner_folders = [owner.to_path_buf(), owner.join(SKILLS_FOLDER), owner.join(PLUGINS_FOLDER)];
        if let Some(folder) = owner_folders.iter().filter_map(|o| real(o).ok()).find(|o| profile.starts_with(o) || o.starts_with(&profile)) {
            return Err(format!("{} and the owner's {} overlap, so nothing is shared", profile.display(), folder.display()));
        }
        let watched = sources.filter_map(|s| real(&s).ok().map(|r| (s, r))).collect();
        Ok(Fence { profile, watched })
    }

    fn moved_entry(&self) -> Option<&Path> {
        self.watched.iter().find(|(source, was)| real(source).ok().as_ref() != Some(was)).map(|(s, _)| s.as_path())
    }

    fn holds(&self, folder: &Path) -> Result<(), String> {
        match real(folder) {
            Ok(r) if r.starts_with(&self.profile) => Ok(()),
            Ok(r) => Err(format!("{} leads to {}, outside the profile, so nothing is written there", folder.display(), r.display())),
            Err(e) => Err(format!("cannot resolve {}: {e}", folder.display())),
        }
    }
}

/// The real path, without Windows' `\\?\` prefix so it compares with paths built from the home folder.
fn real(path: &Path) -> std::io::Result<PathBuf> {
    path.canonicalize().map(|p| dunce::simplified(&p).to_path_buf())
}

fn shared_skill(name: &str) -> bool {
    !ACCOUNT_SKILL_FOLDERS.contains(&name) && !name.starts_with(HIDDEN_PREFIX)
}

fn skill_names(owner: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(owner) else { return Vec::new() };
    let mut names: Vec<String> = entries.flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| shared_skill(n)).collect();
    names.sort();
    names
}

fn share_skills(fence: &Fence, copies: &mut Copies, names: &[String], owner: &Path, profile: &Path, now: Secs) -> Result<(), String> {
    if owner.symlink_metadata().is_err() {
        return Ok(());
    }
    fs::create_dir_all(profile).map_err(|e| format!("cannot make {}: {e}", profile.display()))?;
    fence.holds(profile)?;
    // A skill folder left inside `skills/` would still load, as a second skill of the same name.
    let aside = Aside::Into(profile.with_file_name(format!("{SKILLS_FOLDER}.{MOVED_ASIDE_SUFFIX}-{now}")));
    let mut first_error = None;
    for name in names {
        if let Err(e) = place(fence, copies, &owner.join(name), &profile.join(name), &aside, now) {
            first_error.get_or_insert(e);
        }
    }
    if let Err(e) = prune(fence, copies, owner, profile) {
        first_error.get_or_insert(e);
    }
    first_error.map_or(Ok(()), Err)
}

/// Removes what the share put in the profile's `skills/` for a skill the owner no longer has:
/// links into the owner's `skills/`, and copies the profile did not change since.
fn prune(fence: &Fence, copies: &mut Copies, owner: &Path, profile: &Path) -> Result<(), String> {
    let Ok(entries) = fs::read_dir(profile) else { return Ok(()) };
    for entry in entries.flatten() {
        let path = entry.path();
        let gone = owner.join(entry.file_name()).symlink_metadata().is_err();
        if !gone {
            continue;
        }
        if let Ok(target) = fs::read_link(&path) {
            if dunce::simplified(&target).starts_with(owner) {
                remove_link(&path).map_err(|e| format!("cannot remove {}: {e}", path.display()))?;
            }
        } else if copies.unchanged(fence, &path) {
            fs::remove_file(&path).map_err(|e| format!("cannot remove {}: {e}", path.display()))?;
            copies.forget(fence, &path);
        }
    }
    Ok(())
}

fn place_if_source(fence: &Fence, copies: &mut Copies, source: &Path, dest: &Path, aside: &Aside, now: Secs) -> Result<(), String> {
    if source.symlink_metadata().is_err() {
        return Ok(());
    }
    place(fence, copies, source, dest, aside, now)
}

/// Shares one owner entry at `dest`: a folder by a link, a file by a link on Unix and a copy on Windows.
fn place(fence: &Fence, copies: &mut Copies, source: &Path, dest: &Path, aside: &Aside, now: Secs) -> Result<(), String> {
    let parent = dest.parent().ok_or_else(|| format!("{} has no folder", dest.display()))?;
    fs::create_dir_all(parent).map_err(|e| format!("cannot make the folder of {}: {e}", dest.display()))?;
    fence.holds(parent)?;
    // An owner entry that leads nowhere is a missing source: nothing to share.
    let Ok(real_source) = real(source) else { return Ok(()) };
    if real_source.starts_with(&fence.profile) {
        return Err(format!("{} leads into the profile, so {} is not linked to it", source.display(), dest.display()));
    }
    if cfg!(windows) && real_source.is_file() {
        copy_file(fence, copies, &real_source, dest, aside, now)
    } else {
        link(fence, source, dest, aside, now)
    }
}

/// Points `dest` at `source`. A real file or folder in the way is moved aside, never over an
/// earlier one. The change is undone when a watched owner entry no longer resolves where it did.
fn link(fence: &Fence, source: &Path, dest: &Path, aside: &Aside, now: Secs) -> Result<(), String> {
    let fail = |what: &str, e: std::io::Error| format!("cannot {what} {}: {e}", dest.display());
    let before = match dest.symlink_metadata() {
        Ok(meta) if meta.file_type().is_symlink() => {
            let old = fs::read_link(dest).map_err(|e| fail("read", e))?;
            if dunce::simplified(&old) == source {
                return Ok(());
            }
            remove_link(dest).map_err(|e| fail("replace", e))?;
            Before::Link(old)
        }
        Ok(_) => {
            let to = moved_aside(fence, dest, aside, now)?;
            fs::rename(dest, &to).map_err(|e| fail("move aside", e))?;
            Before::MovedTo(to)
        }
        Err(_) => Before::Nothing,
    };
    let linked = make_link(source, dest).map_err(|e| fail("link", e));
    let moved = linked.is_ok().then(|| fence.moved_entry()).flatten();
    if linked.is_ok() && moved.is_none() {
        return Ok(());
    }
    if linked.is_ok() {
        let _ = remove_link(dest);
    }
    let undone = match &before {
        Before::Link(old) => make_link(old, dest),
        Before::MovedTo(moved) => fs::rename(moved, dest),
        Before::Nothing => Ok(()),
    };
    let why = linked.err().unwrap_or_else(|| format!("{} leads through {}, so it is left as it was", moved.unwrap_or(source).display(), dest.display()));
    match undone {
        Ok(()) => Err(why),
        Err(e) => Err(format!("{why}; putting it back failed too: {e}")),
    }
}

/// Windows: `dest` gets the owner's bytes. A file there that is neither the owner's bytes nor the
/// last copy is the profile's own and is moved aside first.
fn copy_file(fence: &Fence, copies: &mut Copies, source: &Path, dest: &Path, aside: &Aside, now: Secs) -> Result<(), String> {
    let fail = |what: &str, e: std::io::Error| format!("cannot {what} {}: {e}", dest.display());
    let bytes = fs::read(source).map_err(|e| format!("cannot read {}: {e}", source.display()))?;
    match dest.symlink_metadata() {
        Ok(meta) if meta.file_type().is_symlink() => remove_link(dest).map_err(|e| fail("replace", e))?,
        Ok(meta) if meta.is_file() => {
            let current = fs::read(dest).map_err(|e| fail("read", e))?;
            if current == bytes {
                copies.record(fence, dest, &bytes);
                return Ok(());
            }
            if !copies.unchanged(fence, dest) {
                let to = moved_aside(fence, dest, aside, now)?;
                fs::rename(dest, &to).map_err(|e| fail("move aside", e))?;
            }
        }
        Ok(_) => {
            let to = moved_aside(fence, dest, aside, now)?;
            fs::rename(dest, &to).map_err(|e| fail("move aside", e))?;
        }
        Err(_) => {}
    }
    fs::write(dest, &bytes).map_err(|e| fail("write", e))?;
    copies.record(fence, dest, &bytes);
    Ok(())
}

#[cfg(unix)]
fn make_link(source: &Path, dest: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(source, dest)
}

/// A junction needs no Developer Mode, unlike a symlink; files are copied instead.
#[cfg(windows)]
fn make_link(source: &Path, dest: &Path) -> std::io::Result<()> {
    junction::create(source, dest)
}

/// Removes a link without touching where it leads; a junction is removed as a folder.
fn remove_link(path: &Path) -> std::io::Result<()> {
    fs::remove_file(path).or_else(|_| fs::remove_dir(path))
}

/// What stood at a link's place before the share changed it.
enum Before {
    Nothing,
    Link(PathBuf),
    MovedTo(PathBuf),
}

/// Where a real entry in the way goes.
enum Aside {
    /// `<name>.before-share-<now>` in the same folder.
    Beside,
    /// `<folder>/<name>`, the folder made inside the fence when first needed.
    Into(PathBuf),
}

fn moved_aside(fence: &Fence, dest: &Path, aside: &Aside, now: Secs) -> Result<PathBuf, String> {
    let name = dest.file_name().unwrap_or_default();
    let wanted = match aside {
        Aside::Beside => {
            let mut beside = name.to_os_string();
            beside.push(format!(".{MOVED_ASIDE_SUFFIX}-{now}"));
            dest.with_file_name(beside)
        }
        Aside::Into(folder) => {
            fs::create_dir_all(folder).map_err(|e| format!("cannot make {}: {e}", folder.display()))?;
            fence.holds(folder)?;
            folder.join(name)
        }
    };
    Ok(unused(wanted))
}

/// `path`, or `path-<n>` with the first `n` from 1 that names nothing yet.
fn unused(path: PathBuf) -> PathBuf {
    if path.symlink_metadata().is_err() {
        return path;
    }
    let numbered = |n: u32| {
        let mut name = path.as_os_str().to_os_string();
        name.push(format!("-{n}"));
        PathBuf::from(name)
    };
    (1..).map(numbered).find(|p| p.symlink_metadata().is_err()).expect("a free name")
}

/// The hash of each file the share copied, by its path inside the profile.
struct Copies {
    hashes: BTreeMap<String, String>,
    changed: bool,
}

impl Copies {
    fn load(profile: &Path) -> Copies {
        let hashes = fs::read_to_string(profile.join(COPIES_FILE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Copies { hashes, changed: false }
    }

    fn key(fence: &Fence, path: &Path) -> Option<String> {
        let parent = real(path.parent()?).ok()?;
        let relative = parent.strip_prefix(&fence.profile).ok()?.join(path.file_name()?);
        Some(relative.to_string_lossy().replace('\\', "/"))
    }

    fn record(&mut self, fence: &Fence, path: &Path, bytes: &[u8]) {
        if let Some(key) = Self::key(fence, path) {
            let hash = fnv1a(bytes);
            if self.hashes.get(&key) != Some(&hash) {
                self.hashes.insert(key, hash);
                self.changed = true;
            }
        }
    }

    fn forget(&mut self, fence: &Fence, path: &Path) {
        if let Some(key) = Self::key(fence, path) {
            self.changed |= self.hashes.remove(&key).is_some();
        }
    }

    /// Whether the file still holds the bytes the share last wrote there.
    fn unchanged(&self, fence: &Fence, path: &Path) -> bool {
        let Some(recorded) = Self::key(fence, path).and_then(|k| self.hashes.get(&k)) else { return false };
        fs::read(path).is_ok_and(|bytes| &fnv1a(&bytes) == recorded)
    }

    fn save(&self, fence: &Fence) -> Result<(), String> {
        if !self.changed {
            return Ok(());
        }
        let file = fence.profile.join(COPIES_FILE);
        let text = serde_json::to_string_pretty(&self.hashes).map_err(|e| e.to_string())?;
        fs::write(&file, text).map_err(|e| format!("cannot write {}: {e}", file.display()))
    }
}

fn fnv1a(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3));
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Secs = 1_796_000_000;

    struct Homes {
        _dir: tempfile::TempDir,
        owner: PathBuf,
        profile: PathBuf,
    }

    /// An owner with two skills, settings and both plugin lists, and an empty profile.
    fn homes() -> Homes {
        let dir = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(dir.path()).unwrap();
        let owner = root.join(".claude");
        let profile = root.join(".claude-profiles").join("p2");
        for skill in ["review", "deploy"] {
            fs::create_dir_all(owner.join(SKILLS_FOLDER).join(skill)).unwrap();
            fs::write(owner.join(SKILLS_FOLDER).join(skill).join("SKILL.md"), skill).unwrap();
        }
        fs::write(owner.join(SETTINGS_FILE), r#"{"theme":"dark"}"#).unwrap();
        fs::create_dir_all(owner.join(PLUGINS_FOLDER)).unwrap();
        for f in SHARED_PLUGIN_FILES {
            fs::write(owner.join(PLUGINS_FOLDER).join(f), f).unwrap();
        }
        fs::create_dir_all(&profile).unwrap();
        Homes { _dir: dir, owner, profile }
    }

    fn resolves_to(path: &Path, source: &Path) -> bool {
        real(path).ok() == real(source).ok()
    }

    fn names(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder).unwrap().flatten().map(|e| e.file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    #[test]
    fn every_skill_settings_and_the_plugin_lists_are_shared() {
        let h = homes();
        share(&h.owner, &h.profile, NOW).unwrap();
        for skill in ["review", "deploy"] {
            assert!(resolves_to(&h.profile.join(SKILLS_FOLDER).join(skill), &h.owner.join(SKILLS_FOLDER).join(skill)), "{skill}");
            assert_eq!(fs::read_to_string(h.profile.join(SKILLS_FOLDER).join(skill).join("SKILL.md")).unwrap(), skill);
        }
        assert_eq!(fs::read(h.profile.join(SETTINGS_FILE)).unwrap(), fs::read(h.owner.join(SETTINGS_FILE)).unwrap());
        for f in SHARED_PLUGIN_FILES {
            assert_eq!(fs::read_to_string(h.profile.join(PLUGINS_FOLDER).join(f)).unwrap(), f);
        }
    }

    #[test]
    fn per_account_and_hidden_skill_folders_are_not_shared() {
        let h = homes();
        for name in ["synced", ".trash", ".hidden"] {
            fs::create_dir_all(h.owner.join(SKILLS_FOLDER).join(name)).unwrap();
        }
        share(&h.owner, &h.profile, NOW).unwrap();
        assert_eq!(names(&h.profile.join(SKILLS_FOLDER)), vec!["deploy", "review"]);
    }

    #[test]
    fn a_missing_source_gets_nothing() {
        let h = homes();
        fs::remove_file(h.owner.join(SETTINGS_FILE)).unwrap();
        share(&h.owner, &h.profile, NOW).unwrap();
        assert!(h.profile.join(SETTINGS_FILE).symlink_metadata().is_err());
    }

    #[test]
    fn the_profiles_own_settings_are_moved_aside_with_their_bytes() {
        let h = homes();
        fs::write(h.profile.join(SETTINGS_FILE), "mine").unwrap();
        share(&h.owner, &h.profile, NOW).unwrap();
        assert_eq!(fs::read_to_string(h.profile.join(format!("{SETTINGS_FILE}.{MOVED_ASIDE_SUFFIX}-{NOW}"))).unwrap(), "mine");
        assert_eq!(fs::read(h.profile.join(SETTINGS_FILE)).unwrap(), fs::read(h.owner.join(SETTINGS_FILE)).unwrap());
    }

    #[test]
    fn a_second_run_changes_nothing() {
        let h = homes();
        share(&h.owner, &h.profile, NOW).unwrap();
        let before = names(&h.profile);
        share(&h.owner, &h.profile, NOW + 1).unwrap();
        assert_eq!(names(&h.profile), before);
        assert_eq!(names(&h.profile.join(SKILLS_FOLDER)), vec!["deploy", "review"]);
    }

    #[test]
    fn settings_changed_by_the_owner_reach_the_profile_with_nothing_moved_aside() {
        let h = homes();
        share(&h.owner, &h.profile, NOW).unwrap();
        fs::write(h.owner.join(SETTINGS_FILE), r#"{"theme":"light"}"#).unwrap();
        share(&h.owner, &h.profile, NOW + 1).unwrap();
        assert_eq!(fs::read_to_string(h.profile.join(SETTINGS_FILE)).unwrap(), r#"{"theme":"light"}"#);
        assert!(!names(&h.profile).iter().any(|n| n.contains(MOVED_ASIDE_SUFFIX)));
    }

    #[cfg(windows)]
    #[test]
    fn a_copy_changed_inside_the_profile_is_moved_aside_before_the_owners_bytes_return() {
        let h = homes();
        share(&h.owner, &h.profile, NOW).unwrap();
        fs::write(h.profile.join(SETTINGS_FILE), "changed in p2").unwrap();
        share(&h.owner, &h.profile, NOW + 1).unwrap();
        assert_eq!(fs::read_to_string(h.profile.join(format!("{SETTINGS_FILE}.{MOVED_ASIDE_SUFFIX}-{}", NOW + 1))).unwrap(), "changed in p2");
        assert_eq!(fs::read(h.profile.join(SETTINGS_FILE)).unwrap(), fs::read(h.owner.join(SETTINGS_FILE)).unwrap());
    }

    #[test]
    fn a_skill_added_later_is_shared_and_a_removed_one_goes_away() {
        let h = homes();
        share(&h.owner, &h.profile, NOW).unwrap();
        fs::create_dir_all(h.owner.join(SKILLS_FOLDER).join("new")).unwrap();
        fs::remove_dir_all(h.owner.join(SKILLS_FOLDER).join("deploy")).unwrap();
        share(&h.owner, &h.profile, NOW + 1).unwrap();
        assert_eq!(names(&h.profile.join(SKILLS_FOLDER)), vec!["new", "review"]);
        assert!(h.owner.join(SKILLS_FOLDER).join("review").join("SKILL.md").exists());
    }

    #[test]
    fn a_skill_folder_of_the_profiles_own_is_moved_out_of_skills() {
        let h = homes();
        fs::create_dir_all(h.profile.join(SKILLS_FOLDER).join("review")).unwrap();
        fs::write(h.profile.join(SKILLS_FOLDER).join("review").join("SKILL.md"), "mine").unwrap();
        share(&h.owner, &h.profile, NOW).unwrap();
        let aside = h.profile.join(format!("{SKILLS_FOLDER}.{MOVED_ASIDE_SUFFIX}-{NOW}")).join("review").join("SKILL.md");
        assert_eq!(fs::read_to_string(aside).unwrap(), "mine");
        assert!(resolves_to(&h.profile.join(SKILLS_FOLDER).join("review"), &h.owner.join(SKILLS_FOLDER).join("review")));
    }

    #[test]
    fn the_login_files_of_the_profile_are_untouched() {
        let h = homes();
        fs::write(h.profile.join(".credentials.json"), "TOKEN").unwrap();
        fs::write(h.profile.join(".claude.json"), "{}").unwrap();
        fs::write(h.owner.join(".credentials.json"), "OWNER").unwrap();
        share(&h.owner, &h.profile, NOW).unwrap();
        assert_eq!(fs::read_to_string(h.profile.join(".credentials.json")).unwrap(), "TOKEN");
        assert_eq!(fs::read_to_string(h.profile.join(".claude.json")).unwrap(), "{}");
    }

    #[test]
    fn a_profile_inside_the_owners_folder_shares_nothing() {
        let h = homes();
        let inside = h.owner.join("p2");
        fs::create_dir_all(&inside).unwrap();
        assert!(share(&h.owner, &inside, NOW).is_err());
        assert_eq!(names(&inside), Vec::<String>::new());
    }

    #[test]
    fn an_owner_entry_that_leads_into_the_profile_is_not_linked_back() {
        let h = homes();
        fs::create_dir_all(h.profile.join("own")).unwrap();
        make_link(&h.profile.join("own"), &h.owner.join(SKILLS_FOLDER).join("loop")).unwrap();
        let outcome = share(&h.owner, &h.profile, NOW);
        assert!(outcome.is_err());
        assert!(h.profile.join(SKILLS_FOLDER).join("loop").symlink_metadata().is_err());
        assert!(resolves_to(&h.profile.join(SKILLS_FOLDER).join("review"), &h.owner.join(SKILLS_FOLDER).join("review")));
    }
}
