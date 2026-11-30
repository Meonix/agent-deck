use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::AppState;

const FILE: &str = "settings.json";
const TMP: &str = "settings.json.tmp";
const BAK: &str = "settings.json.bak";
const MAX_CODE_MODE_SESSIONS: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionMode {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "acceptEdits")]
    AcceptEdits,
    #[serde(rename = "auto")]
    Auto,
}

impl PermissionMode {
    /// The value Claude Code takes after `--permission-mode`.
    pub fn as_arg(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::AcceptEdits => "acceptEdits",
            Self::Auto => "auto",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub version: u32,
    pub permission_mode: PermissionMode,
    pub code_mode: bool,
    /// Oldest first; the last entry is the most recently recorded session.
    pub code_mode_sessions: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            version: 1,
            permission_mode: PermissionMode::Auto,
            code_mode: true,
            code_mode_sessions: Vec::new(),
        }
    }
}

pub struct SettingsStore {
    dir: PathBuf,
    current: Mutex<Settings>,
}

impl SettingsStore {
    pub fn load(dir: PathBuf) -> io::Result<Self> {
        let current = read(&dir)?;
        Ok(Self {
            dir,
            current: Mutex::new(current),
        })
    }

    pub fn snapshot(&self) -> Settings {
        self.current.lock().unwrap().clone()
    }

    pub fn set_permission_mode(&self, mode: PermissionMode) -> io::Result<()> {
        self.update(|s| s.permission_mode = mode)
    }

    pub fn set_code_mode(&self, on: bool) -> io::Result<()> {
        self.update(|s| s.code_mode = on)
    }

    pub fn record_code_mode_session(&self, id: &str) -> io::Result<()> {
        self.update(|s| {
            s.code_mode_sessions.retain(|x| x != id);
            s.code_mode_sessions.push(id.to_string());
            let excess = s
                .code_mode_sessions
                .len()
                .saturating_sub(MAX_CODE_MODE_SESSIONS);
            s.code_mode_sessions.drain(..excess);
        })
    }

    pub fn forget_code_mode_session(&self, id: &str) -> io::Result<()> {
        self.update(|s| s.code_mode_sessions.retain(|x| x != id))
    }

    /// Memory changes only after the file is written, so the two never disagree.
    fn update(&self, change: impl FnOnce(&mut Settings)) -> io::Result<()> {
        let mut guard = self.current.lock().unwrap();
        let mut next = guard.clone();
        change(&mut next);
        write(&self.dir, &next)?;
        *guard = next;
        Ok(())
    }
}

fn read(dir: &Path) -> io::Result<Settings> {
    let file = dir.join(FILE);
    let bytes = match fs::read(&file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Settings::default()),
        Err(e) => return Err(e),
    };
    match serde_json::from_slice::<Settings>(&bytes) {
        Ok(settings) => Ok(settings),
        Err(_) => {
            // Keep the unreadable file for manual recovery instead of overwriting it on next save.
            fs::rename(&file, dir.join(BAK))?;
            Ok(Settings::default())
        }
    }
}

fn write(dir: &Path, settings: &Settings) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let json = serde_json::to_vec_pretty(settings).map_err(io::Error::other)?;
    let tmp = dir.join(TMP);
    fs::write(&tmp, json)?;
    fs::rename(&tmp, dir.join(FILE))
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.snapshot()
}

#[tauri::command]
pub fn set_permission_mode(mode: PermissionMode, state: State<'_, AppState>) -> Result<(), String> {
    state
        .settings
        .set_permission_mode(mode)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_code_mode(on: bool, state: State<'_, AppState>) -> Result<(), String> {
    state.settings.set_code_mode(on).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn store(dir: &std::path::Path) -> SettingsStore {
        SettingsStore::load(dir.to_path_buf()).unwrap()
    }

    #[test]
    fn missing_file_gives_defaults() {
        let data = tempdir().unwrap();
        let s = store(data.path()).snapshot();
        assert_eq!(s.permission_mode, PermissionMode::Auto);
        assert!(s.code_mode);
        assert!(s.code_mode_sessions.is_empty());
    }

    #[test]
    fn choices_survive_a_reload() {
        let data = tempdir().unwrap();
        let st = store(data.path());
        st.set_permission_mode(PermissionMode::AcceptEdits).unwrap();
        st.set_code_mode(false).unwrap();
        st.record_code_mode_session("abc").unwrap();
        let s = store(data.path()).snapshot();
        assert_eq!(s.permission_mode, PermissionMode::AcceptEdits);
        assert!(!s.code_mode);
        assert_eq!(s.code_mode_sessions, vec!["abc".to_string()]);
        assert!(!data.path().join("settings.json.tmp").exists());
    }

    #[test]
    fn file_uses_camel_case_and_mode_names() {
        let data = tempdir().unwrap();
        store(data.path())
            .set_permission_mode(PermissionMode::Default)
            .unwrap();
        let v: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(data.path().join("settings.json")).unwrap())
                .unwrap();
        assert_eq!(v["version"], 1);
        assert_eq!(v["permissionMode"], "default");
        assert_eq!(v["codeMode"], true);
        assert!(v["codeModeSessions"].as_array().unwrap().is_empty());
    }

    #[test]
    fn corrupt_file_is_kept_as_bak_and_defaults_apply() {
        let data = tempdir().unwrap();
        fs::write(data.path().join("settings.json"), "{not json").unwrap();
        let s = store(data.path()).snapshot();
        assert_eq!(s, Settings::default());
        assert_eq!(
            fs::read_to_string(data.path().join("settings.json.bak")).unwrap(),
            "{not json"
        );
        assert!(!data.path().join("settings.json").exists());
    }

    #[test]
    fn unknown_permission_mode_counts_as_corrupt() {
        let data = tempdir().unwrap();
        fs::write(
            data.path().join("settings.json"),
            r#"{"version":1,"permissionMode":"bypassPermissions","codeMode":true,"codeModeSessions":[]}"#,
        )
        .unwrap();
        assert_eq!(store(data.path()).snapshot(), Settings::default());
        assert!(data.path().join("settings.json.bak").exists());
    }

    #[test]
    fn record_is_idempotent_and_forget_removes() {
        let data = tempdir().unwrap();
        let st = store(data.path());
        st.record_code_mode_session("a").unwrap();
        st.record_code_mode_session("b").unwrap();
        st.record_code_mode_session("a").unwrap();
        assert_eq!(st.snapshot().code_mode_sessions, vec!["b", "a"]);
        st.forget_code_mode_session("b").unwrap();
        st.forget_code_mode_session("missing").unwrap();
        assert_eq!(st.snapshot().code_mode_sessions, vec!["a"]);
    }

    #[test]
    fn sessions_are_capped_to_the_500_most_recent() {
        let data = tempdir().unwrap();
        let st = store(data.path());
        for i in 0..505 {
            st.record_code_mode_session(&format!("s{i}")).unwrap();
        }
        let ids = st.snapshot().code_mode_sessions;
        assert_eq!(ids.len(), 500);
        assert_eq!(ids.first().unwrap(), "s5");
        assert_eq!(ids.last().unwrap(), "s504");
    }
}
