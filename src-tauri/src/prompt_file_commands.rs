use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use tauri::ipc::{Channel, InvokeBody};
use tauri::{AppHandle, Manager, State};

use crate::commands::AppState;

use crate::panes::{PaneId, PaneRegistry};
use crate::prompt_files::{self, SavedFile, Staged, StoreError};

/// How much of a dropped or picked file is copied between two progress reports (SRS-FR-214).
const COPY_STEP: usize = 1024 * 1024;

fn root(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|d| d.join("prompt-files"))
        .map_err(|e| e.to_string())
}

/// Folders whose owning pane is open; an unknown owner counts as closed.
fn in_use_by(panes: &PaneRegistry, owners: &HashMap<String, String>) -> HashSet<String> {
    owners
        .iter()
        .filter(|(_, pane)| panes.session_of(&PaneId((*pane).clone())).is_some())
        .map(|(folder, _)| folder.clone())
        .collect()
}

pub(crate) fn in_use(state: &AppState) -> HashSet<String> {
    let panes = state.panes.lock().unwrap();
    in_use_by(&panes, &state.prompt_owners.lock().unwrap())
}

/// An empty owner would be recorded as unknown and its files cleared while the pane is open.
fn required_pane_id(raw: Option<&str>) -> Result<String, String> {
    match raw.map(percent_decode) {
        Some(id) if !id.is_empty() => Ok(id),
        _ => Err("bad_request".to_string()),
    }
}

fn record_owner(state: &AppState, folder: String, pane_id: String) {
    state.prompt_owners.lock().unwrap().insert(folder, pane_id);
}

enum Upload {
    Bytes(Staged),
    /// A step is being written outside the lock; `true` once cancelled meanwhile.
    Writing(bool),
    Copying(Arc<AtomicBool>),
    /// Stored in this folder; a cancel that arrives late still removes it.
    Done(PathBuf, Instant),
    /// Cancelled before it began; the begin that follows is refused.
    Cancelled(Instant),
}

/// How long a finished or cancelled id is remembered for a cancel or begin that arrives late.
const KEEP: Duration = Duration::from_secs(60);

fn remove_stored(file: &SavedFile) {
    if let Some(dir) = Path::new(&file.path).parent() {
        let _ = std::fs::remove_dir_all(dir);
    }
}

/// The attaches in progress, by the id the window gave each (SRS-FR-214).
#[derive(Default)]
pub struct Uploads(Mutex<HashMap<String, Upload>>);

impl Uploads {
    pub fn begin(&self, id: &str, staged: Staged) -> Result<(), StoreError> {
        self.prune_stale();
        let mut map = self.0.lock().unwrap();
        if matches!(map.get(id), Some(Upload::Cancelled(_))) {
            map.remove(id);
            drop(map);
            staged.discard();
            return Err(StoreError::Cancelled);
        }
        map.insert(id.to_string(), Upload::Bytes(staged));
        Ok(())
    }

    /// Takes the upload out so its file is written without holding the lock.
    fn take(&self, id: &str) -> Result<Staged, StoreError> {
        let mut map = self.0.lock().unwrap();
        match map.remove(id) {
            Some(Upload::Bytes(staged)) => {
                map.insert(id.to_string(), Upload::Writing(false));
                Ok(staged)
            }
            Some(other) => {
                map.insert(id.to_string(), other);
                Err(StoreError::Unknown)
            }
            None => Err(StoreError::Unknown),
        }
    }

    fn put_back<T>(&self, id: &str, staged: Staged, result: Result<T, StoreError>) -> Result<T, StoreError> {
        let mut map = self.0.lock().unwrap();
        let cancelled = matches!(map.remove(id), Some(Upload::Writing(true)));
        drop(map);
        if cancelled || result.is_err() {
            staged.discard();
            return if cancelled { Err(StoreError::Cancelled) } else { result };
        }
        self.0.lock().unwrap().insert(id.to_string(), Upload::Bytes(staged));
        result
    }

    pub fn append(&self, id: &str, bytes: &[u8]) -> Result<u64, StoreError> {
        let mut staged = self.take(id)?;
        let written = staged.append(bytes);
        self.put_back(id, staged, written)
    }

    pub fn finish(&self, id: &str) -> Result<SavedFile, StoreError> {
        let staged = self.take(id)?;
        let saved = staged.finish();
        let cancelled = matches!(self.0.lock().unwrap().remove(id), Some(Upload::Writing(true)));
        self.settle(id, saved, cancelled)
    }

    fn settle(&self, id: &str, saved: Result<SavedFile, StoreError>, cancelled: bool) -> Result<SavedFile, StoreError> {
        match saved {
            Ok(file) if cancelled => {
                remove_stored(&file);
                Err(StoreError::Cancelled)
            }
            Ok(file) => {
                let dir = Path::new(&file.path).parent().map(Path::to_path_buf).unwrap_or_default();
                self.0.lock().unwrap().insert(id.to_string(), Upload::Done(dir, Instant::now()));
                Ok(file)
            }
            Err(e) => Err(e),
        }
    }

    pub fn start_copy(&self, id: &str) -> Result<Arc<AtomicBool>, StoreError> {
        self.prune_stale();
        let mut map = self.0.lock().unwrap();
        if matches!(map.get(id), Some(Upload::Cancelled(_))) {
            map.remove(id);
            return Err(StoreError::Cancelled);
        }
        let flag = Arc::new(AtomicBool::new(false));
        map.insert(id.to_string(), Upload::Copying(flag.clone()));
        Ok(flag)
    }

    /// A copy cancelled after its last step still leaves nothing on disk.
    pub fn end_copy(&self, id: &str, saved: Result<SavedFile, StoreError>) -> Result<SavedFile, StoreError> {
        let cancelled = matches!(self.0.lock().unwrap().remove(id), Some(Upload::Copying(flag)) if flag.load(Ordering::SeqCst));
        self.settle(id, saved, cancelled)
    }

    pub fn cancel(&self, id: &str) {
        let mut map = self.0.lock().unwrap();
        match map.remove(id) {
            Some(Upload::Bytes(staged)) => {
                drop(map);
                staged.discard();
            }
            Some(Upload::Writing(_)) => {
                map.insert(id.to_string(), Upload::Writing(true));
            }
            Some(Upload::Copying(flag)) => {
                flag.store(true, Ordering::SeqCst);
                map.insert(id.to_string(), Upload::Copying(flag));
            }
            Some(Upload::Done(dir, _)) => {
                drop(map);
                let _ = std::fs::remove_dir_all(dir);
            }
            Some(Upload::Cancelled(_)) | None => {
                map.insert(id.to_string(), Upload::Cancelled(Instant::now()));
            }
        }
    }

    fn prune_stale(&self) {
        if let Some(cutoff) = Instant::now().checked_sub(KEEP) {
            self.prune_before(cutoff);
        }
    }

    fn prune_before(&self, cutoff: Instant) {
        self.0
            .lock()
            .unwrap()
            .retain(|_, upload| !matches!(upload, Upload::Done(_, at) | Upload::Cancelled(at) if *at < cutoff));
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptFilesSummary {
    count: usize,
    bytes: u64,
}

#[tauri::command]
pub async fn prompt_files_summary(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<PromptFilesSummary, String> {
    let root = root(&app)?;
    let busy = in_use(&state);
    tauri::async_runtime::spawn_blocking(move || {
        let found = prompt_files::clear_candidates(&root, prompt_files::now_ms(), &busy);
        PromptFilesSummary {
            count: found.len(),
            bytes: found.iter().map(|c| c.bytes).sum(),
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn clear_prompt_files(app: AppHandle, state: State<'_, AppState>) -> Result<u64, String> {
    let root = root(&app)?;
    let busy = in_use(&state);
    tauri::async_runtime::spawn_blocking(move || {
        prompt_files::clear(&root, prompt_files::now_ms(), &busy)
    })
    .await
    .map_err(|e| e.to_string())
}

/// Deletes Prompt Files older than 7 days at launch and then every hour (SRS-FR-253).
pub fn start_expiry(app: AppHandle) {
    const EVERY: Duration = Duration::from_millis(prompt_files::HOUR_MS as u64);
    std::thread::spawn(move || {
        loop {
            if let Ok(root) = root(&app) {
                let busy = in_use(&app.state::<AppState>());
                prompt_files::expire(&root, prompt_files::now_ms(), &busy);
            }
            std::thread::sleep(EVERY);
        }
    });
}

// The header carries encodeURIComponent output; invalid escapes pass through as typed.
fn percent_decode(text: &str) -> String {
    let raw = text.as_bytes();
    let hex = |at: usize| raw.get(at).and_then(|b| (*b as char).to_digit(16));
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%'
            && let (Some(hi), Some(lo)) = (hex(i + 1), hex(i + 2))
        {
            out.push((hi * 16 + lo) as u8);
            i += 3;
        } else {
            out.push(raw[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[tauri::command]
pub async fn begin_prompt_file(
    id: String,
    name: String,
    size: u64,
    pane_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
    uploads: State<'_, Uploads>,
) -> Result<(), String> {
    let pane_id = required_pane_id(Some(&pane_id))?;
    let root = root(&app)?;
    let staged = tauri::async_runtime::spawn_blocking(move || Staged::begin(&root, &name, size))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.code())?;
    record_owner(&state, staged.folder(), pane_id);
    uploads.begin(&id, staged).map_err(|e| e.code())
}

/// One step of a pasted file's bytes; returns the bytes stored so far.
#[tauri::command]
pub async fn append_prompt_file(request: tauri::ipc::Request<'_>, app: AppHandle) -> Result<u64, String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("bad_request".to_string());
    };
    let bytes = bytes.clone();
    let id = request
        .headers()
        .get("x-upload-id")
        .and_then(|v| v.to_str().ok())
        .map(percent_decode)
        .ok_or_else(|| "bad_request".to_string())?;
    tauri::async_runtime::spawn_blocking(move || app.state::<Uploads>().append(&id, &bytes))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.code())
}

#[tauri::command]
pub async fn finish_prompt_file(id: String, app: AppHandle) -> Result<SavedFile, String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<Uploads>().finish(&id))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.code())
}

#[derive(Clone, serde::Serialize)]
pub struct Progress {
    done: u64,
    total: u64,
}

#[tauri::command]
pub async fn copy_prompt_file(
    id: String,
    path: String,
    pane_id: String,
    on_progress: Channel<Progress>,
    app: AppHandle,
) -> Result<SavedFile, String> {
    let pane_id = required_pane_id(Some(&pane_id))?;
    let root = root(&app)?;
    let cancelled = app.state::<Uploads>().start_copy(&id).map_err(|e| e.code())?;
    let worker = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let source = Path::new(&path);
        let total = std::fs::metadata(source).map(|m| m.len()).unwrap_or(0);
        let mut staged = Staged::begin(&root, &prompt_files::name_of(source), 0)?;
        record_owner(&worker.state::<AppState>(), staged.folder(), pane_id);
        let copied = staged.copy_from(
            source,
            COPY_STEP,
            |done| {
                let _ = on_progress.send(Progress { done, total });
            },
            || cancelled.load(Ordering::SeqCst),
        );
        match copied {
            Ok(()) => staged.finish(),
            Err(e) => {
                staged.discard();
                Err(e)
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    app.state::<Uploads>().end_copy(&id, result).map_err(|e| e.code())
}

#[tauri::command]
pub fn cancel_prompt_file(id: String, uploads: State<'_, Uploads>) {
    uploads.cancel(&id);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prompt_files::Staged;
    use crate::panes::{SessionId, Spawner, Start, new_id};
    use crate::pty::{OutputSink, PaneProcess};
    use crate::workspace::{WorkspaceId, WorkspaceView};

    struct Proc;
    impl PaneProcess for Proc {
        fn write(&mut self, _: &[u8]) -> std::io::Result<()> {
            Ok(())
        }
        fn resize(&mut self, _: u16, _: u16) -> std::io::Result<()> {
            Ok(())
        }
        fn close(&mut self) {}
    }

    struct Sink;
    impl OutputSink for Sink {
        fn output(&self, _: Vec<u8>) {}
        fn exited(&self, _: Option<i32>) {}
    }

    struct Starts;
    impl Spawner for Starts {
        fn spawn(
            &self,
            _: &Path,
            _: &crate::panes::SessionId,
            _: bool,
            _: Box<dyn OutputSink>,
        ) -> Option<Box<dyn PaneProcess>> {
            Some(Box::new(Proc))
        }
    }

    fn open_pane(reg: &mut PaneRegistry) -> PaneId {
        let ws = WorkspaceView {
            id: WorkspaceId("/w".into()),
            name: "w".into(),
            path: PathBuf::from("/w"),
            missing: false,
        };
        let start = Start::New(SessionId(new_id()));
        reg.open(PaneId(new_id()), &ws, start, &Starts, Box::new(Sink))
            .unwrap()
            .pane_id
    }

    fn staged(dir: &Path) -> Staged {
        Staged::begin(dir, "a.txt", 2).unwrap()
    }

    #[test]
    fn bytes_go_in_by_id_and_finish_once() {
        let dir = tempfile::tempdir().unwrap();
        let uploads = Uploads::default();
        uploads.begin("u1", staged(dir.path())).unwrap();
        assert_eq!(uploads.append("u1", b"hi"), Ok(2));
        let saved = uploads.finish("u1").unwrap();
        assert_eq!(std::fs::read(&saved.path).unwrap(), b"hi");
        assert_eq!(uploads.finish("u1").err(), Some(StoreError::Unknown));
    }

    #[test]
    fn a_cancel_after_finish_removes_the_stored_file() {
        let dir = tempfile::tempdir().unwrap();
        let uploads = Uploads::default();
        uploads.begin("u1", staged(dir.path())).unwrap();
        uploads.append("u1", b"hi").unwrap();
        uploads.finish("u1").unwrap();
        uploads.cancel("u1");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_cancel_during_a_write_discards_the_upload() {
        let dir = tempfile::tempdir().unwrap();
        let uploads = Uploads::default();
        uploads.begin("u1", staged(dir.path())).unwrap();
        let mut taken = uploads.take("u1").unwrap();
        uploads.cancel("u1");
        let written = taken.append(b"h");
        assert_eq!(uploads.put_back("u1", taken, written), Err(StoreError::Cancelled));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        assert_eq!(uploads.append("u1", b"i"), Err(StoreError::Unknown));
    }

    #[test]
    fn a_copy_cancelled_as_it_ends_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let uploads = Uploads::default();
        uploads.start_copy("c1").unwrap();
        let mut copy = staged(dir.path());
        copy.append(b"hi").unwrap();
        let saved = copy.finish();
        uploads.cancel("c1");
        assert_eq!(uploads.end_copy("c1", saved).err(), Some(StoreError::Cancelled));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn old_marks_are_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let uploads = Uploads::default();
        uploads.cancel("gone");
        uploads.begin("u1", staged(dir.path())).unwrap();
        uploads.finish("u1").unwrap();
        uploads.prune_before(std::time::Instant::now() + std::time::Duration::from_secs(1));
        assert!(uploads.0.lock().unwrap().is_empty());
        assert!(uploads.start_copy("gone").is_ok());
    }

    #[test]
    fn an_unknown_id_is_refused() {
        let uploads = Uploads::default();
        assert_eq!(uploads.append("nope", b"x"), Err(StoreError::Unknown));
    }

    #[test]
    fn cancelling_staged_bytes_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let uploads = Uploads::default();
        uploads.begin("u1", staged(dir.path())).unwrap();
        uploads.append("u1", b"h").unwrap();
        uploads.cancel("u1");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        assert_eq!(uploads.append("u1", b"i"), Err(StoreError::Unknown));
    }

    #[test]
    fn a_failed_append_drops_the_upload() {
        let dir = tempfile::tempdir().unwrap();
        let uploads = Uploads::default();
        uploads.begin("u1", staged(dir.path())).unwrap();
        let big = vec![0u8; crate::prompt_files::MAX_BYTES as usize + 1];
        assert_eq!(uploads.append("u1", &big), Err(StoreError::TooLarge));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn cancelling_a_copy_raises_its_flag() {
        let uploads = Uploads::default();
        let flag = uploads.start_copy("c1").unwrap();
        uploads.cancel("c1");
        assert!(flag.load(std::sync::atomic::Ordering::SeqCst));
        assert_eq!(uploads.end_copy("c1", Err(StoreError::Cancelled)).err(), Some(StoreError::Cancelled));
        assert!(uploads.start_copy("c1").is_ok());
    }

    #[test]
    fn a_cancel_that_comes_first_stops_the_upload() {
        let dir = tempfile::tempdir().unwrap();
        let uploads = Uploads::default();
        uploads.cancel("c1");
        assert_eq!(uploads.start_copy("c1").err(), Some(StoreError::Cancelled));
        uploads.cancel("u1");
        assert_eq!(uploads.begin("u1", staged(dir.path())), Err(StoreError::Cancelled));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn in_use_keeps_folders_of_open_panes_only() {
        let mut reg = PaneRegistry::new();
        let open = open_pane(&mut reg);
        let closed = open_pane(&mut reg);
        reg.close(&closed);
        let owners = HashMap::from([
            ("1-0".to_string(), open.0.clone()),
            ("2-0".to_string(), closed.0.clone()),
            ("3-0".to_string(), "never-existed".to_string()),
        ]);
        assert_eq!(in_use_by(&reg, &owners), HashSet::from(["1-0".to_string()]));
    }

    #[test]
    fn a_missing_or_empty_pane_id_is_a_bad_request() {
        assert_eq!(required_pane_id(None), Err("bad_request".to_string()));
        assert_eq!(required_pane_id(Some("")), Err("bad_request".to_string()));
        assert_eq!(required_pane_id(Some("p%201")), Ok("p 1".to_string()));
    }

    #[test]
    fn decodes_what_encode_uri_component_produces() {
        assert_eq!(
            percent_decode("%E1%BA%A3nh%20ch%E1%BB%A5p.png"),
            "ảnh chụp.png"
        );
        assert_eq!(percent_decode("a%2Fb.png"), "a/b.png");
        assert_eq!(percent_decode("100%.png"), "100%.png");
        assert_eq!(percent_decode("%zz%4"), "%zz%4");
    }
}
