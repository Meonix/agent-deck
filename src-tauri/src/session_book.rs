//! The Session Book (SRS-FR-193): what each open or stopped session is called and which
//! conversation it continues. An entry's id is also the id of its pane.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::pane_chat::reported_session;
use crate::panes::resume_id;
use crate::session_title::UNTITLED;

const FILE: &str = "sessions.json";
const TMP: &str = "sessions.json.tmp";
const BAD: &str = "sessions.json.bad";
const VERSION: u32 = 1;
pub const MAX_SESSIONS: usize = 10;
const MAX_NAME: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub workspace: String,
    pub conversation: String,
    /// A prompt was sent, so Claude Code has a history of the conversation to resume.
    pub prompted: bool,
    /// When the process exited abnormally, in ms; None while it runs or after a quit.
    pub exited_at: Option<u64>,
    /// The Claude profile the session runs on (SRS-FR-238); entries written before profiles are on the default.
    #[serde(default = "default_profile")]
    pub profile: String,
}

fn default_profile() -> String {
    crate::profiles::DEFAULT_PROFILE.to_string()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    Full,
    /// Another entry already holds the conversation.
    AlreadyThere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    Required,
    TooLong,
    Invalid,
}

#[derive(Debug, Serialize, Deserialize)]
struct Document {
    version: u32,
    sessions: Vec<Entry>,
}

/// A pane remembered by a version that had no Session Book.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    pub workspace_id: String,
    pub session_id: String,
    pub title: String,
}

pub struct SessionBook {
    dir: PathBuf,
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    entries: Vec<Entry>,
    /// The current run of each entry whose process was started.
    runs: HashMap<String, u64>,
    last_run: u64,
    /// The unusable file is still in place, so it must not be overwritten.
    read_only: bool,
}

impl SessionBook {
    /// The book, and what to log when its file was unusable; that text holds nothing from the file.
    pub fn load(dir: PathBuf) -> (Self, Option<String>) {
        let mut inner = Inner::default();
        let mut warning = None;
        match read(&dir.join(FILE)) {
            Ok(entries) => inner.entries = entries,
            Err(reason) => {
                warning = Some(match fs::rename(dir.join(FILE), dir.join(BAD)) {
                    Ok(()) => format!("{FILE} was unusable ({reason}) and is kept as {BAD}"),
                    Err(e) => {
                        inner.read_only = true;
                        format!("{FILE} is unusable ({reason}) and could not be moved ({}); sessions are not kept", e.kind())
                    }
                });
            }
        }
        let book = SessionBook {
            dir,
            inner: Mutex::new(inner),
        };
        (book, warning)
    }

    pub fn entries(&self) -> Vec<Entry> {
        self.inner.lock().unwrap().entries.clone()
    }

    pub fn get(&self, id: &str) -> Option<Entry> {
        let inner = self.inner.lock().unwrap();
        inner.entries.iter().find(|e| e.id == id).cloned()
    }

    pub fn add(&self, entry: Entry) -> Result<(), BookError> {
        self.change(|inner| {
            if inner.entries.iter().any(|e| e.conversation == entry.conversation) {
                return Err(BookError::AlreadyThere);
            }
            if inner.entries.len() >= MAX_SESSIONS {
                return Err(BookError::Full);
            }
            inner.entries.push(entry);
            Ok(())
        })
    }

    /// The entry id of each pane, None for one without a usable session id. Not held to the limit.
    pub fn import(&self, panes: Vec<Imported>) -> Vec<Option<String>> {
        self.change(|inner| {
            panes
                .into_iter()
                .map(|pane| {
                    let conversation = resume_id(&pane.session_id).ok()?.0;
                    if let Some(held) = inner.entries.iter().find(|e| e.conversation == conversation) {
                        return Some(held.id.clone());
                    }
                    let id = uuid::Uuid::new_v4().to_string();
                    inner.entries.push(Entry {
                        id: id.clone(),
                        name: name_of_title(&pane.title),
                        workspace: pane.workspace_id,
                        conversation,
                        prompted: true,
                        exited_at: None,
                        profile: default_profile(),
                    });
                    Some(id)
                })
                .collect()
        })
    }

    pub fn remove(&self, id: &str) {
        self.change(|inner| {
            inner.entries.retain(|e| e.id != id);
            inner.runs.remove(id);
        })
    }

    /// Exits from now on say nothing about the sessions: the app is ending them itself.
    pub fn end_runs(&self) {
        self.inner.lock().unwrap().runs.clear();
    }

    /// Drops what could not be resumed and never held a prompt (SRS-FR-084).
    pub fn forget_unprompted(&self, exists: impl Fn(&Entry) -> bool) {
        self.change(|inner| {
            let Inner { entries, runs, .. } = inner;
            entries.retain(|e| e.prompted || runs.contains_key(&e.id) || exists(e));
        })
    }

    /// A session reopened on another profile runs there from now on (SRS-FR-240).
    pub fn set_profile(&self, id: &str, profile: &str) {
        self.change(|inner| {
            if let Some(entry) = inner.entries.iter_mut().find(|e| e.id == id) {
                entry.profile = profile.to_string();
            }
        })
    }

    fn change<T>(&self, change: impl FnOnce(&mut Inner) -> T) -> T {
        let mut inner = self.inner.lock().unwrap();
        let before = inner.entries.clone();
        let result = change(&mut inner);
        if inner.entries != before
            && !inner.read_only
            && let Err(e) = write(&self.dir, &inner.entries)
        {
            crate::diag::error("sessions", &format!("{FILE} could not be written: {e}"));
        }
        result
    }
}

/// One run of an entry's process. What it reports counts only while it is the current run.
#[derive(Clone)]
pub struct BookRun {
    book: Arc<SessionBook>,
    id: String,
    number: u64,
    exited_before: Option<u64>,
}

impl BookRun {
    pub fn start(book: &Arc<SessionBook>, id: &str) -> Self {
        let (number, exited_before) = book.change(|inner| {
            inner.last_run += 1;
            inner.runs.insert(id.to_string(), inner.last_run);
            let entry = inner.entries.iter_mut().find(|e| e.id == id);
            (inner.last_run, entry.and_then(|e| e.exited_at.take()))
        });
        BookRun {
            book: book.clone(),
            id: id.to_string(),
            number,
            exited_before,
        }
    }

    /// The process did not start, so the entry is as before.
    pub fn abandon(&self) {
        self.change(|entry| entry.exited_at = self.exited_before);
        let mut inner = self.book.inner.lock().unwrap();
        if inner.runs.get(&self.id) == Some(&self.number) {
            inner.runs.remove(&self.id);
        }
    }

    pub fn exited(&self, code: Option<i32>, now: u64) {
        if code != Some(0) {
            self.change(|entry| entry.exited_at = Some(now));
        }
    }

    /// `/clear` moves the entry to a new conversation, which has no history before its first prompt.
    pub fn hook(&self, event: &Value) {
        let Some(conversation) = reported_session(event).and_then(|id| resume_id(id).ok()) else {
            return;
        };
        self.change(|entry| {
            if entry.conversation != conversation.0 {
                entry.conversation = conversation.0;
                entry.prompted = false;
            }
            if event["hook_event_name"] == "UserPromptSubmit" {
                entry.prompted = true;
            }
        });
    }

    fn change(&self, change: impl FnOnce(&mut Entry)) {
        self.book.change(|inner| {
            if inner.runs.get(&self.id) == Some(&self.number)
                && let Some(entry) = inner.entries.iter_mut().find(|e| e.id == self.id)
            {
                change(entry);
            }
        });
    }
}

/// The name a user typed for a new session (SRS-FR-190).
pub fn session_name(raw: &str) -> Result<String, NameError> {
    let name = raw.trim();
    if name.is_empty() {
        Err(NameError::Required)
    } else if name.chars().count() > MAX_NAME {
        Err(NameError::TooLong)
    } else if name.chars().any(char::is_control) {
        Err(NameError::Invalid)
    } else {
        Ok(name.to_string())
    }
}

/// The name of a resumed session (SRS-FR-191).
pub fn name_of_title(title: &str) -> String {
    let clean: String = title.chars().filter(|c| !c.is_control()).collect();
    let cut: String = clean.trim().chars().take(MAX_NAME).collect();
    match cut.trim_end() {
        "" => UNTITLED.to_string(),
        name => name.to_string(),
    }
}

/// True also when the projects folder cannot be listed: Claude Code then decides.
pub fn conversation_exists(projects_dir: &Path, conversation: &str) -> bool {
    let name = format!("{conversation}.jsonl");
    match fs::read_dir(projects_dir) {
        Ok(folders) => folders.flatten().any(|f| f.path().join(&name).is_file()),
        Err(e) => e.kind() != io::ErrorKind::NotFound,
    }
}

fn read(file: &Path) -> Result<Vec<Entry>, String> {
    let bytes = match fs::read(file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.kind().to_string()),
    };
    // Only the position: serde's own message can quote the file.
    let document: Document = serde_json::from_slice(&bytes)
        .map_err(|e| format!("line {} column {}", e.line(), e.column()))?;
    if document.version != VERSION {
        return Err(format!("version {}", document.version));
    }
    let entries = document.sessions;
    for (i, entry) in entries.iter().enumerate() {
        if resume_id(&entry.id).is_err() || resume_id(&entry.conversation).is_err() {
            return Err(format!("entry {} has no valid id", i + 1));
        }
        if entries[..i].iter().any(|e| e.id == entry.id) {
            return Err(format!("entry {} repeats an id", i + 1));
        }
    }
    Ok(entries)
}

fn write(dir: &Path, entries: &[Entry]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let document = Document {
        version: VERSION,
        sessions: entries.to_vec(),
    };
    let json = serde_json::to_vec_pretty(&document).map_err(io::Error::other)?;
    let tmp = dir.join(TMP);
    fs::write(&tmp, json)?;
    fs::rename(&tmp, dir.join(FILE))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    const C1: &str = "0b6f9a52-6c4e-4a39-9d6e-3f1f4f2a7c10";
    const C2: &str = "1c7fab63-7d5f-4b4a-8e7f-4a205a3b8d21";

    fn book(dir: &Path) -> Arc<SessionBook> {
        let (book, warning) = SessionBook::load(dir.to_path_buf());
        assert_eq!(warning, None);
        Arc::new(book)
    }

    fn id(n: usize) -> String {
        format!("00000000-0000-4000-8000-{n:012}")
    }

    fn entry(n: usize, name: &str) -> Entry {
        Entry {
            id: id(n),
            name: name.into(),
            workspace: "/w/a".into(),
            conversation: format!("11111111-0000-4000-8000-{n:012}"),
            prompted: false,
            exited_at: None,
            profile: "default".into(),
        }
    }

    fn only(book: &SessionBook) -> Entry {
        let mut entries = book.entries();
        assert_eq!(entries.len(), 1);
        entries.remove(0)
    }

    #[test]
    fn entries_survive_a_reload_in_order() {
        let data = tempdir().unwrap();
        let first = book(data.path());
        first.add(entry(1, "Sửa login")).unwrap();
        first.add(entry(2, "Dọn CI")).unwrap();

        let again = book(data.path()).entries();

        assert_eq!(again, [entry(1, "Sửa login"), entry(2, "Dọn CI")]);
        assert!(!data.path().join("sessions.json.tmp").exists());
    }

    #[test]
    fn the_file_has_the_documented_shape() {
        let data = tempdir().unwrap();
        book(data.path()).add(entry(1, "Sửa login")).unwrap();
        let text = fs::read_to_string(data.path().join("sessions.json")).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&text).unwrap(),
            json!({"version": 1, "sessions": [{
                "id": id(1), "name": "Sửa login", "workspace": "/w/a",
                "conversation": entry(1, "").conversation, "prompted": false, "exitedAt": null,
                "profile": "default"
            }]})
        );
    }

    #[test]
    fn an_unusable_file_is_kept_as_bad_with_a_warning_that_names_nothing() {
        let held = |conversation: &str, id: &str| {
            json!({"version": 1, "sessions": [{"id": id, "name": "Bí mật", "workspace": "/w/a",
                "conversation": conversation, "prompted": true, "exitedAt": null}]})
            .to_string()
        };
        let twice = {
            let mut v: Value = serde_json::from_str(&held(C1, &id(1))).unwrap();
            let one = v["sessions"][0].clone();
            v["sessions"].as_array_mut().unwrap().push(one);
            v.to_string()
        };
        for text in [
            "{not json".to_string(),
            r#"{"version":1,"sessions":[{"name":"Bí mật"}]}"#.to_string(),
            r#"{"version":2,"sessions":[]}"#.to_string(),
            held("--help", &id(1)),
            held(C1, "home"),
            twice,
        ] {
            let data = tempdir().unwrap();
            fs::write(data.path().join("sessions.json"), &text).unwrap();

            let (book, warning) = SessionBook::load(data.path().to_path_buf());

            assert!(book.entries().is_empty(), "{text}");
            let warning = warning.expect("a warning");
            assert!(!warning.contains("Bí mật"), "{warning}");
            let kept = fs::read_to_string(data.path().join("sessions.json.bad")).unwrap();
            assert_eq!(kept, text);
            assert!(!data.path().join("sessions.json").exists());
        }
    }

    #[test]
    fn an_unusable_file_that_cannot_be_moved_is_never_overwritten() {
        let data = tempdir().unwrap();
        // A folder under the name of the file: it cannot be read, and `.bad` is taken.
        fs::create_dir_all(data.path().join("sessions.json/x")).unwrap();
        fs::create_dir_all(data.path().join("sessions.json.bad/x")).unwrap();

        let (book, warning) = SessionBook::load(data.path().to_path_buf());

        assert!(warning.is_some());
        book.add(entry(1, "a")).unwrap();
        assert_eq!(book.entries().len(), 1);
        assert!(data.path().join("sessions.json/x").is_dir());
        assert!(!data.path().join("sessions.json.tmp").exists());
    }

    #[test]
    fn a_folder_that_cannot_be_written_does_not_stop_a_session() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let (book, _) = SessionBook::load(file.path().to_path_buf());
        assert_eq!(book.add(entry(1, "a")), Ok(()));
        assert_eq!(book.entries(), [entry(1, "a")]);
    }

    #[test]
    fn a_name_is_trimmed_and_holds_1_to_60_characters() {
        assert_eq!(session_name("  Sửa login "), Ok("Sửa login".into()));
        assert_eq!(session_name(""), Err(NameError::Required));
        assert_eq!(session_name(" \t "), Err(NameError::Required));
        let sixty = "ộ".repeat(60);
        assert_eq!(session_name(&sixty), Ok(sixty.clone()));
        assert_eq!(session_name(&format!("{sixty}ộ")), Err(NameError::TooLong));
        assert_eq!(session_name("a\u{1b}[31mb"), Err(NameError::Invalid));
        assert_eq!(session_name("a\nb"), Err(NameError::Invalid));
    }

    #[test]
    fn a_title_becomes_a_name_of_at_most_60_characters() {
        assert_eq!(name_of_title("Scaffold Tauri app"), "Scaffold Tauri app");
        let long: String = "ứng dụng ".chars().cycle().take(75).collect();
        let cut: String = long.chars().take(60).collect();
        assert_eq!(name_of_title(&long), cut.trim_end());
        assert_eq!(name_of_title(" a\u{7}b "), "ab");
        assert_eq!(name_of_title("  "), UNTITLED);
    }

    #[test]
    fn the_eleventh_session_is_refused_until_one_leaves() {
        let data = tempdir().unwrap();
        let book = book(data.path());
        for n in 1..=10 {
            book.add(entry(n, "same name")).unwrap();
        }
        assert_eq!(book.add(entry(11, "x")), Err(BookError::Full));
        assert_eq!(book.entries().len(), 10);

        book.remove(&id(3));

        assert_eq!(book.add(entry(11, "x")), Ok(()));
        assert!(!super::tests::book(data.path()).entries().iter().any(|e| e.id == id(3)));
    }

    #[test]
    fn a_conversation_is_in_the_book_once() {
        let data = tempdir().unwrap();
        let book = book(data.path());
        book.add(entry(1, "a")).unwrap();
        let same = Entry { id: id(2), ..entry(1, "b") };
        assert_eq!(book.add(same), Err(BookError::AlreadyThere));
    }

    #[test]
    fn import_takes_more_than_10_panes_and_repeats_nothing() {
        let data = tempdir().unwrap();
        let book = book(data.path());
        let panes: Vec<Imported> = (1..=12)
            .map(|n| Imported {
                workspace_id: "/w/a".into(),
                session_id: entry(n, "").conversation,
                title: "t".repeat(75),
            })
            .collect();

        let ids = book.import(panes.clone());
        let again = book.import(panes);

        assert_eq!(ids, again);
        assert!(ids.iter().all(Option::is_some));
        let entries = book.entries();
        assert_eq!(entries.len(), 12);
        assert_eq!(entries[0].name, "t".repeat(60));
        assert!(entries[0].prompted, "it was remembered, so it has a history");
        assert_eq!(Some(entries[0].id.clone()), ids[0]);
    }

    #[test]
    fn import_leaves_out_what_is_not_a_session_id() {
        let data = tempdir().unwrap();
        let book = book(data.path());
        let bad = Imported { workspace_id: "/w".into(), session_id: "--help".into(), title: "x".into() };
        assert_eq!(book.import(vec![bad]), [None]);
        assert!(book.entries().is_empty());
    }

    #[test]
    fn an_abnormal_exit_is_marked_with_its_time_and_a_normal_one_is_not() {
        let data = tempdir().unwrap();
        let book = book(data.path());
        book.add(entry(1, "a")).unwrap();

        let run = BookRun::start(&book, &id(1));
        run.exited(Some(0), 5);
        assert_eq!(only(&book).exited_at, None);

        for code in [Some(1), None] {
            let run = BookRun::start(&book, &id(1));
            assert_eq!(only(&book).exited_at, None, "it runs again");
            run.exited(code, 912);
            assert_eq!(only(&super::tests::book(data.path())).exited_at, Some(912));
        }
    }

    #[test]
    fn an_exit_after_a_quit_or_of_an_earlier_run_marks_nothing() {
        let data = tempdir().unwrap();
        let book = book(data.path());
        book.add(entry(1, "a")).unwrap();

        let old = BookRun::start(&book, &id(1));
        let current = BookRun::start(&book, &id(1));
        old.exited(Some(1), 5);
        assert_eq!(only(&book).exited_at, None);

        book.end_runs();
        current.exited(None, 6);
        assert_eq!(only(&book).exited_at, None);
    }

    #[test]
    fn a_start_that_failed_leaves_the_entry_as_it_was() {
        let data = tempdir().unwrap();
        let book = book(data.path());
        book.add(entry(1, "a")).unwrap();
        BookRun::start(&book, &id(1)).exited(Some(1), 912);

        BookRun::start(&book, &id(1)).abandon();

        assert_eq!(only(&book).exited_at, Some(912));
    }

    #[test]
    fn the_entry_follows_the_conversation_and_its_first_prompt() {
        let data = tempdir().unwrap();
        let book = book(data.path());
        book.add(Entry { conversation: C1.into(), ..entry(1, "a") }).unwrap();
        let run = BookRun::start(&book, &id(1));
        let hook = |name: &str, session: &str| {
            run.hook(&json!({"hook_event_name": name, "session_id": session}));
            let e = only(&super::tests::book(data.path()));
            (e.conversation, e.prompted)
        };

        assert_eq!(hook("SessionStart", C1), (C1.into(), false));
        assert_eq!(hook("UserPromptSubmit", C1), (C1.into(), true));
        assert_eq!(hook("SessionStart", C2), (C2.into(), false), "/clear");
        assert_eq!(hook("SessionEnd", C1), (C2.into(), false), "late");
        assert_eq!(hook("UserPromptSubmit", C2), (C2.into(), true));
        assert_eq!(hook("SessionStart", "--help"), (C2.into(), true), "not an id");
    }

    #[test]
    fn an_entry_written_without_a_profile_is_on_the_default_profile() {
        let data = tempdir().unwrap();
        let old = json!({"version": 1, "sessions": [{"id": id(1), "name": "a", "workspace": "/w/a", "conversation": C1, "prompted": true, "exitedAt": null}]});
        fs::write(data.path().join("sessions.json"), old.to_string()).unwrap();
        assert_eq!(only(&book(data.path())).profile, "default");
    }

    #[test]
    fn a_changed_profile_is_kept_across_a_reload() {
        let data = tempdir().unwrap();
        book(data.path()).add(entry(1, "a")).unwrap();
        book(data.path()).set_profile(&id(1), "p2");
        assert_eq!(only(&book(data.path())).profile, "p2");
    }

    #[test]
    fn launch_forgets_only_sessions_with_neither_a_prompt_nor_a_history() {
        let data = tempdir().unwrap();
        let book = book(data.path());
        for n in 1..=4 {
            book.add(Entry { prompted: n == 1, ..entry(n, "a") }).unwrap();
        }
        let _running = BookRun::start(&book, &id(4));

        book.forget_unprompted(|e| e.conversation == entry(2, "").conversation);

        let left: Vec<String> = book.entries().into_iter().map(|e| e.id).collect();
        assert_eq!(left, [id(1), id(2), id(4)]);
    }

    #[test]
    fn a_conversation_exists_when_any_project_folder_has_its_file() {
        let home = tempdir().unwrap();
        let projects = home.path().join("projects");
        assert!(!conversation_exists(&projects, C1), "no projects at all");
        fs::create_dir_all(projects.join("-w-a")).unwrap();
        assert!(!conversation_exists(&projects, C1));
        fs::write(projects.join("-w-a").join(format!("{C1}.jsonl")), "").unwrap();
        assert!(conversation_exists(&projects, C1));
    }

    #[test]
    fn a_projects_folder_that_cannot_be_listed_leaves_the_answer_to_claude_code() {
        let file = tempfile::NamedTempFile::new().unwrap();
        assert!(conversation_exists(file.path(), C1));
    }
}
