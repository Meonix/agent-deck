//! Claude profiles (SRS-FR-234 to SRS-FR-238): the built-in `default` uses `~/.claude`, each added
//! profile `p<n>` its own folder under `~/.claude-profiles`. Login is known only from
//! `claude auth status` (SRS-NFR-015).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub const DEFAULT_PROFILE: &str = "default";
const FILE: &str = "profiles.json";
const TMP: &str = "profiles.json.tmp";
const DEFAULT_FOLDER: &str = ".claude";
const PROFILES_FOLDER: &str = ".claude-profiles";
const ID_PREFIX: &str = "p";
const FIRST_ADDED_ORDINAL: u32 = 2;
const ONBOARDING_FILE: &str = ".claude.json";
const PROJECTS_FOLDER: &str = "projects";
pub const AUTH_STATUS_TIMEOUT: Duration = Duration::from_secs(10);

/// Answers whether `claude auth status` run with this config folder says it is logged in.
pub trait AuthProbe: Send + Sync {
    fn logged_in(&self, config_dir: &Path) -> bool;
}

/// The program and PATH sessions use, looked up when first needed.
pub type LaunchFn = Box<dyn Fn() -> (Option<PathBuf>, String) + Send + Sync>;

/// Runs the real `claude auth status` without the token variables of the app's environment.
pub struct ClaudeAuthProbe {
    pub launch: LaunchFn,
}

impl AuthProbe for ClaudeAuthProbe {
    fn logged_in(&self, config_dir: &Path) -> bool {
        use crate::claude_version::{CommandRunner, SystemRunner};
        let (claude, path) = (self.launch)();
        let Some(claude) = claude.as_ref().and_then(|c| c.to_str().map(str::to_string)) else { return false };
        let runner = SystemRunner { path, profile: Some(config_dir.to_path_buf()) };
        match runner.run(&claude, &["auth", "status"], AUTH_STATUS_TIMEOUT) {
            Ok(out) => reports_logged_in(&out.stdout),
            Err(_) => false,
        }
    }
}

#[derive(Deserialize)]
struct AuthStatus {
    #[serde(default, rename = "loggedIn")]
    logged_in: bool,
}

/// Whether the JSON `claude auth status` printed says logged in; it exits 1 when not, so the exit code is not read.
pub fn reports_logged_in(stdout: &str) -> bool {
    serde_json::from_str::<AuthStatus>(stdout.trim()).is_ok_and(|s| s.logged_in)
}

/// The one field of `.claude.json` the app reads; serde drops every other field unread.
#[derive(Deserialize)]
struct Onboarding {
    #[serde(default, rename = "hasCompletedOnboarding")]
    done: bool,
}

fn onboarding_done(config_dir: &Path) -> bool {
    fs::read_to_string(config_dir.join(ONBOARDING_FILE))
        .ok()
        .and_then(|text| serde_json::from_str::<Onboarding>(&text).ok())
        .is_some_and(|o| o.done)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Added {
    id: String,
    ready: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stored {
    active: String,
    #[serde(default)]
    profiles: Vec<Added>,
    /// Ids are never given again, even after their folder was deleted by hand.
    #[serde(default)]
    next_ordinal: u32,
}

impl Default for Stored {
    fn default() -> Self {
        Stored { active: DEFAULT_PROFILE.into(), profiles: Vec::new(), next_ordinal: FIRST_ADDED_ORDINAL }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProfileView {
    pub id: String,
    pub ready: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Listing {
    pub active: String,
    pub profiles: Vec<ProfileView>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProfileError {
    NotFound,
    NotReady,
    Save(String),
}

impl ProfileError {
    /// The code the window maps to a label.
    pub fn code(&self) -> String {
        match self {
            ProfileError::NotFound => "profile_not_found".into(),
            ProfileError::NotReady => "profile_not_ready".into(),
            ProfileError::Save(why) => format!("save_failed:{why}"),
        }
    }
}

pub struct Profiles {
    file: PathBuf,
    home: Option<PathBuf>,
    state: Mutex<Stored>,
    probe: Box<dyn AuthProbe>,
    /// One share at a time: two at once would move the same file aside under one name.
    sharing: Mutex<()>,
    /// One round of `claude auth status` at a time.
    probing: Mutex<()>,
}

impl Profiles {
    /// A missing file means only `default`; an unreadable one too, with the warning to log.
    pub fn open(data_dir: &Path, home: Option<PathBuf>, probe: Box<dyn AuthProbe>) -> (Profiles, Option<String>) {
        let file = data_dir.join(FILE);
        let (state, warning) = match fs::read_to_string(&file) {
            Ok(text) => match serde_json::from_str::<Stored>(&text) {
                Ok(state) => (state, None),
                Err(e) => (Stored::default(), Some(format!("{} is invalid, only the default profile: {e}", file.display()))),
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => (Stored::default(), None),
            Err(e) => (Stored::default(), Some(format!("cannot read {}, only the default profile: {e}", file.display()))),
        };
        let home = home.filter(|h| h.is_absolute());
        (Profiles { file, home, state: Mutex::new(trusted(state)), probe, sharing: Mutex::new(()), probing: Mutex::new(()) }, warning)
    }

    pub fn active(&self) -> String {
        self.state.lock().unwrap().active.clone()
    }

    /// The config folder of a listed profile.
    pub fn config_dir(&self, id: &str) -> Option<PathBuf> {
        let home = self.home.as_ref()?;
        if id == DEFAULT_PROFILE {
            return Some(home.join(DEFAULT_FOLDER));
        }
        self.state.lock().unwrap().profiles.iter().any(|p| p.id == id).then(|| self.folder_of(id)).flatten()
    }

    /// The config folders Dọn bộ nhớ goes through: `default`'s and each added profile stored as ready (SRS-FR-180).
    pub fn ready_config_dirs(&self) -> Vec<PathBuf> {
        let ready: Vec<String> = self.state.lock().unwrap().profiles.iter().filter(|p| p.ready).map(|p| p.id.clone()).collect();
        self.config_dir(DEFAULT_PROFILE).into_iter().chain(ready.iter().filter_map(|id| self.folder_of(id))).collect()
    }

    /// The config folder sessions of the active profile get, `None` while it is `default`.
    pub fn active_config_dir(&self) -> Option<PathBuf> {
        let active = self.active();
        (active != DEFAULT_PROFILE).then(|| self.config_dir(&active)).flatten()
    }

    /// The owner's setup an added profile shares.
    pub fn owner_dir(&self) -> Option<PathBuf> {
        self.home.as_ref().map(|h| h.join(DEFAULT_FOLDER))
    }

    /// The `projects` folder of `default` or of any well-formed id, listed or not: a folder whose
    /// profile is gone keeps its transcripts.
    pub fn projects_dir(&self, id: &str) -> Option<PathBuf> {
        let home = self.home.as_ref()?;
        if id == DEFAULT_PROFILE {
            return Some(home.join(DEFAULT_FOLDER).join(PROJECTS_FOLDER));
        }
        self.folder_of(id).map(|f| f.join(PROJECTS_FOLDER))
    }

    /// `default` first, then every `p<n>` folder under `~/.claude-profiles` in id order, with its `projects` folder.
    pub fn projects_on_disk(&self) -> Vec<(String, PathBuf)> {
        let Some(home) = &self.home else { return Vec::new() };
        let mut added: Vec<(u32, String)> = fs::read_dir(home.join(PROFILES_FOLDER))
            .map(|entries| {
                entries
                    .flatten()
                    .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                    .filter_map(|e| e.file_name().into_string().ok())
                    .filter_map(|name| ordinal(&name).map(|n| (n, name)))
                    .collect()
            })
            .unwrap_or_default();
        added.sort();
        let mut folders = vec![(DEFAULT_PROFILE.to_string(), home.join(DEFAULT_FOLDER).join(PROJECTS_FOLDER))];
        folders.extend(added.into_iter().map(|(_, id)| {
            let projects = home.join(PROFILES_FOLDER).join(&id).join(PROJECTS_FOLDER);
            (id, projects)
        }));
        folders
    }

    fn folder_of(&self, id: &str) -> Option<PathBuf> {
        ordinal(id)?;
        Some(self.home.as_ref()?.join(PROFILES_FOLDER).join(id))
    }

    /// Blocking: probes each profile that is not ready yet and remembers those now ready.
    pub fn list(&self) -> Listing {
        // While another call probes, this one answers with what is stored.
        if let Ok(_one_round) = self.probing.try_lock() {
            self.check_pending(|_| true);
        }
        let state = self.state.lock().unwrap();
        let mut profiles = vec![ProfileView { id: DEFAULT_PROFILE.into(), ready: true }];
        profiles.extend(state.profiles.iter().map(|p| ProfileView { id: p.id.clone(), ready: p.ready }));
        Listing { active: state.active.clone(), profiles }
    }

    /// The caller holds `probing`.
    fn check_pending(&self, wanted: impl Fn(&str) -> bool) {
        let pending: Vec<String> =
            self.state.lock().unwrap().profiles.iter().filter(|p| !p.ready && wanted(&p.id)).map(|p| p.id.clone()).collect();
        let now_ready: Vec<String> = pending
            .into_iter()
            .filter(|id| self.folder_of(id).is_some_and(|dir| self.probe.logged_in(&dir) && onboarding_done(&dir)))
            .collect();
        if now_ready.is_empty() {
            return;
        }
        let mut state = self.state.lock().unwrap();
        let mut next = state.clone();
        for p in next.profiles.iter_mut().filter(|p| now_ready.contains(&p.id)) {
            p.ready = true;
        }
        match self.save(&next) {
            Ok(()) => *state = next,
            Err(e) => crate::diag::error("profiles", &e),
        }
    }

    /// Makes the folder of the next free id and lists it as not ready.
    pub fn add(&self) -> Result<String, ProfileError> {
        let home = self.home.clone().ok_or_else(|| ProfileError::Save("the home folder is not known".into()))?;
        let mut state = self.state.lock().unwrap();
        let held = state.profiles.iter().filter_map(|p| ordinal(&p.id)).max().map_or(FIRST_ADDED_ORDINAL, |n| n.saturating_add(1));
        let root = home.join(PROFILES_FOLDER);
        let taken = |n: &u32| root.join(format!("{ID_PREFIX}{n}")).symlink_metadata().is_ok();
        let n = (state.next_ordinal.max(held)..u32::MAX)
            .find(|n| !taken(n))
            .ok_or_else(|| ProfileError::Save("no profile number is left".into()))?;
        let id = format!("{ID_PREFIX}{n}");
        let folder = root.join(&id);
        fs::create_dir_all(&folder).map_err(|e| ProfileError::Save(format!("cannot create {}: {e}", folder.display())))?;
        let mut next = state.clone();
        next.next_ordinal = n.saturating_add(1);
        next.profiles.push(Added { id: id.clone(), ready: false });
        self.save(&next).map_err(ProfileError::Save)?;
        *state = next;
        drop(state);
        if let Err(e) = self.share(&id) {
            crate::diag::warn("profiles", &format!("the new profile {id} does not share the owner's setup yet: {e}"));
        }
        Ok(id)
    }

    /// Makes a listed added profile share the owner's setup of `~/.claude` again (SRS-FR-239).
    pub fn share(&self, id: &str) -> Result<(), String> {
        let folder = self.config_dir(id).filter(|_| id != DEFAULT_PROFILE).ok_or_else(|| format!("{id} is not an added profile"))?;
        let owner = self.owner_dir().ok_or("the home folder is not known")?;
        let _one_at_a_time = self.sharing.lock().unwrap();
        crate::profile_share::share(&owner, &folder, crate::profile_share::unix_now())
    }

    /// The line the Home Terminal runs to log in on `id` (SRS-FR-235).
    pub fn login_command(&self, id: &str, claude: &Path) -> Option<String> {
        let folder = self.config_dir(id).filter(|_| id != DEFAULT_PROFILE)?;
        Some(crate::launcher::login_command(claude, &folder))
    }

    /// Makes a ready profile the one new sessions use (SRS-FR-237).
    pub fn choose(&self, id: &str) -> Result<(), ProfileError> {
        {
            let _one_round = self.probing.lock().unwrap();
            self.check_pending(|pending| pending == id);
        }
        let mut state = self.state.lock().unwrap();
        if id != DEFAULT_PROFILE {
            match state.profiles.iter().find(|p| p.id == id) {
                None => return Err(ProfileError::NotFound),
                Some(p) if !p.ready => return Err(ProfileError::NotReady),
                Some(_) => {}
            }
        }
        let mut next = state.clone();
        next.active = id.to_string();
        self.save(&next).map_err(ProfileError::Save)?;
        *state = next;
        Ok(())
    }

    fn save(&self, state: &Stored) -> Result<(), String> {
        let write = || -> io::Result<()> {
            let dir = self.file.parent().ok_or_else(|| io::Error::other("no data folder"))?;
            fs::create_dir_all(dir)?;
            let tmp = dir.join(TMP);
            fs::write(&tmp, serde_json::to_vec_pretty(state).map_err(io::Error::other)?)?;
            fs::rename(&tmp, &self.file)
        };
        write().map_err(|e| format!("cannot write {}: {e}", self.file.display()))
    }
}

/// The number in `p<n>`, `n` from 2 up and written without a sign or leading zero.
pub fn ordinal(id: &str) -> Option<u32> {
    let n: u32 = id.strip_prefix(ID_PREFIX)?.parse().ok()?;
    (n >= FIRST_ADDED_ORDINAL && id == format!("{ID_PREFIX}{n}")).then_some(n)
}

/// An id from the file becomes a folder name and a shell argument: only well-formed ids, each
/// once, are kept, and an active profile that is not listed means `default`.
fn trusted(mut state: Stored) -> Stored {
    let mut seen = Vec::new();
    state.profiles.retain(|p| {
        let fine = ordinal(&p.id).is_some() && !seen.contains(&p.id);
        seen.push(p.id.clone());
        fine
    });
    if state.active != DEFAULT_PROFILE && !state.profiles.iter().any(|p| p.id == state.active) {
        state.active = DEFAULT_PROFILE.into();
    }
    state
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub const LOGGED_IN_MARKER: &str = ".fake-logged-in";

    /// Logged in when the folder holds a marker file.
    pub struct MarkerProbe;

    impl AuthProbe for MarkerProbe {
        fn logged_in(&self, config_dir: &Path) -> bool {
            config_dir.join(LOGGED_IN_MARKER).exists()
        }
    }

    pub struct Fixture {
        pub data: tempfile::TempDir,
        pub home: tempfile::TempDir,
    }

    impl Fixture {
        pub fn new() -> Fixture {
            Fixture { data: tempfile::tempdir().unwrap(), home: tempfile::tempdir().unwrap() }
        }

        pub fn open(&self) -> Profiles {
            Profiles::open(self.data.path(), Some(self.home.path().to_path_buf()), Box::new(MarkerProbe)).0
        }

        pub fn folder(&self, id: &str) -> PathBuf {
            self.home.path().join(PROFILES_FOLDER).join(id)
        }

        pub fn finish_login(&self, id: &str) {
            fs::write(self.folder(id).join(LOGGED_IN_MARKER), "").unwrap();
            fs::write(self.folder(id).join(ONBOARDING_FILE), r#"{"hasCompletedOnboarding":true,"other":1}"#).unwrap();
        }
    }

    fn view(id: &str, ready: bool) -> ProfileView {
        ProfileView { id: id.into(), ready }
    }

    /// A marker probe that also keeps every folder it was asked about.
    struct RecordingProbe(std::sync::Arc<Mutex<Vec<PathBuf>>>);

    impl AuthProbe for RecordingProbe {
        fn logged_in(&self, config_dir: &Path) -> bool {
            self.0.lock().unwrap().push(config_dir.to_path_buf());
            MarkerProbe.logged_in(config_dir)
        }
    }

    fn recorded(f: &Fixture) -> (Profiles, std::sync::Arc<Mutex<Vec<PathBuf>>>) {
        let asked = std::sync::Arc::new(Mutex::new(Vec::new()));
        let profiles = Profiles::open(f.data.path(), Some(f.home.path().to_path_buf()), Box::new(RecordingProbe(asked.clone()))).0;
        (profiles, asked)
    }

    #[test]
    fn choosing_probes_only_the_chosen_profile() {
        let f = Fixture::new();
        let (profiles, asked) = recorded(&f);
        profiles.add().unwrap();
        profiles.add().unwrap();
        f.finish_login("p2");
        asked.lock().unwrap().clear();
        assert_eq!(profiles.choose("p2"), Ok(()));
        assert_eq!(*asked.lock().unwrap(), vec![f.folder("p2")]);
    }

    #[test]
    fn a_listing_during_another_probe_answers_without_probing() {
        let f = Fixture::new();
        let (profiles, asked) = recorded(&f);
        profiles.add().unwrap();
        f.finish_login("p2");
        asked.lock().unwrap().clear();
        let held = profiles.probing.lock().unwrap();
        assert_eq!(profiles.list().profiles, vec![view("default", true), view("p2", false)]);
        drop(held);
        assert!(asked.lock().unwrap().is_empty());
        assert_eq!(profiles.list().profiles, vec![view("default", true), view("p2", true)]);
    }

    #[test]
    fn only_the_default_profile_without_a_file() {
        let f = Fixture::new();
        let listing = f.open().list();
        assert_eq!(listing, Listing { active: "default".into(), profiles: vec![view("default", true)] });
    }

    #[test]
    fn an_invalid_file_means_only_the_default_profile_with_a_warning() {
        let f = Fixture::new();
        fs::write(f.data.path().join(FILE), "{not json").unwrap();
        let (profiles, warning) = Profiles::open(f.data.path(), Some(f.home.path().into()), Box::new(MarkerProbe));
        assert!(warning.is_some());
        assert_eq!(profiles.list().profiles, vec![view("default", true)]);
    }

    #[test]
    fn adding_makes_p2_with_its_folder_not_ready() {
        let f = Fixture::new();
        let profiles = f.open();
        assert_eq!(profiles.add(), Ok("p2".to_string()));
        assert!(f.folder("p2").is_dir());
        assert_eq!(profiles.list().profiles, vec![view("default", true), view("p2", false)]);
    }

    #[test]
    fn a_leftover_folder_is_skipped() {
        let f = Fixture::new();
        fs::create_dir_all(f.folder("p2")).unwrap();
        fs::write(f.folder("p2").join("keep.txt"), "x").unwrap();
        assert_eq!(f.open().add(), Ok("p3".to_string()));
        assert_eq!(fs::read_to_string(f.folder("p2").join("keep.txt")).unwrap(), "x");
    }

    #[test]
    fn an_id_is_not_given_again_after_its_folder_was_deleted() {
        let f = Fixture::new();
        let profiles = f.open();
        profiles.add().unwrap();
        fs::remove_dir_all(f.folder("p2")).unwrap();
        fs::write(f.data.path().join(FILE), r#"{"active":"default","profiles":[],"nextOrdinal":3}"#).unwrap();
        assert_eq!(f.open().add(), Ok("p3".to_string()));
    }

    #[test]
    fn a_profiles_root_that_cannot_be_made_adds_nothing() {
        let f = Fixture::new();
        fs::write(f.home.path().join(PROFILES_FOLDER), "a file in the way").unwrap();
        let profiles = f.open();
        assert!(matches!(profiles.add(), Err(ProfileError::Save(_))));
        assert_eq!(profiles.list().profiles.len(), 1);
    }

    #[test]
    fn without_a_home_nothing_is_added() {
        let f = Fixture::new();
        let profiles = Profiles::open(f.data.path(), None, Box::new(MarkerProbe)).0;
        assert!(matches!(profiles.add(), Err(ProfileError::Save(_))));
    }

    #[test]
    fn logged_in_and_onboarded_is_ready() {
        let f = Fixture::new();
        let profiles = f.open();
        profiles.add().unwrap();
        f.finish_login("p2");
        assert_eq!(profiles.list().profiles[1], view("p2", true));
    }

    #[test]
    fn logged_in_but_not_onboarded_is_not_ready() {
        let f = Fixture::new();
        let profiles = f.open();
        profiles.add().unwrap();
        fs::write(f.folder("p2").join(LOGGED_IN_MARKER), "").unwrap();
        fs::write(f.folder("p2").join(ONBOARDING_FILE), r#"{"numStartups":1}"#).unwrap();
        assert_eq!(profiles.list().profiles[1], view("p2", false));
    }

    #[test]
    fn onboarded_but_not_logged_in_is_not_ready() {
        let f = Fixture::new();
        let profiles = f.open();
        profiles.add().unwrap();
        fs::write(f.folder("p2").join(ONBOARDING_FILE), r#"{"hasCompletedOnboarding":true}"#).unwrap();
        assert_eq!(profiles.list().profiles[1], view("p2", false));
    }

    #[test]
    fn readiness_is_kept_in_the_file() {
        let f = Fixture::new();
        let profiles = f.open();
        profiles.add().unwrap();
        f.finish_login("p2");
        profiles.list();
        fs::remove_file(f.folder("p2").join(LOGGED_IN_MARKER)).unwrap();
        assert_eq!(f.open().list().profiles[1], view("p2", true));
    }

    #[test]
    fn choosing_a_ready_profile_is_kept_across_opens() {
        let f = Fixture::new();
        let profiles = f.open();
        profiles.add().unwrap();
        f.finish_login("p2");
        assert_eq!(profiles.choose("p2"), Ok(()));
        let again = f.open();
        assert_eq!(again.active(), "p2");
        assert_eq!(again.active_config_dir(), Some(f.folder("p2")));
    }

    #[test]
    fn a_profile_that_is_not_ready_cannot_be_chosen() {
        let f = Fixture::new();
        let profiles = f.open();
        profiles.add().unwrap();
        assert_eq!(profiles.choose("p2"), Err(ProfileError::NotReady));
        assert_eq!(profiles.active(), "default");
    }

    #[test]
    fn the_config_folders_to_clean_are_the_default_and_every_ready_profile() {
        let f = Fixture::new();
        let profiles = f.open();
        profiles.add().unwrap();
        profiles.add().unwrap();
        f.finish_login("p3");
        profiles.list();
        assert_eq!(profiles.ready_config_dirs(), vec![f.home.path().join(DEFAULT_FOLDER), f.folder("p3")]);
    }

    #[test]
    fn an_unknown_profile_cannot_be_chosen() {
        let f = Fixture::new();
        assert_eq!(f.open().choose("p9"), Err(ProfileError::NotFound));
    }

    #[test]
    fn back_to_default_gives_no_config_folder() {
        let f = Fixture::new();
        let profiles = f.open();
        profiles.add().unwrap();
        f.finish_login("p2");
        profiles.choose("p2").unwrap();
        profiles.choose("default").unwrap();
        assert_eq!(profiles.active_config_dir(), None);
    }

    #[test]
    fn ids_from_the_file_are_trusted_only_when_well_formed() {
        let f = Fixture::new();
        let text = r#"{"active":"../x","profiles":[{"id":"../x","ready":true},{"id":"p02","ready":true},{"id":"p3","ready":true},{"id":"p3","ready":false}],"nextOrdinal":4}"#;
        fs::write(f.data.path().join(FILE), text).unwrap();
        let listing = f.open().list();
        assert_eq!(listing, Listing { active: "default".into(), profiles: vec![view("default", true), view("p3", true)] });
    }

    #[test]
    fn projects_folders_on_disk_hold_default_first_and_every_profile_folder() {
        let f = Fixture::new();
        for name in ["p10", "p2", "notes", "p02"] {
            fs::create_dir_all(f.folder(name)).unwrap();
        }
        fs::write(f.folder("p3"), "a file").ok();
        let ids: Vec<String> = f.open().projects_on_disk().into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, vec!["default", "p2", "p10"]);
    }

    #[test]
    fn adding_shares_the_owners_settings_into_the_new_folder() {
        let f = Fixture::new();
        fs::create_dir_all(f.home.path().join(DEFAULT_FOLDER)).unwrap();
        fs::write(f.home.path().join(DEFAULT_FOLDER).join("settings.json"), "{}").unwrap();
        f.open().add().unwrap();
        assert_eq!(fs::read_to_string(f.folder("p2").join("settings.json")).unwrap(), "{}");
    }

    #[test]
    fn the_default_profile_is_not_shared_into_and_has_no_login_line() {
        let f = Fixture::new();
        let profiles = f.open();
        assert!(profiles.share("default").is_err());
        assert_eq!(profiles.login_command("default", Path::new("/bin/claude")), None);
        profiles.add().unwrap();
        assert!(profiles.login_command("p2", Path::new("/bin/claude")).unwrap().contains("p2"));
    }

    #[test]
    fn auth_status_output_is_read_for_logged_in_only() {
        assert!(reports_logged_in("{\n  \"loggedIn\": true,\n  \"authMethod\": \"claude.ai\"\n}\n"));
        assert!(!reports_logged_in(r#"{"loggedIn": false, "authMethod": "none"}"#));
        assert!(!reports_logged_in("Not logged in"));
        assert!(!reports_logged_in(""));
    }
}
