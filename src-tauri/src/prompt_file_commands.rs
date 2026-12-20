use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use tauri::ipc::InvokeBody;
use tauri::{AppHandle, Manager, State};

use crate::commands::AppState;

use crate::panes::{PaneId, PaneRegistry};
use crate::prompt_files::{self, SavedFile};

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

fn in_use(state: &AppState) -> HashSet<String> {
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

fn record_owner(state: &AppState, saved: &SavedFile, pane_id: String) {
    if let Some(folder) = prompt_files::folder_of(saved) {
        state.prompt_owners.lock().unwrap().insert(folder, pane_id);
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
pub async fn save_prompt_file(
    request: tauri::ipc::Request<'_>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SavedFile, String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("bad_request".to_string());
    };
    let name = request
        .headers()
        .get("x-file-name")
        .and_then(|v| v.to_str().ok())
        .map(percent_decode)
        .unwrap_or_default();
    let pane_id = required_pane_id(
        request
            .headers()
            .get("x-pane-id")
            .and_then(|v| v.to_str().ok()),
    )?;
    prompt_files::check_size(bytes.len() as u64).map_err(|e| e.code())?;
    let bytes = bytes.clone();
    let root = root(&app)?;
    let saved = tauri::async_runtime::spawn_blocking(move || {
        prompt_files::store_bytes(&root, &name, &bytes)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.code())?;
    record_owner(&state, &saved, pane_id);
    Ok(saved)
}

#[tauri::command]
pub async fn copy_prompt_file(
    path: String,
    pane_id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SavedFile, String> {
    let pane_id = required_pane_id(Some(&pane_id))?;
    let root = root(&app)?;
    let saved = tauri::async_runtime::spawn_blocking(move || {
        prompt_files::store_copy(&root, Path::new(&path))
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.code())?;
    record_owner(&state, &saved, pane_id);
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::*;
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
