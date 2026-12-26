use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;
use std::time::Duration;

use serde::Serialize;
use serde_json::{Value, json};
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Manager, State};

use crate::activity::{PaneActivity, StatusLineSink};
use crate::usage::UsageFeed;
use crate::chat_image::{ImageError, read_image};
use crate::commands::AppState;
use crate::hooks::{HookReply, HookServer, HookSink, hook_settings_value};
use crate::launcher::{AUTOUPDATER_ENV, login_shell_path_with, profile_env, session_env};
use crate::pane_chat::{PaneChat, reported_session, send_unreadable};
use crate::pane_input::{PaneInput, SystemClock};
use crate::prompt_gate::Refusal;
use crate::pane_status::{Keys, StatusOut, StatusTracker, exit_json, now_ms};
use crate::panel::PanelKey;
use crate::permission::{Answer, PermissionDesk};
use crate::panes::{OpenError, PaneId, SessionId, Spawner, Start, close_in_parallel, new_id, resume_id};
use crate::settings::{Settings, SettingsStore};
use crate::pty::{OutputSink, PaneProcess, ProcessKiller, PtySession, SpawnSpec};
use crate::session_book::{
    BookError, BookRun, Entry, Imported, NameError, conversation_exists, name_of_title, session_name,
};
use crate::shell::{Activity, ShellError, ShellProcess, ShellRegistry, ShellSpawner, spawn_shell};
use crate::status_line::user_status_line;
use crate::suggest::{self, CommandItem, FileList};
use crate::workspace::{DiskProbe, WorkspaceId, WorkspaceList, WorkspaceView};

/// Upper bound on waiting for panes to close when the app quits.
const EXIT_CLOSE_LIMIT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenedPane {
    pub pane_id: PaneId,
    pub session_id: SessionId,
    pub started: bool,
    pub name: String,
    /// Why the session was put in the book without being started.
    pub refused: Option<String>,
}

#[tauri::command]
pub async fn open_pane(
    workspace_id: String,
    name: String,
    cols: u16,
    rows: u16,
    resume_session_id: Option<String>,
    output: Channel<InvokeResponseBody>,
    app: AppHandle,
) -> Result<OpenedPane, String> {
    let resume = match resume_session_id {
        Some(raw) => Some(resume_id(&raw).map_err(|_| "invalid_session".to_string())?),
        None => None,
    };
    // Blocking work (waiting for the login-shell lookup, spawning) stays off
    // the main thread and the async workers.
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let wire = PaneWiring::new(&app, &state, cols, rows, output);
        open_session(&state, &WorkspaceId(workspace_id), &name, resume, &wire)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The sessions to show at launch, without those there is nothing to resume of (SRS-FR-084).
#[tauri::command]
pub async fn session_book(app: AppHandle) -> Result<Vec<Entry>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let profiles = &state.profiles;
        state.book.forget_unprompted(|e| {
            profiles.projects_dir(&e.profile).is_none_or(|projects| conversation_exists(&projects, &e.conversation))
        });
        state.book.entries()
    })
    .await
    .map_err(|e| e.to_string())
}

/// Takes over the panes an earlier version remembered; the id each has in the book, in order.
#[tauri::command]
pub fn import_sessions(panes: Vec<Imported>, state: State<'_, AppState>) -> Vec<Option<String>> {
    state.book.import(panes)
}

/// Gives a remembered session its pane without starting it, and says what keeps it from
/// being resumed, if anything.
#[tauri::command]
pub async fn hold_pane(pane_id: String, app: AppHandle) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        hold_session(&app.state::<AppState>(), &pane_id)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Continues the session of a pane that has no running process, in that pane (SRS-FR-194).
#[tauri::command]
pub async fn reopen_pane(
    pane_id: String,
    cols: u16,
    rows: u16,
    output: Channel<InvokeResponseBody>,
    app: AppHandle,
) -> Result<OpenedPane, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let wire = PaneWiring::new(&app, &state, cols, rows, output);
        reopen_session(&state, &pane_id, &wire)
    })
    .await
    .map_err(|e| e.to_string())?
}

// The pane commands below only enqueue work (see `QueuedProcess`), so they may
// run on the main thread, which also keeps keystrokes in order.

#[tauri::command]
pub fn pane_write(pane_id: String, data: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut panes = state.panes.lock().unwrap();
    panes
        .write(&PaneId(pane_id), data.as_bytes())
        .map_err(io_error)
}

/// Sends a prompt as the Composer does; rejects with a refusal code (SRS-FR-203, SRS-FR-204).
#[tauri::command]
pub async fn pane_send_prompt(pane_id: String, text: String, state: State<'_, AppState>) -> Result<(), String> {
    let input = pane_input(&state, pane_id)?;
    run_blocking(move || input.send_prompt(&text)).await
}

/// Interrupts a running turn; resolves with the text Claude Code put back, or null (SRS-FR-157, SRS-FR-205).
#[tauri::command]
pub async fn pane_interrupt(pane_id: String, state: State<'_, AppState>) -> Result<Option<String>, String> {
    let input = pane_input(&state, pane_id)?;
    run_blocking(move || input.interrupt()).await
}

/// One image of a tool result in the pane's transcript, as a data URL (SRS-FR-222).
#[tauri::command]
pub async fn chat_image(pane_id: String, tool_use_id: String, index: usize, state: State<'_, AppState>) -> Result<String, String> {
    let transcript = state.panes.lock().unwrap().transcript(&PaneId(pane_id));
    let Some(transcript) = transcript else {
        return Err(ImageError::NotFound.code().to_string());
    };
    tauri::async_runtime::spawn_blocking(move || read_image(&transcript, &tool_use_id, index))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.code().to_string())
}

/// Answers the pane's waiting hook request #n (SRS-FR-164, SRS-FR-165).
#[tauri::command]
pub async fn answer_request(pane_id: String, n: u64, answer: Value, state: State<'_, AppState>) -> Result<(), String> {
    let desk = state.panes.lock().unwrap().desk(&PaneId(pane_id));
    tauri::async_runtime::spawn_blocking(move || answer_on(desk.as_deref(), n, &answer))
        .await
        .map_err(|e| e.to_string())?
}

fn press_panel_on(input: Option<&PaneInput>, key: &str, seen: Option<String>) -> Result<(), String> {
    let input = input.ok_or("not_found")?;
    let key = PanelKey::parse(key, seen).ok_or("bad_key")?;
    input.press_panel(&key).map_err(wire_code)
}

/// Presses a key of the command panel on the pane's screen; rejects with a code (SRS-FR-221).
#[tauri::command]
pub async fn press_panel(pane_id: String, key: String, seen: Option<String>, state: State<'_, AppState>) -> Result<(), String> {
    let input = state.panes.lock().unwrap().input(&PaneId(pane_id));
    tauri::async_runtime::spawn_blocking(move || press_panel_on(input.as_deref(), &key, seen))
        .await
        .map_err(|e| e.to_string())?
}

fn pane_input(state: &AppState, pane_id: String) -> Result<Arc<PaneInput>, String> {
    let mut panes = state.panes.lock().unwrap();
    panes.input(&PaneId(pane_id)).ok_or_else(|| wire_code(Refusal::Ended))
}

async fn run_blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, Refusal> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| e.to_string())?
        .map_err(wire_code)
}

/// The name a refusal goes to the window by.
fn wire_code(refusal: impl serde::Serialize) -> String {
    serde_json::to_value(refusal).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
}

#[tauri::command]
pub fn pane_resize(
    pane_id: String,
    cols: u16,
    rows: u16,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut panes = state.panes.lock().unwrap();
    panes.resize(&PaneId(pane_id), cols, rows).map_err(io_error)
}

#[tauri::command]
pub fn close_pane(pane_id: String, state: State<'_, AppState>) {
    let processes = take_pane(&state, &PaneId(pane_id.clone()));
    for pid in processes.iter().filter_map(|p| p.pid()) {
        crate::diag_commands::check_survivor(pane_id.clone(), pid);
    }
    if !processes.is_empty() {
        std::thread::spawn(move || close_in_parallel(processes));
    }
}

/// The pane's processes, with the pane out of the registries and its session out of the book.
fn take_pane(state: &AppState, pane: &PaneId) -> Vec<Box<dyn PaneProcess>> {
    state.book.remove(&pane.0);
    // Taken under `panes`, so an `open_shell` for this pane has either registered its
    // shell already or will not find the pane.
    let mut panes = state.panes.lock().unwrap();
    let process = panes.take(pane);
    let shell = state.shells.lock().unwrap().take(pane);
    process
        .into_iter()
        .chain(shell.map(|s| s as Box<dyn PaneProcess>))
        .collect()
}

/// A reloaded page has lost the channels and ids of its panes, so their
/// sessions could never be used or closed again.
pub fn close_all_on_reload(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let processes = take_all_processes(&state);
    for pid in processes.iter().filter_map(|p| p.pid()) {
        crate::diag_commands::check_survivor("(reload)".into(), pid);
    }
    if !processes.is_empty() {
        std::thread::spawn(move || close_in_parallel(processes));
    }
}

pub fn close_all_on_exit(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let processes = take_all_processes(&state);
    if processes.is_empty() {
        return;
    }
    // A pane whose writer is stuck cannot close; do not hang the quit on it.
    let (done_tx, done_rx) = mpsc::channel();
    std::thread::spawn(move || {
        close_in_parallel(processes);
        let _ = done_tx.send(());
    });
    let _ = done_rx.recv_timeout(EXIT_CLOSE_LIMIT);
}

/// Every session and shell process, taken out of the registries under `panes`, like `take_pane`.
/// The sessions stay in the book, to be resumed at the next launch.
fn take_all_processes(state: &AppState) -> Vec<Box<dyn PaneProcess>> {
    let mut panes = state.panes.lock().unwrap();
    // Under `panes`, so a session being started has its run ended too.
    state.book.end_runs();
    let mut processes = panes.take_all();
    let shells = state.shells.lock().unwrap().take_all();
    drop(panes);
    processes.extend(shells.into_iter().map(|s| s as Box<dyn PaneProcess>));
    processes
}

#[tauri::command]
pub async fn open_shell(
    pane_id: String,
    cols: u16,
    rows: u16,
    output: Channel<InvokeResponseBody>,
    app: AppHandle,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        open_shell_blocking(&app, PaneId(pane_id), cols, rows, output)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn open_home_shell(
    cols: u16,
    rows: u16,
    output: Channel<InvokeResponseBody>,
    app: AppHandle,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        open_home_shell_blocking(&app, cols, rows, output)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn shell_write(
    pane_id: String,
    data: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut shells = state.shells.lock().unwrap();
    shells
        .write(&PaneId(pane_id), data.as_bytes())
        .map_err(io_error)
}

#[tauri::command]
pub fn shell_resize(
    pane_id: String,
    cols: u16,
    rows: u16,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let mut shells = state.shells.lock().unwrap();
    shells
        .resize(&PaneId(pane_id), cols, rows)
        .map_err(io_error)
}

fn workspace_folder(app: &AppHandle, pane: &PaneId) -> Result<PathBuf, String> {
    let state = app.state::<AppState>();
    let list = state.list.lock().unwrap();
    let panes = state.panes.lock().unwrap();
    let workspace = panes.workspace_of(pane).ok_or("not_found")?;
    let folder = list
        .entries(&DiskProbe)
        .into_iter()
        .find(|w| w.id == workspace && !w.missing)
        .ok_or("folder_missing")?
        .path;
    Ok(folder)
}

#[tauri::command]
pub async fn list_commands(pane_id: String, app: AppHandle) -> Result<Vec<CommandItem>, String> {
    let folder = workspace_folder(&app, &PaneId(pane_id))?;
    let home = app.path().home_dir().map_err(|_| "not_found")?;
    tauri::async_runtime::spawn_blocking(move || suggest::commands(&home, &folder))
        .await
        .map_err(|_| "not_found".to_string())
}

#[tauri::command]
pub async fn list_files(pane_id: String, app: AppHandle) -> Result<FileList, String> {
    let folder = workspace_folder(&app, &PaneId(pane_id))?;
    tauri::async_runtime::spawn_blocking(move || suggest::files(&folder))
        .await
        .map_err(|_| "not_found".to_string())
}

#[tauri::command]
pub fn shell_activity(pane_id: String, state: State<'_, AppState>) -> Result<Activity, String> {
    let shells = state.shells.lock().unwrap();
    shells.activity(&PaneId(pane_id)).map_err(io_error)
}

fn open_shell_blocking(
    app: &AppHandle,
    pane: PaneId,
    cols: u16,
    rows: u16,
    output: Channel<InvokeResponseBody>,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let spawner = shell_spawner(&state, cols, rows);
    let replaced = {
        // Holding `panes` keeps the pane from closing until its shell is registered.
        let list = state.list.lock().unwrap();
        let panes = state.panes.lock().unwrap();
        let workspace = panes.workspace_of(&pane).ok_or("not_found")?;
        let folder = list
            .entries(&DiskProbe)
            .into_iter()
            .find(|w| w.id == workspace && !w.missing)
            .ok_or("folder_missing")?
            .path;
        let mut shells = state.shells.lock().unwrap();
        shells
            .open(pane, &folder, &spawner, Box::new(ShellChannelSink(output)))
            .map_err(shell_error)?
    };
    if let Some(mut exited) = replaced {
        exited.close();
    }
    Ok(())
}

fn open_home_shell_blocking(
    app: &AppHandle,
    cols: u16,
    rows: u16,
    output: Channel<InvokeResponseBody>,
) -> Result<(), String> {
    let home = app.path().home_dir().map_err(|_| "not_found")?;
    let state = app.state::<AppState>();
    let spawner = shell_spawner(&state, cols, rows);
    open_home_shell_in(
        &state.shells,
        &home,
        &spawner,
        Box::new(ShellChannelSink(output)),
    )
}

fn shell_spawner(state: &AppState, cols: u16, rows: u16) -> PtyShellSpawner {
    PtyShellSpawner {
        env: session_env(&inherited_env(), &state.launch.get().path, None),
        cols,
        rows,
    }
}

fn open_home_shell_in(
    shells: &Mutex<ShellRegistry>,
    home: &Path,
    spawner: &dyn ShellSpawner,
    sink: Box<dyn OutputSink>,
) -> Result<(), String> {
    let replaced = shells
        .lock()
        .unwrap()
        .open(PaneId::home(), home, spawner, sink)
        .map_err(shell_error)?;
    if let Some(mut exited) = replaced {
        exited.close();
    }
    Ok(())
}

fn shell_error(e: ShellError) -> String {
    match e {
        ShellError::AlreadyOpen => "already_open",
        ShellError::ShellFailed => "shell_failed",
    }
    .to_string()
}

/// How a session's process is started and where its output goes.
trait Wiring {
    fn connect(&self, workspace: &WorkspaceView, run: &BookRun, profile: &RunProfile) -> (Box<dyn Spawner + '_>, Box<dyn OutputSink>);
}

/// The profile a session runs on: its config folder (None for the default) and its transcripts.
struct RunProfile {
    id: String,
    config_dir: Option<PathBuf>,
    projects: Option<PathBuf>,
}

/// Shares the owner's setup into an added profile before a session starts on it (SRS-FR-239).
fn run_profile(state: &AppState, id: &str) -> Result<RunProfile, String> {
    let config_dir = (id != crate::profiles::DEFAULT_PROFILE).then(|| state.profiles.config_dir(id)).flatten();
    if config_dir.is_some() {
        state.profiles.share(id).map_err(|why| {
            crate::diag::error("profiles", &format!("cannot share the owner's setup into {id}: {why}"));
            format!("profile_share_failed:{id}:{why}")
        })?;
    }
    Ok(RunProfile { id: id.to_string(), config_dir, projects: state.profiles.projects_dir(id) })
}

/// Copies a conversation's transcript into `to_profile` before it resumes there (SRS-FR-240).
fn carry_over(state: &AppState, from: Option<&Path>, to_profile: &str, conversation: &str) -> Result<(), String> {
    use crate::transcript_copy::{CopyError, copy_transcript};
    let (Some(from), Some(to)) = (from, state.profiles.projects_dir(to_profile)) else { return Ok(()) };
    match copy_transcript(from, &to, conversation) {
        Ok(()) | Err(CopyError::SourceMissing) => Ok(()),
        Err(CopyError::Exists) => Err(format!("copy_exists:{to_profile}")),
        Err(CopyError::Failed(why)) => {
            crate::diag::error("profiles", &format!("cannot copy a transcript into {to_profile}: {why}"));
            Err(format!("copy_failed:{to_profile}:{why}"))
        }
    }
}

/// The projects folder holding the newest copy of a conversation; the active profile wins a tie.
fn newest_holder(state: &AppState, active: &str, conversation: &str) -> Option<(String, PathBuf)> {
    state
        .profiles
        .projects_on_disk()
        .into_iter()
        .filter_map(|(id, projects)| {
            let file = crate::transcript_copy::find_transcript(&projects, conversation)?;
            let modified = file.metadata().and_then(|m| m.modified()).ok()?;
            Some(((modified, id == active), id, projects))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
        .map(|(_, id, projects)| (id, projects))
}

fn open_session(
    state: &AppState,
    workspace: &WorkspaceId,
    name: &str,
    resume: Option<SessionId>,
    wiring: &dyn Wiring,
) -> Result<OpenedPane, String> {
    let name = match &resume {
        Some(_) => name_of_title(name),
        None => session_name(name).map_err(name_error)?,
    };
    // Sharing and copying touch the disk, so they run before `list` is held.
    let active = state.profiles.active();
    let profile = run_profile(state, &active)?;
    if let Some(id) = &resume
        && let Some((holder, projects)) = newest_holder(state, &active, &id.0)
        && holder != active
    {
        carry_over(state, Some(&projects), &active, &id.0)?;
    }
    // Holding `list` keeps the workspace from being removed until the pane is registered.
    let list = state.list.lock().unwrap();
    let workspace = find_workspace(&list, workspace)
        .ok_or(OpenError::WorkspaceNotFound)
        .map_err(open_error)?;
    let pane = PaneId(new_id());
    let prompted = resume.is_some();
    let (session, start) = match resume {
        Some(id) => (id.clone(), Start::Resume(id)),
        None => {
            let id = SessionId(new_id());
            (id.clone(), Start::New(id))
        }
    };
    let mut panes = state.panes.lock().unwrap();
    // In the book before the process starts, so nothing the process reports is missed.
    let entry = Entry {
        id: pane.0.clone(),
        name: name.clone(),
        workspace: workspace.id.0.clone(),
        conversation: session.0.clone(),
        prompted,
        exited_at: None,
        profile: active,
    };
    state.book.add(entry).map_err(book_error)?;
    let run = BookRun::start(&state.book, &pane.0);
    let (spawner, inner) = wiring.connect(&workspace, &run, &profile);
    let sink = BookSink { run: run.clone(), inner };
    let result = panes.open(pane.clone(), &workspace, start, spawner.as_ref(), Box::new(sink));
    let (started, refused) = match result {
        Ok(opened) => {
            if !opened.started {
                state.book.remove(&pane.0);
            }
            (opened.started, None)
        }
        Err(OpenError::CodeModeOff) => {
            run.abandon();
            panes.hold(pane.clone(), workspace.id, session.clone());
            (false, Some(open_error(OpenError::CodeModeOff)))
        }
        Err(e) => {
            state.book.remove(&pane.0);
            return Err(open_error(e));
        }
    };
    Ok(OpenedPane {
        pane_id: pane,
        session_id: session,
        started,
        name,
        refused,
    })
}

fn hold_session(state: &AppState, pane: &str) -> Result<Option<String>, String> {
    let entry = state.book.get(pane).ok_or("not_found")?;
    let projects = state.profiles.projects_dir(&entry.profile);
    let projects = projects.as_deref();
    let list = state.list.lock().unwrap();
    let id = WorkspaceId(entry.workspace);
    let workspace = find_workspace(&list, &id);
    state.panes.lock().unwrap().hold(
        PaneId(pane.to_string()),
        id,
        SessionId(entry.conversation.clone()),
    );
    let conversation = SessionId(entry.conversation);
    let obstacle = restartable(workspace, projects, conversation, entry.prompted).err();
    Ok(obstacle.map(str::to_string))
}

fn reopen_session(
    state: &AppState,
    pane: &str,
    wiring: &dyn Wiring,
) -> Result<OpenedPane, String> {
    let entry = state.book.get(pane).ok_or("not_found")?;
    let own = state.profiles.projects_dir(&entry.profile);
    let active = state.profiles.active();
    let workspace_id = WorkspaceId(entry.workspace);
    let pane_id = PaneId(pane.to_string());
    let session_id = SessionId(entry.conversation);
    let known = find_workspace(&state.list.lock().unwrap(), &workspace_id);
    let (_, start) = restartable(known, own.as_deref(), session_id.clone(), entry.prompted)?;
    // Sharing and copying touch the disk, so they run before `list` is held.
    let profile = run_profile(state, &active)?;
    if entry.profile != active && matches!(start, Start::Resume(_)) {
        carry_over(state, own.as_deref(), &active, &session_id.0)?;
    }
    let list = state.list.lock().unwrap();
    let workspace = find_workspace(&list, &workspace_id).filter(|w| !w.missing).ok_or("folder_missing")?;
    let result = {
        let mut panes = state.panes.lock().unwrap();
        // A second request while the session runs must not take over the run of the first.
        if panes.is_running(&pane_id) {
            return Err(open_error(OpenError::AlreadyOpen(pane_id)));
        }
        let run = BookRun::start(&state.book, pane);
        let (spawner, inner) = wiring.connect(&workspace, &run, &profile);
        let sink = BookSink { run: run.clone(), inner };
        let result = panes.reopen(&pane_id, &workspace, start, spawner.as_ref(), Box::new(sink));
        if !matches!(result, Ok((true, _))) {
            run.abandon();
        }
        result
    };
    drop(list);
    let (started, replaced) = result.map_err(open_error)?;
    if let Some(mut ended) = replaced {
        ended.close();
    }
    if !started {
        return Err("start_failed".into());
    }
    if entry.profile != active {
        state.book.set_profile(pane, &active);
    }
    Ok(OpenedPane {
        pane_id,
        session_id,
        started,
        name: entry.name,
        refused: None,
    })
}

fn find_workspace(list: &WorkspaceList, id: &WorkspaceId) -> Option<WorkspaceView> {
    list.entries(&DiskProbe).into_iter().find(|w| w.id == *id)
}

/// Where and how to start a stopped session again, or what is missing (SRS-FR-196).
/// One that never had a prompt has no history to miss, so it starts as new.
fn restartable(
    workspace: Option<WorkspaceView>,
    projects: Option<&Path>,
    conversation: SessionId,
    prompted: bool,
) -> Result<(WorkspaceView, Start), &'static str> {
    let workspace = workspace.filter(|w| !w.missing).ok_or("folder_missing")?;
    if projects.is_none_or(|p| conversation_exists(p, &conversation.0)) {
        Ok((workspace, Start::Resume(conversation)))
    } else if prompted {
        Err("conversation_missing")
    } else {
        Ok((workspace, Start::New(conversation)))
    }
}

/// Writes an exit into the book before the UI hears of it.
struct BookSink {
    run: BookRun,
    inner: Box<dyn OutputSink>,
}

impl OutputSink for BookSink {
    fn output(&self, chunk: Vec<u8>) {
        self.inner.output(chunk);
    }

    fn exited(&self, code: Option<i32>) {
        self.run.exited(code, now_ms());
        self.inner.exited(code);
    }
}

/// Claude Code in a PTY, talking to the pane over its channel.
struct PaneWiring<'a> {
    app: &'a AppHandle,
    state: &'a AppState,
    launch: &'a Launch,
    cols: u16,
    rows: u16,
    output: Channel<InvokeResponseBody>,
}

impl<'a> PaneWiring<'a> {
    /// Blocks until the lookup of `claude` has finished.
    fn new(
        app: &'a AppHandle,
        state: &'a AppState,
        cols: u16,
        rows: u16,
        output: Channel<InvokeResponseBody>,
    ) -> Self {
        PaneWiring {
            app,
            state,
            launch: state.launch.get(),
            cols,
            rows,
            output,
        }
    }
}

impl Wiring for PaneWiring<'_> {
    fn connect(&self, workspace: &WorkspaceView, run: &BookRun, profile: &RunProfile) -> (Box<dyn Spawner + '_>, Box<dyn OutputSink>) {
        let tracker = Arc::new(StatusTracker::new(
            workspace.path.clone(),
            Box::new(ChannelStatus(self.output.clone())),
            (self.cols, self.rows),
            now_ms(),
        ));
        let spawner = PtySpawner {
            launch: self.launch,
            settings: self.state.settings.clone(),
            env: inherited_env(),
            cols: self.cols,
            rows: self.rows,
            tracker: tracker.clone(),
            hooks: self.state.hooks.clone(),
            session_out: Arc::new(ChannelStatus(self.output.clone())),
            projects_dir: profile.projects.clone(),
            config_dir: profile.config_dir.clone(),
            home: self.app.path().home_dir().ok(),
            book: run.clone(),
            usage: UsageFeed { board: self.state.usage.clone(), profile: profile.id.clone() },
        };
        let sink = ChannelSink {
            channel: self.output.clone(),
            tracker,
        };
        (Box::new(spawner), Box::new(sink))
    }
}

fn name_error(e: NameError) -> String {
    match e {
        NameError::Required => "name_required",
        NameError::TooLong => "name_too_long",
        NameError::Invalid => "name_invalid",
    }
    .to_string()
}

fn book_error(e: BookError) -> String {
    match e {
        BookError::Full => "session_limit",
        BookError::AlreadyThere => "already_open",
    }
    .to_string()
}

fn open_error(e: OpenError) -> String {
    match e {
        OpenError::WorkspaceMissing => "folder_missing",
        OpenError::WorkspaceNotFound => "not_found",
        OpenError::AlreadyOpen(_) => "already_open",
        OpenError::CodeModeOff => "code_mode_off",
        OpenError::PaneNotFound => "not_found",
    }
    .to_string()
}

fn io_error(e: io::Error) -> String {
    match e.kind() {
        io::ErrorKind::NotFound => "not_found".to_string(),
        io::ErrorKind::NotConnected => "not_started".to_string(),
        _ => e.to_string(),
    }
}

/// Where `claude` lives and the PATH sessions get, resolved once in the
/// background because the login shell can take up to 3 s.
pub struct LaunchLookup {
    resolved: OnceLock<Launch>,
    pending: Mutex<Option<JoinHandle<Launch>>>,
}

pub struct Launch {
    pub claude: Option<PathBuf>,
    pub path: String,
}

impl LaunchLookup {
    pub fn start() -> Self {
        LaunchLookup {
            resolved: OnceLock::new(),
            pending: Mutex::new(Some(std::thread::spawn(resolve_launch))),
        }
    }

    /// Blocks until the lookup has finished.
    pub fn get(&self) -> &Launch {
        self.resolved.get_or_init(|| {
            let handle = self.pending.lock().unwrap().take();
            handle
                .and_then(|h| h.join().ok())
                .unwrap_or_else(|| launch_for(env_path()))
        })
    }
}

fn resolve_launch() -> Launch {
    launch_for(login_shell_path_with(user_shell().as_deref(), &env_path()))
}

fn launch_for(path: String) -> Launch {
    // USERPROFILE on Windows, where HOME is usually unset.
    let home = std::env::home_dir();
    Launch {
        claude: crate::claude_version::choose(home.as_deref(), &path),
        path,
    }
}

fn env_path() -> String {
    std::env::var("PATH").unwrap_or_default()
}

/// `$SHELL` is unset when the app is started from Finder; the passwd entry is not.
fn user_shell() -> Option<String> {
    std::env::var("SHELL")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(passwd_shell)
}

#[cfg(unix)]
fn passwd_shell() -> Option<String> {
    use std::ffi::CStr;
    let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
    let mut buf = vec![0 as libc::c_char; 16 * 1024];
    let mut found: *mut libc::passwd = std::ptr::null_mut();
    let rc = unsafe {
        libc::getpwuid_r(
            libc::getuid(),
            &mut entry,
            buf.as_mut_ptr(),
            buf.len(),
            &mut found,
        )
    };
    if rc != 0 || found.is_null() || entry.pw_shell.is_null() {
        return None;
    }
    let shell = unsafe { CStr::from_ptr(entry.pw_shell) }
        .to_string_lossy()
        .into_owned();
    (!shell.is_empty()).then_some(shell)
}

#[cfg(not(unix))]
fn passwd_shell() -> Option<String> {
    None
}

/// The app's own environment as UTF-8 pairs; `session_env` filters it per session.
fn inherited_env() -> Vec<(String, String)> {
    std::env::vars_os()
        .filter_map(|(k, v)| Some((k.into_string().ok()?, v.into_string().ok()?)))
        .collect()
}

const CODE_MODE_ENV: &str = "CLAUDE_CODE_EXPERIMENTAL_CODE_MODE";

/// Claude Code will not resume a Code Mode session while Code Mode is off (SRS-FR-182).
fn resume_guard(settings: &Settings, session_id: &str, resume: bool) -> Result<(), OpenError> {
    let ran_with_code_mode = settings.code_mode_sessions.iter().any(|s| s == session_id);
    if resume && !settings.code_mode && ran_with_code_mode {
        return Err(OpenError::CodeModeOff);
    }
    Ok(())
}

/// Every Claude Code argument the app chooses for a session; `hooks_json` is merged, not replaced.
fn session_args(
    settings: &Settings,
    hooks_json: Option<Value>,
    session_id: &str,
    resume: bool,
) -> Vec<String> {
    // In the inline settings, not the process env: `--settings` outranks the user's own `env`.
    let mut inline = hooks_json.unwrap_or_else(|| json!({}));
    inline["env"] = json!({ CODE_MODE_ENV: if settings.code_mode { "1" } else { "0" }, AUTOUPDATER_ENV: "1" });
    vec![
        "--permission-mode".into(),
        settings.permission_mode.as_arg().into(),
        "--settings".into(),
        inline.to_string(),
        if resume { "--resume" } else { "--session-id" }.into(),
        session_id.into(),
    ]
}

struct PtySpawner<'a> {
    launch: &'a Launch,
    env: Vec<(String, String)>,
    cols: u16,
    rows: u16,
    tracker: Arc<StatusTracker>,
    settings: Arc<SettingsStore>,
    /// None when the listener could not start: spawn without hooks (D2, D5).
    hooks: Option<Arc<HookServer>>,
    session_out: Arc<dyn StatusOut>,
    /// None: the pane has no Chat feed.
    projects_dir: Option<PathBuf>,
    /// The added profile's folder the session runs on; None for the default profile.
    config_dir: Option<PathBuf>,
    /// Where the user's own status line is looked up last; None skips that file.
    home: Option<PathBuf>,
    book: BookRun,
    usage: UsageFeed,
}

impl PtySpawner<'_> {
    /// The session's environment on its profile (SRS-FR-237).
    fn process_env(&self, status_line: Option<&str>) -> Vec<(String, String)> {
        profile_env(session_env(&self.env, &self.launch.path, status_line), self.config_dir.as_deref())
    }
}

impl Spawner for PtySpawner<'_> {
    fn preflight(&self, session_id: &SessionId, resume: bool) -> Result<(), OpenError> {
        resume_guard(&self.settings.snapshot(), &session_id.0, resume)
    }

    fn spawn(
        &self,
        cwd: &Path,
        session_id: &SessionId,
        resume: bool,
        sink: Box<dyn OutputSink>,
    ) -> Option<Box<dyn PaneProcess>> {
        let program = self.launch.claude.clone()?;
        let settings = self.settings.snapshot();
        resume_guard(&settings, &session_id.0, resume).ok()?;
        let mut hooks_json = None;
        let mut follower = SessionFollower::new(session_id.0.clone(), self.session_out.clone());
        if settings.code_mode {
            follower = follower.recording_code_mode(self.settings.clone());
        }
        let follower = Arc::new(follower);
        let chat = self.projects_dir.as_ref().map(|projects| {
            Arc::new(PaneChat::new(
                projects,
                cwd,
                &session_id.0,
                self.session_out.clone(),
                self.tracker.clone(),
            ))
        });
        let user_line = self
            .hooks
            .as_ref()
            .and_then(|_| user_status_line(cwd, self.home.as_deref()));
        // Registered before the spawn so the first hook cannot miss its sink.
        let hook = self.hooks.as_ref().map(|server| {
            let activity = Arc::new(PaneActivity::new(cwd, self.session_out.clone()));
            let token = uuid::Uuid::new_v4().to_string();
            let desk = Arc::new(PermissionDesk::new(cwd, self.session_out.clone()));
            self.tracker.watch_desk(desk.clone());
            let sink = PaneHooks {
                tracker: self.tracker.clone(),
                follower: follower.clone(),
                chat: chat.clone(),
                activity: activity.clone(),
                book: self.book.clone(),
                counting: Mutex::new(()),
                desk,
            };
            server.register(&token, Arc::new(sink));
            let status_token = uuid::Uuid::new_v4().to_string();
            server.register(&status_token, Arc::new(StatusLineSink::new(activity, self.usage.clone())));
            hooks_json = Some(hook_settings_value(
                &server.url_for(&token),
                &server.url_for(&status_token),
                user_line.as_ref(),
            ));
            (server.clone(), [token, status_token])
        });
        let args = session_args(&settings, hooks_json, &session_id.0, resume);
        let spec = SpawnSpec {
            program,
            args,
            cwd: cwd.to_path_buf(),
            env: self.process_env(user_line.as_ref().map(|l| l.command.as_str())),
            cols: self.cols,
            rows: self.rows,
        };
        match PtySession::spawn(spec, sink) {
            Ok(session) => {
                let killer = session.killer();
                let process = QueuedProcess::new(Box::new(session), Some(killer));
                if !crate::trust_accept::folder_declares(cwd) {
                    self.tracker.watch_trust(Box::new(process.keys()), now_ms());
                }
                record_session(&self.settings, &session_id.0, settings.code_mode);
                match &chat {
                    Some(chat) => chat.start(),
                    None => send_unreadable(self.session_out.as_ref()),
                }
                if let Some(desk) = self.tracker.desk() {
                    desk.send_current();
                }
                Some(Box::new(TrackedProcess::new(
                    process,
                    self.tracker.clone(),
                    follower,
                    hook,
                    chat,
                )))
            }
            Err(e) => {
                crate::diag::error("pane", &format!("claude could not be started: {e}"));
                if let Some((server, tokens)) = hook {
                    tokens.iter().for_each(|t| server.unregister(t));
                }
                None
            }
        }
    }
}

/// The user's login shell, so rc files and the prompt are their own; PowerShell on Windows.
struct PtyShellSpawner {
    env: Vec<(String, String)>,
    cols: u16,
    rows: u16,
}

impl ShellSpawner for PtyShellSpawner {
    fn spawn(&self, cwd: &Path, sink: Box<dyn OutputSink>) -> Option<Box<dyn ShellProcess>> {
        #[cfg(unix)]
        let (program, flag) = (user_shell().unwrap_or_else(|| "/bin/sh".into()), "-l");
        #[cfg(windows)]
        let (program, flag) = ("powershell.exe".to_string(), "-NoLogo");
        let spec = SpawnSpec {
            program: program.into(),
            args: vec![flag.into()],
            cwd: cwd.to_path_buf(),
            env: self.env.clone(),
            cols: self.cols,
            rows: self.rows,
        };
        match spawn_shell(spec, sink) {
            Ok(shell) => Some(Box::new(shell)),
            Err(e) => {
                crate::diag::error("shell", &format!("shell could not be started: {e}"));
                None
            }
        }
    }
}

/// Output as raw bytes, then `{"exited": code}` as the last message; a shell has no status.
struct ShellChannelSink(Channel<InvokeResponseBody>);

impl OutputSink for ShellChannelSink {
    fn output(&self, chunk: Vec<u8>) {
        let _ = self.0.send(InvokeResponseBody::Raw(chunk));
    }

    fn exited(&self, code: Option<i32>) {
        let _ = self.0.send(InvokeResponseBody::Json(exit_json(code)));
    }
}

/// Output as raw bytes, which the tracker also reads for dialogs; the exit goes through the
/// tracker, which sends the final status and then `{"exited": code}` as the last message on
/// the same channel, so it can neither be missed nor overtake output.
struct ChannelSink {
    channel: Channel<InvokeResponseBody>,
    tracker: Arc<StatusTracker>,
}

impl OutputSink for ChannelSink {
    fn output(&self, chunk: Vec<u8>) {
        let look_again = self.tracker.output(&chunk, now_ms());
        let _ = self.channel.send(InvokeResponseBody::Raw(chunk));
        if let Some(ms) = look_again {
            let tracker = self.tracker.clone();
            // Without the thread the next output ends the wait.
            let _ = std::thread::Builder::new()
                .name("look-again".into())
                .spawn(move || {
                    let mut wait = Some(ms);
                    while let Some(ms) = wait {
                        std::thread::sleep(Duration::from_millis(ms + 20));
                        wait = tracker.look_again(now_ms());
                    }
                });
        }
    }

    fn exited(&self, code: Option<i32>) {
        self.tracker.exited(code, now_ms());
    }
}

/// Status and exit messages share the pane's channel with its output (D6).
struct ChannelStatus(Channel<InvokeResponseBody>);

impl StatusOut for ChannelStatus {
    fn send_json(&self, json: String) {
        let _ = self.0.send(InvokeResponseBody::Json(json));
    }
}

/// The pane's hook sink. The activity sees the event first: it counts the background tasks
/// that a finished turn's state depends on.
struct PaneHooks {
    tracker: Arc<StatusTracker>,
    follower: Arc<SessionFollower>,
    chat: Option<Arc<PaneChat>>,
    activity: Arc<PaneActivity>,
    book: BookRun,
    /// Held over both readers: a subagent's hooks come on another connection, and an older
    /// count must not reach the tracker last.
    counting: Mutex<()>,
    desk: Arc<PermissionDesk>,
}

impl HookSink for PaneHooks {
    fn hook(&self, event: serde_json::Value) -> HookReply {
        // Opened before the tracker looks, so a dialog already on the screen counts as seen.
        let held = match event["hook_event_name"].as_str().unwrap_or_default() {
            "PermissionRequest" => self.desk.open(&event, now_ms()),
            name if CALL_HOOKS.contains(&name) => {
                self.desk.call_ended(&event);
                None
            }
            name if WITHDRAWING_HOOKS.contains(&name) => {
                self.desk.withdraw();
                None
            }
            _ => None,
        };
        {
            let _counting = self.counting.lock().unwrap();
            let background = self.activity.hook(&event);
            self.tracker.hook(&event, background, now_ms());
        }
        self.follower.follow(&event);
        self.book.hook(&event);
        if let Some(chat) = &self.chat {
            chat.follow(&event);
        }
        held.map_or(HookReply::Done, HookReply::Wait)
    }
}

/// Tool hooks that follow a request answered in Term; only its own call's withdraw it (SRS-FR-223).
const CALL_HOOKS: [&str; 3] = ["PostToolUse", "PostToolUseFailure", "PermissionDenied"];

/// Hooks that end the turn or the session withdraw any request (SRS-FR-223).
const WITHDRAWING_HOOKS: [&str; 4] = [
    "UserPromptSubmit",
    "Stop",
    "StopFailure",
    "SessionEnd",
];

/// The held hook writes the answer within a poll and its write timeout; one second more
/// so a write still allowed to finish is not reported as lost.
const ANSWER_WRITE_LIMIT: Duration = Duration::from_millis(
    (crate::hooks::CLOSE_POLL.as_millis() + crate::hooks::REQUEST_DEADLINE.as_millis()) as u64 + 1000,
);

fn answer_on(desk: Option<&PermissionDesk>, n: u64, answer: &Value) -> Result<(), String> {
    let desk = desk.ok_or("not_found")?;
    let answer = Answer::parse(answer).ok_or("bad_answer")?;
    let written = desk.answer(n, answer).map_err(|_| "request_changed")?;
    match written.recv_timeout(ANSWER_WRITE_LIMIT) {
        Ok(true) => Ok(()),
        _ => Err("request_changed".into()),
    }
}

/// A failed write must not fail a session, so it is only logged.
fn record_session(store: &SettingsStore, id: &str, code_mode: bool) {
    let result = if code_mode {
        store.record_code_mode_session(id)
    } else if store.snapshot().code_mode_sessions.iter().any(|s| s == id) {
        store.forget_code_mode_session(id)
    } else {
        Ok(())
    };
    if let Err(e) = result {
        crate::diag::warn("pane", &format!("Code Mode session not recorded: {e}"));
    }
}

/// The session a pane's Claude Code is in: `/clear` moves it to a new one, and the
/// pane must remember and resume that one, not the session it was opened with
/// (SRS-FR-084). The UI learns of a move from `{"session": id}`.
struct SessionFollower {
    current: Mutex<String>,
    out: Arc<dyn StatusOut>,
    /// Set when the pane runs with Code Mode on, so a `/clear` session is remembered too (SRS-FR-182).
    code_mode: Option<Arc<SettingsStore>>,
}

impl SessionFollower {
    fn new(session_id: String, out: Arc<dyn StatusOut>) -> Self {
        SessionFollower {
            current: Mutex::new(session_id),
            out,
            code_mode: None,
        }
    }

    fn recording_code_mode(mut self, store: Arc<SettingsStore>) -> Self {
        self.code_mode = Some(store);
        self
    }

    fn follow(&self, event: &serde_json::Value) {
        let Some(id) = reported_session(event) else {
            return;
        };
        let mut current = self.current.lock().unwrap();
        if *current != id {
            *current = id.to_string();
            self.out
                .send_json(serde_json::json!({ "session": id }).to_string());
            if let Some(store) = &self.code_mode {
                record_session(store, id, true);
            }
        }
    }

    fn current(&self) -> String {
        self.current.lock().unwrap().clone()
    }
}

/// A pane process that tells its tracker about its size and a close by the user, and
/// drops its hook and status line tokens and stops its Chat feed when it closes.
struct TrackedProcess {
    inner: QueuedProcess,
    tracker: Arc<StatusTracker>,
    /// Same follower as the pane's hook sink; it tells the registry the live session.
    follower: Arc<SessionFollower>,
    /// None when the pane was spawned without a listener.
    hook: Option<(Arc<HookServer>, [String; 2])>,
    chat: Option<Arc<PaneChat>>,
    input: Arc<PaneInput>,
}

impl TrackedProcess {
    fn new(
        inner: QueuedProcess,
        tracker: Arc<StatusTracker>,
        follower: Arc<SessionFollower>,
        hook: Option<(Arc<HookServer>, [String; 2])>,
        chat: Option<Arc<PaneChat>>,
    ) -> Self {
        let input = Arc::new(PaneInput::new(tracker.clone(), Box::new(inner.keys()), Box::new(SystemClock)));
        TrackedProcess { inner, tracker, follower, hook, chat, input }
    }

    fn release(&self) {
        if let Some((server, tokens)) = &self.hook {
            tokens.iter().for_each(|t| server.unregister(t));
        }
        if let Some(chat) = &self.chat {
            chat.stop();
        }
    }
}

impl PaneProcess for TrackedProcess {
    fn write(&mut self, data: &[u8]) -> io::Result<()> {
        if data == b"\x1b" {
            self.tracker.esc_typed(now_ms());
        }
        self.tracker.keys_typed(data, now_ms());
        self.inner.write(data)
    }

    fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()> {
        self.tracker.resize(cols, rows);
        self.inner.resize(cols, rows)
    }

    fn close(&mut self) {
        self.tracker.close_by_user();
        self.release();
        self.inner.close();
    }

    fn pid(&self) -> Option<u32> {
        self.inner.pid()
    }

    fn session(&self) -> Option<String> {
        Some(self.follower.current())
    }

    fn input(&self) -> Option<Arc<PaneInput>> {
        Some(self.input.clone())
    }

    fn transcript(&self) -> Option<PathBuf> {
        self.chat.as_ref().map(|chat| chat.path())
    }

    fn desk(&self) -> Option<Arc<PermissionDesk>> {
        self.tracker.desk()
    }
}

impl Drop for TrackedProcess {
    fn drop(&mut self) {
        self.release();
    }
}

enum Op {
    Write(Vec<u8>),
    Resize(u16, u16),
}

/// Runs a process's writes and resizes on its own thread, in order, so a child
/// that stops reading input blocks only that thread and never the caller.
pub struct QueuedProcess {
    /// Shared with the keys of the pane's input; taking it out on close ends the worker.
    ops: Arc<Mutex<Option<Sender<Op>>>>,
    worker: Option<JoinHandle<()>>,
    /// Ends the processes even while the worker is stuck in a write.
    killer: Option<ProcessKiller>,
    closing: Arc<AtomicBool>,
}

impl QueuedProcess {
    pub fn new(mut process: Box<dyn PaneProcess>, killer: Option<ProcessKiller>) -> Self {
        let (ops, rx) = mpsc::channel();
        let closing = Arc::new(AtomicBool::new(false));
        let skip = closing.clone();
        let worker = std::thread::spawn(move || {
            let mut logged = false;
            for op in rx {
                if skip.load(Ordering::SeqCst) {
                    continue;
                }
                let result = match op {
                    Op::Write(data) => process.write(&data),
                    Op::Resize(cols, rows) => process.resize(cols, rows),
                };
                if let Err(e) = result
                    && !logged
                {
                    crate::diag::error("pane", &format!("pane input failed: {e}"));
                    logged = true;
                }
            }
            process.close();
        });
        QueuedProcess {
            ops: Arc::new(Mutex::new(Some(ops))),
            worker: Some(worker),
            killer,
            closing,
        }
    }

    /// The process's queue for keys written from other threads.
    fn keys(&self) -> QueuedKeys {
        QueuedKeys(self.ops.clone())
    }

    fn send(&self, op: Op) -> io::Result<()> {
        send_op(&self.ops, op)
    }
}

fn send_op(ops: &Mutex<Option<Sender<Op>>>, op: Op) -> io::Result<()> {
    ops.lock()
        .unwrap()
        .as_ref()
        .and_then(|ops| ops.send(op).ok())
        .ok_or_else(|| io::Error::new(io::ErrorKind::BrokenPipe, "pane is closed"))
}

struct QueuedKeys(Arc<Mutex<Option<Sender<Op>>>>);

impl Keys for QueuedKeys {
    fn write(&self, bytes: &[u8]) -> io::Result<()> {
        send_op(&self.0, Op::Write(bytes.to_vec()))
    }
}

impl PaneProcess for QueuedProcess {
    fn write(&mut self, data: &[u8]) -> io::Result<()> {
        self.send(Op::Write(data.to_vec()))
    }

    fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()> {
        self.send(Op::Resize(cols, rows))
    }

    /// Ends the processes, drops queued work and waits for the worker.
    fn close(&mut self) {
        self.closing.store(true, Ordering::SeqCst);
        if let Some(killer) = &self.killer {
            killer.end();
        }
        self.ops.lock().unwrap().take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }

    fn pid(&self) -> Option<u32> {
        self.killer.as_ref().and_then(ProcessKiller::pid)
    }
}

impl Drop for QueuedProcess {
    fn drop(&mut self) {
        self.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::PermissionMode;
    use std::time::Instant;

    #[derive(Debug, PartialEq)]
    enum Call {
        Write(Vec<u8>),
        Resize(u16, u16),
        Close,
    }

    struct Recorder(Arc<Mutex<Vec<Call>>>);

    impl PaneProcess for Recorder {
        fn write(&mut self, data: &[u8]) -> io::Result<()> {
            self.0.lock().unwrap().push(Call::Write(data.to_vec()));
            Ok(())
        }
        fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()> {
            self.0.lock().unwrap().push(Call::Resize(cols, rows));
            Ok(())
        }
        fn close(&mut self) {
            self.0.lock().unwrap().push(Call::Close);
        }
    }

    #[test]
    fn queued_process_keeps_order_and_closes_the_process() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let mut queued = QueuedProcess::new(Box::new(Recorder(calls.clone())), None);

        queued.write(b"a").unwrap();
        queued.resize(100, 30).unwrap();
        queued.write(b"b").unwrap();
        let end = Instant::now() + Duration::from_secs(3);
        while calls.lock().unwrap().len() < 3 && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(1));
        }
        queued.close();

        assert_eq!(
            *calls.lock().unwrap(),
            [
                Call::Write(b"a".to_vec()),
                Call::Resize(100, 30),
                Call::Write(b"b".to_vec()),
                Call::Close
            ]
        );
        assert_eq!(
            queued.write(b"c").unwrap_err().kind(),
            io::ErrorKind::BrokenPipe
        );
        queued.close();
        assert_eq!(calls.lock().unwrap().len(), 4);
    }

    struct ExitSink(Arc<Mutex<Vec<u8>>>, Mutex<Sender<Option<i32>>>);

    impl OutputSink for ExitSink {
        fn output(&self, chunk: Vec<u8>) {
            self.0.lock().unwrap().extend(chunk);
        }
        fn exited(&self, code: Option<i32>) {
            let _ = self.1.lock().unwrap().send(code);
        }
    }

    #[derive(Clone, Default)]
    struct Outbox(Arc<Mutex<Vec<String>>>);

    impl StatusOut for Outbox {
        fn send_json(&self, json: String) {
            self.0.lock().unwrap().push(json);
        }
    }

    #[test]
    fn follower_moves_to_the_session_claude_code_reports() {
        let out = Outbox::default();
        let follower = SessionFollower::new("s1".into(), Arc::new(out.clone()));
        follower.follow(&json!({"hook_event_name": "SessionStart", "session_id": "s1"}));
        assert_eq!(follower.current(), "s1");
        assert!(out.0.lock().unwrap().is_empty(), "the opened session is not news");

        // `/clear` ends s1 and starts s2; the late SessionEnd of s1 must not move it back.
        follower.follow(&json!({"hook_event_name": "SessionStart", "session_id": "s2", "source": "clear"}));
        follower.follow(&json!({"hook_event_name": "SessionEnd", "session_id": "s1"}));
        follower.follow(&json!({"hook_event_name": "UserPromptSubmit", "session_id": "s2"}));
        follower.follow(&json!({"hook_event_name": "Stop"}));
        assert_eq!(follower.current(), "s2");
        let sent: Vec<Value> = out.0.lock().unwrap().iter().map(|j| serde_json::from_str(j).unwrap()).collect();
        assert_eq!(sent, vec![json!({"session": "s2"})]);
    }

    #[test]
    fn follower_records_the_new_session_only_when_it_was_asked_to() {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(SettingsStore::load(dir.path().to_path_buf()).unwrap());
        let moved = json!({"hook_event_name": "SessionStart", "session_id": "s2", "source": "clear"});

        let plain = SessionFollower::new("s1".into(), Arc::new(Outbox::default()));
        plain.follow(&moved);
        assert!(store.snapshot().code_mode_sessions.is_empty());

        let on = SessionFollower::new("s1".into(), Arc::new(Outbox::default()))
            .recording_code_mode(store.clone());
        on.follow(&moved);
        on.follow(&moved);
        assert_eq!(store.snapshot().code_mode_sessions, ["s2"]);
    }

    #[cfg(unix)]
    #[test]
    fn pty_spawner_leaves_settings_alone_when_forgetting_an_unknown_session() {
        let bin = tempfile::tempdir().unwrap();
        let cwd = tempfile::tempdir().unwrap();
        let launch = fake_claude(bin.path(), "printf ready", 0);
        let dir = tempfile::tempdir().unwrap();
        let mut spawner = spawner(&launch, inherited_env(), tracker(&Outbox::default()), None);
        spawner.settings = Arc::new(SettingsStore::load(dir.path().to_path_buf()).unwrap());
        spawner.settings.set_code_mode(false).unwrap();
        let file = dir.path().join("settings.json");
        std::fs::remove_file(&file).unwrap();
        let (tx, _rx) = mpsc::channel();
        let sink = ExitSink(Arc::new(Mutex::new(Vec::new())), Mutex::new(tx));

        let mut process = spawner
            .spawn(cwd.path(), &SessionId("new".into()), false, Box::new(sink))
            .expect("spawned");
        process.close();

        assert!(!file.exists(), "settings.json was rewritten");
    }

    fn settings(mode: PermissionMode, code_mode: bool, sessions: &[&str]) -> Settings {
        Settings {
            permission_mode: mode,
            code_mode,
            code_mode_sessions: sessions.iter().map(|s| s.to_string()).collect(),
            ..Settings::default()
        }
    }

    fn args_settings(args: &[String]) -> Value {
        let at = args.iter().position(|a| a == "--settings").expect("--settings");
        serde_json::from_str(&args[at + 1]).unwrap()
    }

    #[test]
    fn session_args_passes_each_permission_mode() {
        for (mode, arg) in [
            (PermissionMode::Default, "default"),
            (PermissionMode::AcceptEdits, "acceptEdits"),
            (PermissionMode::Auto, "auto"),
        ] {
            let args = session_args(&settings(mode, true, &[]), None, "sid", false);
            assert_eq!(&args[..2], ["--permission-mode", arg]);
            assert_eq!(&args[4..], ["--session-id", "sid"]);
        }
    }

    #[test]
    fn session_args_merges_code_mode_env_into_the_hook_json() {
        for (on, value) in [(true, "1"), (false, "0")] {
            let hooks = json!({"hooks": {"Stop": []}, "statusLine": {"type": "command"}});
            let args =
                session_args(&settings(PermissionMode::Auto, on, &[]), Some(hooks), "sid", false);
            assert_eq!(
                args_settings(&args),
                json!({
                    "hooks": {"Stop": []},
                    "statusLine": {"type": "command"},
                    "env": {CODE_MODE_ENV: value, "DISABLE_AUTOUPDATER": "1"}
                })
            );
        }
    }

    #[test]
    fn session_args_without_hooks_passes_env_only_settings() {
        let args = session_args(&settings(PermissionMode::Auto, true, &[]), None, "sid", true);
        assert_eq!(args_settings(&args), json!({"env": {CODE_MODE_ENV: "1", "DISABLE_AUTOUPDATER": "1"}}));
        assert_eq!(&args[4..], ["--resume", "sid"]);
    }

    #[test]
    fn resume_guard_blocks_resuming_a_code_mode_session_while_code_mode_is_off() {
        let off = settings(PermissionMode::Auto, false, &["sid"]);
        assert_eq!(resume_guard(&off, "sid", true), Err(OpenError::CodeModeOff));
    }

    #[test]
    fn resume_guard_lets_everything_else_through() {
        let off = settings(PermissionMode::Auto, false, &["other"]);
        assert_eq!(resume_guard(&off, "sid", true), Ok(()));
        let guarded = settings(PermissionMode::Auto, false, &["sid"]);
        assert_eq!(resume_guard(&guarded, "sid", false), Ok(()));
        let on = settings(PermissionMode::Auto, true, &["sid"]);
        assert_eq!(resume_guard(&on, "sid", true), Ok(()));
    }

    #[cfg(unix)]
    #[test]
    fn pty_spawner_records_and_forgets_the_session_by_code_mode() {
        let bin = tempfile::tempdir().unwrap();
        let cwd = tempfile::tempdir().unwrap();
        let launch = fake_claude(bin.path(), "printf ready", 0);
        let spawner = spawner(&launch, inherited_env(), tracker(&Outbox::default()), None);
        let start = |spawner: &PtySpawner, id: &str, resume: bool| {
            let (tx, _rx) = mpsc::channel();
            let sink = ExitSink(Arc::new(Mutex::new(Vec::new())), Mutex::new(tx));
            spawner
                .spawn(cwd.path(), &SessionId(id.into()), resume, Box::new(sink))
                .map(|mut p| p.close())
        };

        assert!(start(&spawner, "sid-1", false).is_some());
        assert_eq!(spawner.settings.snapshot().code_mode_sessions, ["sid-1"]);

        spawner.settings.set_code_mode(false).unwrap();
        assert_eq!(spawner.preflight(&SessionId("sid-1".into()), true), Err(OpenError::CodeModeOff));
        assert!(start(&spawner, "sid-1", true).is_none());
        assert_eq!(spawner.settings.snapshot().code_mode_sessions, ["sid-1"]);

        assert!(start(&spawner, "sid-2", false).is_some());
        assert_eq!(spawner.settings.snapshot().code_mode_sessions, ["sid-1"]);
        assert_eq!(spawner.preflight(&SessionId("sid-2".into()), true), Ok(()));
    }

    #[cfg(unix)]
    #[test]
    fn the_home_shell_starts_in_the_home_folder_and_takes_input() {
        let home = tempfile::tempdir().unwrap();
        let want = dunce::canonicalize(home.path()).unwrap();
        let out = Arc::new(Mutex::new(Vec::new()));
        let (tx, _rx) = mpsc::channel();
        let shells = Mutex::new(ShellRegistry::new());
        let spawner = PtyShellSpawner {
            env: vec![
                ("TERM".into(), "xterm-256color".into()),
                ("PATH".into(), "/usr/bin:/bin".into()),
            ],
            cols: 80,
            rows: 24,
        };

        open_home_shell_in(
            &shells,
            home.path(),
            &spawner,
            Box::new(ExitSink(out.clone(), Mutex::new(tx))),
        )
        .unwrap();
        shells.lock().unwrap().write(&PaneId::home(), b"pwd\n").unwrap();

        let want = want.to_str().unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            let text = String::from_utf8_lossy(&out.lock().unwrap()).into_owned();
            if text.lines().any(|l| l.trim_end_matches('\r') == want) {
                break;
            }
            assert!(Instant::now() < end, "no {want} in {text:?}");
            std::thread::sleep(Duration::from_millis(10));
        }
        let (tx, _rx) = mpsc::channel();
        let second = Box::new(ExitSink(Arc::default(), Mutex::new(tx)));
        assert_eq!(
            open_home_shell_in(&shells, home.path(), &spawner, second),
            Err("already_open".to_string())
        );
        for mut shell in shells.lock().unwrap().take_all() {
            shell.close();
        }
    }

    #[test]
    fn code_mode_off_reaches_the_frontend_as_code_mode_off() {
        assert_eq!(open_error(OpenError::CodeModeOff), "code_mode_off");
    }

    /// A run of no entry: what it is told changes nothing.
    fn book_run() -> BookRun {
        let dir = tempfile::tempdir().unwrap();
        BookRun::start(&Arc::new(crate::session_book::SessionBook::load(dir.path().to_path_buf()).0), "none")
    }

    /// Sessions kept in the book, through the same functions the commands run.
    mod book {
        use super::*;
        use crate::panes::PaneRegistry;
        use crate::session_book::SessionBook;
        use crate::shell::ShellRegistry;
        use crate::workspace::WorkspaceStore;

        const SID: &str = "0b6f9a52-6c4e-4a39-9d6e-3f1f4f2a7c10";

        struct App {
            state: AppState,
            workspace: tempfile::TempDir,
            /// The home of the profiles: `.claude` and `.claude-profiles`.
            home: tempfile::TempDir,
            data: tempfile::TempDir,
        }

        fn app() -> App {
            let data = tempfile::tempdir().unwrap();
            let workspace = tempfile::tempdir().unwrap();
            let dir = data.path().to_path_buf();
            let folder = dunce::canonicalize(workspace.path()).unwrap();
            let home = tempfile::tempdir().unwrap();
            let profiles = crate::profiles::Profiles::open(&dir, Some(dunce::canonicalize(home.path()).unwrap()), Box::new(crate::profiles::tests::MarkerProbe)).0;
            let state = AppState {
                list: Mutex::new(WorkspaceList::from_paths(vec![folder])),
                store: WorkspaceStore::new(dir.clone()),
                settings: Arc::new(SettingsStore::load(dir.clone()).unwrap()),
                panes: Mutex::new(PaneRegistry::new()),
                book: Arc::new(SessionBook::load(dir).0),
                profiles: Arc::new(profiles),
                shells: Mutex::new(ShellRegistry::new()),
                launch: Arc::new(LaunchLookup {
                    resolved: OnceLock::new(),
                    pending: Mutex::new(None),
                }),
                hooks: None,
                watchdog: Mutex::new(crate::watchdog::Watchdog::new()),
                prompt_owners: Mutex::new(Default::default()),
                usage: crate::usage::quiet_board(crate::profiles::DEFAULT_PROFILE),
            };
            App { state, workspace, home, data }
        }

        impl App {
            fn workspace_id(&self) -> WorkspaceId {
                self.state.list.lock().unwrap().entries(&DiskProbe)[0].id.clone()
            }

            fn start(&self, name: &str, wiring: &Fake) -> Result<OpenedPane, String> {
                open_session(&self.state, &self.workspace_id(), name, None, wiring)
            }

            fn resume(&self, title: &str, wiring: &Fake) -> Result<OpenedPane, String> {
                let id = Some(SessionId(SID.into()));
                open_session(&self.state, &self.workspace_id(), title, id, wiring)
            }

            fn reopen(&self, pane: &PaneId, wiring: &Fake) -> Result<OpenedPane, String> {
                reopen_session(&self.state, &pane.0, wiring)
            }

            fn hold(&self, pane: &PaneId) -> Result<Option<String>, String> {
                hold_session(&self.state, &pane.0)
            }

            /// Claude Code's own file of the conversation, in the default profile.
            fn write_history(&self, conversation: &str) {
                self.write_history_in("default", conversation, "");
            }

            fn write_history_in(&self, profile: &str, conversation: &str, text: &str) {
                let folder = self.state.profiles.projects_dir(profile).unwrap().join("-w");
                std::fs::create_dir_all(&folder).unwrap();
                std::fs::write(folder.join(format!("{conversation}.jsonl")), text).unwrap();
            }

            fn history_in(&self, profile: &str, conversation: &str) -> Option<String> {
                let file = self.state.profiles.projects_dir(profile).unwrap().join("-w").join(format!("{conversation}.jsonl"));
                std::fs::read_to_string(file).ok()
            }

            /// p2 added, logged in and onboarded, and made active.
            fn on_p2(&self) -> PathBuf {
                let id = self.state.profiles.add().unwrap();
                let folder = self.state.profiles.config_dir(&id).unwrap();
                std::fs::write(folder.join(crate::profiles::tests::LOGGED_IN_MARKER), "").unwrap();
                std::fs::write(folder.join(".claude.json"), r#"{"hasCompletedOnboarding":true}"#).unwrap();
                self.state.profiles.choose(&id).unwrap();
                folder
            }

            /// The next launch: the book read again from its file, and no panes.
            fn relaunch(&mut self) {
                let (book, warning) = SessionBook::load(self.data.path().to_path_buf());
                assert_eq!(warning, None);
                self.state.book = Arc::new(book);
                self.state.panes = Mutex::new(PaneRegistry::new());
            }
        }

        type Runs = Mutex<Vec<(SessionId, bool, Box<dyn OutputSink>)>>;

        /// Starts fake processes, unless it has no `claude` or Code Mode keeps it from resuming.
        #[derive(Default)]
        struct Fake {
            missing: bool,
            code_mode_off: bool,
            runs: Arc<Runs>,
            books: Mutex<Vec<BookRun>>,
            /// The config folder each spawner was wired with.
            profiles: Mutex<Vec<Option<PathBuf>>>,
            /// The profile each spawner reports usage under.
            usage_profiles: Mutex<Vec<String>>,
        }

        impl Fake {
            fn exit(&self, run: usize, code: Option<i32>) {
                self.runs.lock().unwrap()[run].2.exited(code);
            }

            fn started(&self) -> Vec<(String, bool)> {
                let runs = self.runs.lock().unwrap();
                runs.iter().map(|(session, resume, _)| (session.0.clone(), *resume)).collect()
            }
        }

        struct FakeSpawner(bool, bool, Arc<Runs>);

        impl Spawner for FakeSpawner {
            fn preflight(&self, _: &SessionId, resume: bool) -> Result<(), OpenError> {
                if self.1 && resume { Err(OpenError::CodeModeOff) } else { Ok(()) }
            }

            fn spawn(
                &self,
                _: &Path,
                session: &SessionId,
                resume: bool,
                sink: Box<dyn OutputSink>,
            ) -> Option<Box<dyn PaneProcess>> {
                if self.0 {
                    return None;
                }
                self.2.lock().unwrap().push((session.clone(), resume, sink));
                Some(Box::new(Recorder(Arc::default())))
            }
        }

        struct NullSink;
        impl OutputSink for NullSink {
            fn output(&self, _: Vec<u8>) {}
            fn exited(&self, _: Option<i32>) {}
        }

        impl Wiring for Fake {
            fn connect(&self, _: &WorkspaceView, run: &BookRun, profile: &RunProfile) -> (Box<dyn Spawner + '_>, Box<dyn OutputSink>) {
                self.books.lock().unwrap().push(run.clone());
                self.profiles.lock().unwrap().push(profile.config_dir.clone());
                self.usage_profiles.lock().unwrap().push(profile.id.clone());
                let spawner = FakeSpawner(self.missing, self.code_mode_off, self.runs.clone());
                (Box::new(spawner), Box::new(NullSink))
            }
        }

        #[test]
        fn a_new_session_is_in_the_book_under_its_name_and_pane() {
            let app = app();
            let claude = Fake::default();

            let opened = app.start("  Sửa login ", &claude).unwrap();

            assert_eq!((opened.started, opened.name.as_str()), (true, "Sửa login"));
            let expected = Entry {
                id: opened.pane_id.0.clone(),
                name: "Sửa login".into(),
                workspace: app.workspace_id().0,
                conversation: opened.session_id.0.clone(),
                prompted: false,
                exited_at: None,
                profile: "default".into(),
            };
            assert_eq!(app.state.book.entries(), [expected]);
            assert_eq!(claude.started(), [(opened.session_id.0, false)]);
        }

        #[test]
        fn a_new_session_on_an_added_profile_runs_with_its_folder_after_sharing() {
            let app = app();
            let owner = app.state.profiles.owner_dir().unwrap();
            std::fs::create_dir_all(&owner).unwrap();
            std::fs::write(owner.join("settings.json"), "{}").unwrap();
            let p2 = app.on_p2();
            std::fs::write(owner.join("settings.json"), r#"{"later":1}"#).unwrap();
            let claude = Fake::default();

            app.start("Sửa login", &claude).unwrap();

            assert_eq!(*claude.profiles.lock().unwrap(), [Some(p2.clone())]);
            assert_eq!(app.state.book.entries()[0].profile, "p2");
            assert_eq!(std::fs::read_to_string(p2.join("settings.json")).unwrap(), r#"{"later":1}"#);
        }

        #[test]
        fn a_session_reports_its_limits_under_the_profile_it_runs_on() {
            let app = app();
            let claude = Fake::default();
            app.start("a", &claude).unwrap();
            app.on_p2();
            app.start("b", &claude).unwrap();
            assert_eq!(*claude.usage_profiles.lock().unwrap(), ["default", "p2"]);
        }

        #[test]
        fn a_session_on_the_default_profile_gets_no_folder() {
            let app = app();
            let claude = Fake::default();
            app.start("a", &claude).unwrap();
            assert_eq!(*claude.profiles.lock().unwrap(), [None]);
        }

        #[test]
        fn a_share_that_fails_starts_nothing() {
            let app = app();
            let owner = app.state.profiles.owner_dir().unwrap();
            std::fs::create_dir_all(owner.join("plugins")).unwrap();
            std::fs::write(owner.join("plugins").join("installed_plugins.json"), "{}").unwrap();
            let p2 = app.on_p2();
            std::fs::remove_dir_all(p2.join("plugins")).ok();
            std::fs::write(p2.join("plugins"), "in the way").unwrap();
            let claude = Fake::default();

            let refused = app.start("a", &claude).unwrap_err();

            assert!(refused.starts_with("profile_share_failed:p2:"), "{refused}");
            assert!(claude.started().is_empty() && app.state.book.entries().is_empty());
        }

        #[test]
        fn switching_leaves_a_running_session_on_its_profile() {
            let app = app();
            let claude = Fake::default();
            app.start("a", &claude).unwrap();
            app.on_p2();
            assert_eq!(app.state.book.entries()[0].profile, "default");
        }

        #[test]
        fn resuming_a_default_session_on_p2_copies_it_first() {
            let app = app();
            app.write_history_in("default", SID, "one\n");
            app.on_p2();
            let claude = Fake::default();

            app.resume("Scaffold", &claude).unwrap();

            assert_eq!(app.history_in("p2", SID).as_deref(), Some("one\n"));
            assert_eq!(claude.started(), [(SID.to_string(), true)]);
            assert_eq!(app.state.book.entries()[0].profile, "p2");
        }

        #[test]
        fn a_resume_whose_copy_would_overwrite_another_conversation_starts_nothing() {
            let app = app();
            app.on_p2();
            app.write_history_in("p2", SID, "else\n");
            std::thread::sleep(Duration::from_millis(20));
            app.write_history_in("default", SID, "one\ntwo\n");
            let claude = Fake::default();

            assert_eq!(app.resume("Scaffold", &claude).unwrap_err(), "copy_exists:p2");

            assert_eq!(app.history_in("p2", SID).as_deref(), Some("else\n"));
            assert!(claude.started().is_empty() && app.state.book.entries().is_empty());
        }

        #[test]
        fn resuming_a_session_of_the_active_profile_copies_nothing() {
            let app = app();
            app.on_p2();
            app.write_history_in("p2", SID, "one\n");
            let claude = Fake::default();
            app.resume("Scaffold", &claude).unwrap();
            assert_eq!(app.history_in("default", SID), None);
        }

        #[test]
        fn reopening_after_a_switch_copies_the_conversation_and_moves_the_session() {
            let app = app();
            let claude = Fake::default();
            let opened = app.start("Sửa login", &claude).unwrap();
            app.write_history_in("default", &opened.session_id.0, "one\n");
            claude.books.lock().unwrap()[0].hook(&json!({"hook_event_name": "UserPromptSubmit", "session_id": opened.session_id.0}));
            claude.exit(0, Some(1));
            let p2 = app.on_p2();

            app.reopen(&opened.pane_id, &claude).unwrap();

            assert_eq!(app.history_in("p2", &opened.session_id.0).as_deref(), Some("one\n"));
            assert_eq!(claude.profiles.lock().unwrap().last(), Some(&Some(p2)));
            assert_eq!(app.state.book.entries()[0].profile, "p2");
        }

        #[test]
        fn a_stopped_session_is_held_against_its_own_profile() {
            let app = app();
            let claude = Fake::default();
            let opened = app.start("Sửa login", &claude).unwrap();
            app.write_history_in("default", &opened.session_id.0, "one\n");
            claude.books.lock().unwrap()[0].hook(&json!({"hook_event_name": "UserPromptSubmit", "session_id": opened.session_id.0}));
            claude.exit(0, Some(1));
            app.on_p2();
            assert_eq!(app.hold(&opened.pane_id), Ok(None));
        }

        #[test]
        fn a_bad_name_starts_nothing() {
            let app = app();
            let claude = Fake::default();
            assert_eq!(app.start(" ", &claude).unwrap_err(), "name_required");
            assert_eq!(app.start(&"a".repeat(61), &claude).unwrap_err(), "name_too_long");
            assert_eq!(app.start("a\u{1b}", &claude).unwrap_err(), "name_invalid");
            assert!(claude.started().is_empty() && app.state.book.entries().is_empty());
        }

        #[test]
        fn the_eleventh_session_starts_nothing_until_a_pane_closes() {
            let app = app();
            let claude = Fake::default();
            let first = app.start("1", &claude).unwrap().pane_id;
            for n in 2..=10 {
                app.start(&n.to_string(), &claude).unwrap();
            }

            assert_eq!(app.start("11", &claude).unwrap_err(), "session_limit");
            assert_eq!(app.resume("11", &claude).unwrap_err(), "session_limit");
            assert_eq!(claude.started().len(), 10);

            assert_eq!(take_pane(&app.state, &first).len(), 1);
            assert!(app.start("11", &claude).is_ok());
        }

        #[test]
        fn a_resumed_session_is_named_by_its_title_cut_to_60() {
            let app = app();
            let opened = app.resume(&"t".repeat(75), &Fake::default()).unwrap();
            assert_eq!(opened.name, "t".repeat(60));
            let entry = app.state.book.get(&opened.pane_id.0).unwrap();
            assert_eq!((entry.name, entry.prompted), ("t".repeat(60), true));
        }

        #[test]
        fn a_session_already_in_the_book_is_not_resumed_twice() {
            let app = app();
            let claude = Fake::default();
            app.resume("a", &claude).unwrap();
            claude.exit(0, Some(1));
            assert_eq!(app.resume("a", &claude).unwrap_err(), "already_open");
            assert_eq!(claude.started().len(), 1);
        }

        #[test]
        fn without_claude_the_pane_stays_and_the_book_does_not_learn_of_it() {
            let app = app();
            let opened = app.start("a", &Fake { missing: true, ..Fake::default() }).unwrap();
            assert!(!opened.started && opened.refused.is_none());
            assert!(app.state.book.entries().is_empty());
            let panes = app.state.panes.lock().unwrap();
            assert_eq!(panes.workspace_of(&opened.pane_id), Some(app.workspace_id()));
        }

        #[test]
        fn a_session_code_mode_refuses_keeps_a_pane_and_resumes_there_later() {
            let app = app();
            app.write_history(SID);
            let off = Fake { code_mode_off: true, ..Fake::default() };

            let opened = app.resume("a", &off).unwrap();

            assert!(!opened.started);
            assert_eq!(opened.refused.as_deref(), Some("code_mode_off"));
            assert_eq!(app.state.book.entries().len(), 1);
            assert_eq!(app.reopen(&opened.pane_id, &off).unwrap_err(), "code_mode_off");
            assert!(app.reopen(&opened.pane_id, &Fake::default()).unwrap().started);
        }

        #[test]
        fn only_an_abnormal_exit_is_written_down() {
            let app = app();
            let claude = Fake::default();
            let a = app.start("a", &claude).unwrap().pane_id;
            let b = app.start("b", &claude).unwrap().pane_id;

            claude.exit(0, Some(0));
            claude.exit(1, None);

            assert_eq!(app.state.book.get(&a.0).unwrap().exited_at, None);
            assert!(app.state.book.get(&b.0).unwrap().exited_at.is_some());
        }

        #[test]
        fn quitting_keeps_the_sessions_and_marks_none_as_stopped() {
            let mut app = app();
            let claude = Fake::default();
            let pane = app.start("a", &claude).unwrap().pane_id;

            assert_eq!(take_all_processes(&app.state).len(), 1);
            claude.exit(0, None);
            app.relaunch();

            assert_eq!(app.state.book.get(&pane.0).unwrap().exited_at, None);
        }

        #[test]
        fn closing_a_pane_takes_its_session_out_of_the_book() {
            let mut app = app();
            let claude = Fake::default();
            let pane = app.start("a", &claude).unwrap().pane_id;

            take_pane(&app.state, &pane);
            claude.exit(0, None);
            app.relaunch();

            assert!(app.state.book.entries().is_empty());
        }

        #[test]
        fn a_stopped_session_resumes_in_its_pane_after_a_relaunch() {
            let mut app = app();
            let claude = Fake::default();
            let pane = app.resume("Sửa login", &claude).unwrap().pane_id;
            app.write_history(SID);
            claude.exit(0, Some(1));
            app.relaunch();

            assert_eq!(app.hold(&pane), Ok(None));
            assert!(app.state.book.get(&pane.0).unwrap().exited_at.is_some());
            let again = app.reopen(&pane, &claude).unwrap();

            assert_eq!((&again.pane_id, again.name.as_str()), (&pane, "Sửa login"));
            assert_eq!(claude.started()[1], (SID.to_string(), true));
            assert_eq!(app.state.book.get(&pane.0).unwrap().exited_at, None);
            assert_eq!(app.reopen(&pane, &claude).unwrap_err(), "already_open");
            claude.exit(1, Some(1));
            assert!(app.state.book.get(&pane.0).unwrap().exited_at.is_some(), "the refused request took no run");
        }

        #[test]
        fn a_session_that_stopped_before_its_first_prompt_starts_anew_in_its_pane() {
            let app = app();
            let claude = Fake::default();
            let opened = app.start("Sửa login", &claude).unwrap();
            claude.exit(0, Some(1));

            assert_eq!(app.hold(&opened.pane_id), Ok(None));
            let again = app.reopen(&opened.pane_id, &claude).unwrap();

            assert_eq!((&again.pane_id, again.name.as_str()), (&opened.pane_id, "Sửa login"));
            assert_eq!(claude.started(), [(opened.session_id.0.clone(), false), (opened.session_id.0.clone(), false)]);

            app.write_history(&opened.session_id.0);
            claude.exit(1, Some(1));
            app.reopen(&opened.pane_id, &claude).unwrap();
            assert_eq!(claude.started()[2], (opened.session_id.0, true), "it has a history now");
        }

        #[test]
        fn a_reopen_that_fails_leaves_the_session_stopped() {
            let app = app();
            let claude = Fake::default();
            let pane = app.resume("a", &claude).unwrap().pane_id;
            app.write_history(SID);
            claude.exit(0, Some(1));
            let stopped = app.state.book.entries();

            let missing = Fake { missing: true, ..Fake::default() };
            assert_eq!(app.reopen(&pane, &missing).unwrap_err(), "start_failed");

            assert_eq!(app.state.book.entries(), stopped);
        }

        #[test]
        fn a_missing_conversation_or_folder_is_named_and_starts_nothing() {
            let App { state, workspace, home, data } = app();
            let app = App { state, workspace: tempfile::tempdir().unwrap(), home, data };
            let claude = Fake::default();
            let pane = app.resume("a", &claude).unwrap().pane_id;
            claude.exit(0, Some(1));

            assert_eq!(app.hold(&pane), Ok(Some("conversation_missing".into())));
            assert_eq!(app.reopen(&pane, &claude).unwrap_err(), "conversation_missing");

            app.write_history(SID);
            workspace.close().unwrap();
            assert_eq!(app.hold(&pane), Ok(Some("folder_missing".into())));
            assert_eq!(app.reopen(&pane, &claude).unwrap_err(), "folder_missing");
            assert_eq!(claude.started().len(), 1);
            assert_eq!(app.hold(&PaneId("nope".into())), Err("not_found".into()));
        }

        #[test]
        fn pane_hooks_tell_the_book() {
            let app = app();
            let claude = Fake::default();
            let opened = app.start("a", &claude).unwrap();
            let run = claude.books.lock().unwrap()[0].clone();
            let out = Outbox::default();
            let hooks = PaneHooks {
                tracker: tracker(&out),
                follower: Arc::new(SessionFollower::new(opened.session_id.0.clone(), Arc::new(out.clone()))),
                chat: None,
                activity: Arc::new(PaneActivity::new(Path::new("/w"), Arc::new(out))),
                book: run,
                counting: Mutex::new(()),
                desk: Arc::new(PermissionDesk::new(Path::new("/w"), Arc::new(Outbox::default()))),
            };

            hooks.hook(json!({"hook_event_name": "UserPromptSubmit", "session_id": opened.session_id.0}));
            assert!(app.state.book.entries()[0].prompted);

            hooks.hook(json!({"hook_event_name": "SessionStart", "session_id": SID, "source": "clear"}));
            let entry = app.state.book.entries().remove(0);
            assert_eq!((entry.conversation.as_str(), entry.prompted), (SID, false));
        }
    }

    fn tracker(out: &Outbox) -> Arc<StatusTracker> {
        Arc::new(StatusTracker::new("/w".into(), Box::new(out.clone()), (80, 24), 1))
    }

    fn spawner<'a>(
        launch: &'a Launch,
        env: Vec<(String, String)>,
        tracker: Arc<StatusTracker>,
        hooks: Option<Arc<HookServer>>,
    ) -> PtySpawner<'a> {
        let dir = tempfile::tempdir().unwrap().keep();
        PtySpawner {
            config_dir: None,
            launch,
            settings: Arc::new(SettingsStore::load(dir).unwrap()),
            env,
            cols: 200,
            rows: 24,
            tracker,
            hooks,
            session_out: Arc::new(Outbox::default()),
            projects_dir: None,
            home: None,
            book: book_run(),
            usage: UsageFeed { board: crate::usage::quiet_board("default"), profile: "default".into() },
        }
    }

    #[test]
    fn a_session_on_an_added_profile_gets_its_folder_and_no_token_variable() {
        let launch = Launch { claude: None, path: "/p".into() };
        let env = vec![("ANTHROPIC_API_KEY".to_string(), "k".to_string()), ("HOME".to_string(), "/h".to_string())];
        let mut spawner = spawner(&launch, env, tracker(&Outbox::default()), None);
        let on_default = spawner.process_env(None);
        assert!(on_default.iter().any(|(k, _)| k == "ANTHROPIC_API_KEY"));
        spawner.config_dir = Some(PathBuf::from("/h/.claude-profiles/p2"));
        let on_p2 = spawner.process_env(None);
        assert!(!on_p2.iter().any(|(k, _)| k == "ANTHROPIC_API_KEY"));
        assert!(on_p2.iter().any(|(k, v)| k == "CLAUDE_CONFIG_DIR" && Path::new(v) == Path::new("/h/.claude-profiles/p2")));
        assert!(on_p2.iter().any(|(k, v)| k == "HOME" && v == "/h"));
    }

    /// A `claude` that runs `print`, reads one line, then exits with `code`.
    #[cfg(unix)]
    fn fake_claude(bin: &Path, print: &str, code: i32) -> Launch {
        use std::os::unix::fs::PermissionsExt;
        let claude = bin.join("claude");
        std::fs::write(
            &claude,
            format!("#!/bin/sh\n{print}\nread line\nexit {code}\n"),
        )
        .unwrap();
        std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o755)).unwrap();
        let launch = launch_for(format!("{}:/usr/bin:/bin", bin.display()));
        assert_eq!(launch.claude.as_deref(), Some(claude.as_path()));
        launch
    }

    #[cfg(unix)]
    /// The URL `event`'s command hook posts to.
    fn hook_url(settings: &serde_json::Value, event: &str) -> String {
        let command = settings["hooks"][event][0]["hooks"][0]["command"]
            .as_str()
            .expect("command hook");
        let url = command.split_whitespace().find(|w| w.starts_with("http://"));
        url.expect("hook url").trim_end_matches(';').to_string()
    }

    /// Waits until the process has printed a full `\x01…\x02` record of `\x1f`-separated
    /// fields; control characters, as the settings JSON holds `<`, `|` and `>`.
    fn printed_fields(out: &Mutex<Vec<u8>>) -> Vec<String> {
        let end = Instant::now() + Duration::from_secs(3);
        loop {
            let text = String::from_utf8_lossy(&out.lock().unwrap()).into_owned();
            if let Some(record) = text
                .split_once('\x01')
                .and_then(|(_, rest)| rest.split_once('\x02'))
                .map(|(record, _)| record.to_string())
            {
                return record.split('\x1f').map(String::from).collect();
            }
            assert!(Instant::now() < end, "no record in {text:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[cfg(unix)]
    #[test]
    fn pty_spawner_without_a_listener_runs_claude_with_only_the_session_id() {
        let bin = tempfile::tempdir().unwrap();
        let cwd = tempfile::tempdir().unwrap();
        let launch = fake_claude(
            bin.path(),
            r#"printf '\001%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\002' "$#" "$1" "$2" "$3" "$5" "$6" "$PWD" "$PATH""#,
            7,
        );
        let out = Arc::new(Mutex::new(Vec::new()));
        let (tx, rx) = mpsc::channel();
        let spawner = spawner(&launch, inherited_env(), tracker(&Outbox::default()), None);

        let mut process = spawner
            .spawn(
                cwd.path(),
                &SessionId("sid-1".into()),
                false,
                Box::new(ExitSink(out.clone(), Mutex::new(tx))),
            )
            .expect("spawned");
        let fields = printed_fields(&out);
        process.write(b"\n").unwrap();

        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), Some(7));
        let pwd = dunce::canonicalize(cwd.path()).unwrap();
        assert_eq!(
            fields,
            [
                "6".to_string(),
                "--permission-mode".into(),
                "auto".into(),
                "--settings".into(),
                "--session-id".into(),
                "sid-1".into(),
                pwd.display().to_string(),
                launch.path.clone()
            ]
        );
        process.close();
    }

    #[cfg(unix)]
    #[test]
    fn pty_spawner_resume_runs_claude_with_resume_and_no_session_id() {
        let bin = tempfile::tempdir().unwrap();
        let cwd = tempfile::tempdir().unwrap();
        let launch = fake_claude(
            bin.path(),
            r#"printf '\001%s\037%s\037%s\037%s\037%s\002' "$#" "$1" "$3" "$5" "$6""#,
            0,
        );
        let out = Arc::new(Mutex::new(Vec::new()));
        let (tx, rx) = mpsc::channel();
        let spawner = spawner(&launch, inherited_env(), tracker(&Outbox::default()), None);

        let mut process = spawner
            .spawn(
                cwd.path(),
                &SessionId("sid-1".into()),
                true,
                Box::new(ExitSink(out.clone(), Mutex::new(tx))),
            )
            .expect("spawned");
        let fields = printed_fields(&out);
        process.write(b"\n").unwrap();

        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), Some(0));
        assert_eq!(fields, ["6", "--permission-mode", "--settings", "--resume", "sid-1"]);
        process.close();
    }

    /// SRS-NFR-006: hooks travel inline on the command line; nothing lands in HOME.
    #[cfg(unix)]
    #[test]
    fn pty_spawner_passes_inline_hook_settings_and_writes_nothing_under_home() {
        use crate::hooks::test_client::post_url;

        let bin = tempfile::tempdir().unwrap();
        let cwd = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        let launch = fake_claude(
            bin.path(),
            r#"printf '\001%s\037%s\037%s\037%s\037%s\037%s\037%s\037%s\002' "$#" "$1" "$2" "$3" "$4" "$5" "$6" "$HOME""#,
            0,
        );
        let server = Arc::new(HookServer::start().unwrap());
        let statuses = Outbox::default();
        let env = vec![("HOME".to_string(), home.path().display().to_string())];
        let spawner = spawner(&launch, env, tracker(&statuses), Some(server.clone()));
        let out = Arc::new(Mutex::new(Vec::new()));
        let (tx, rx) = mpsc::channel();

        let mut process = spawner
            .spawn(
                cwd.path(),
                &SessionId("sid-1".into()),
                false,
                Box::new(ExitSink(out.clone(), Mutex::new(tx))),
            )
            .expect("spawned");
        let fields = printed_fields(&out);

        assert_eq!(fields.len(), 8, "{fields:?}");
        assert_eq!(
            [&fields[0], &fields[1], &fields[2], &fields[3], &fields[5], &fields[6], &fields[7]],
            [
                "6",
                "--permission-mode",
                "auto",
                "--settings",
                "--session-id",
                "sid-1",
                &home.path().display().to_string()
            ]
        );
        let settings: serde_json::Value = serde_json::from_str(&fields[4]).unwrap();
        assert_eq!(settings["env"][CODE_MODE_ENV], "1");
        let url = hook_url(&settings, "Stop");
        assert!(url.starts_with(&server.url_for("")), "{url}");
        assert!(!url.ends_with("sid-1"), "token must not be the session id");
        assert!(fields[4].contains(&format!("'@-' {url}")), "{}", fields[4]);

        // The token in the settings reaches this pane's tracker.
        let response = post_url(&url, r#"{"hook_event_name":"SessionStart"}"#);
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        let end = Instant::now() + Duration::from_secs(3);
        while statuses.0.lock().unwrap().is_empty() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(
            *statuses.0.lock().unwrap(),
            [r#"{"status":{"state":"Ready","since":1,"reason":null,"tracked":true}}"#]
        );

        process.write(b"\n").unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), Some(0));
        process.close();

        let response = post_url(&url, r#"{"hook_event_name":"Stop"}"#);
        assert!(response.starts_with("HTTP/1.1 404"), "{response}");
        assert_eq!(server.registered(), 0);
        assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 0);
        // Nor in the workspace, e.g. `.claude/settings.local.json`.
        assert_eq!(std::fs::read_dir(cwd.path()).unwrap().count(), 0);
    }

    /// The URL the status line command posts its input to.
    #[cfg(unix)]
    fn status_url(settings: &serde_json::Value) -> String {
        let command = settings["statusLine"]["command"]
            .as_str()
            .expect("status line");
        let url = command
            .split_whitespace()
            .find(|w| w.starts_with("http://"));
        url.expect("status url").to_string()
    }

    #[cfg(unix)]
    fn activity_messages(out: &Outbox, n: usize) -> Vec<serde_json::Value> {
        let end = Instant::now() + Duration::from_secs(3);
        loop {
            let sent: Vec<serde_json::Value> = out
                .0
                .lock()
                .unwrap()
                .iter()
                .map(|j| serde_json::from_str::<serde_json::Value>(j).unwrap())
                .filter(|m| m.get("activity").is_some())
                .collect();
            if sent.len() >= n || Instant::now() >= end {
                return sent;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// A window that subscribes gets the pane's current request.
    #[cfg(unix)]
    #[test]
    fn a_spawned_pane_with_hooks_sends_its_current_request() {
        let bin = tempfile::tempdir().unwrap();
        let cwd = tempfile::tempdir().unwrap();
        let launch = fake_claude(bin.path(), "printf ready", 0);
        let server = Arc::new(HookServer::start().unwrap());
        let out = Outbox::default();
        let mut spawner = spawner(&launch, vec![], tracker(&Outbox::default()), Some(server));
        spawner.session_out = Arc::new(out.clone());
        let (tx, _rx) = mpsc::channel();

        let mut process = spawner
            .spawn(cwd.path(), &SessionId("s1".into()), false, Box::new(ExitSink(Arc::default(), Mutex::new(tx))))
            .expect("spawned");

        assert_eq!(requests(&out), [serde_json::Value::Null]);
        assert!(process.desk().is_some());
        process.close();
    }

    /// SRS-FR-152: hooks and the status line input reach the pane's Activity Bar.
    #[cfg(unix)]
    #[test]
    fn pane_hooks_and_status_line_send_activity_until_the_pane_closes() {
        use crate::hooks::test_client::post_url;
        use serde_json::json;

        let bin = tempfile::tempdir().unwrap();
        let cwd = tempfile::tempdir().unwrap();
        let launch = fake_claude(bin.path(), r#"printf '\001%s\002' "$4""#, 0);
        let server = Arc::new(HookServer::start().unwrap());
        let out = Outbox::default();
        let mut spawner = spawner(
            &launch,
            vec![],
            tracker(&Outbox::default()),
            Some(server.clone()),
        );
        spawner.session_out = Arc::new(out.clone());
        let printed = Arc::new(Mutex::new(Vec::new()));
        let (tx, rx) = mpsc::channel();

        let mut process = spawner
            .spawn(
                cwd.path(),
                &SessionId("sid-1".into()),
                false,
                Box::new(ExitSink(printed.clone(), Mutex::new(tx))),
            )
            .expect("spawned");
        let fields = printed_fields(&printed);
        let settings: serde_json::Value = serde_json::from_str(&fields[0]).unwrap();
        let (hooks, status) = (hook_url(&settings, "PreToolUse"), status_url(&settings));
        assert_ne!(hooks, status);
        assert_eq!(server.registered(), 2);

        let pre = json!({"hook_event_name": "PreToolUse", "session_id": "sid-1", "tool_name": "Bash",
            "tool_input": {"command": "npm test"}, "tool_use_id": "toolu_1"});
        post_url(&hooks, &pre.to_string());
        post_url(&status, r#"{"context_window":{"used_percentage":41.6}}"#);
        let activity = |context: serde_json::Value| json!({"activity": {"tool": "Bash", "arg": "npm test", "toolsMore": 0,
            "context": context, "shells": 0, "subagents": 0, "agents": [], "monitors": 0, "workflows": 0}});
        let mut sent = activity_messages(&out, 2);
        for message in &mut sent {
            let started = message["activity"].as_object_mut().unwrap().remove("toolStartedAt");
            assert!(started.is_some_and(|at| at.is_u64()), "{message}");
        }
        assert_eq!(sent, [activity(serde_json::Value::Null), activity(json!(42))]);

        process.write(b"\n").unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), Some(0));
        process.close();
        assert_eq!(server.registered(), 0);
        let response = post_url(&status, r#"{"context_window":{"used_percentage":50}}"#);
        assert!(response.starts_with("HTTP/1.1 404"), "{response}");
    }

    /// status-board › SRS-NFR-006: the user's status line is read, passed on, and left as it was.
    #[cfg(unix)]
    #[test]
    fn pty_spawner_passes_the_users_status_line_in_the_env() {
        let bin = tempfile::tempdir().unwrap();
        let cwd = tempfile::tempdir().unwrap();
        let settings_file = cwd.path().join(".claude/settings.json");
        std::fs::create_dir_all(settings_file.parent().unwrap()).unwrap();
        let text =
            r#"{"statusLine":{"type":"command","command":"echo 'main · 3 files'","padding":1}}"#;
        std::fs::write(&settings_file, text).unwrap();
        let modified = std::fs::metadata(&settings_file)
            .unwrap()
            .modified()
            .unwrap();
        let launch = fake_claude(
            bin.path(),
            r#"printf '\001%s\037%s\002' "$4" "$AGENT_DECK_STATUSLINE""#,
            0,
        );
        let server = Arc::new(HookServer::start().unwrap());
        let spawner = spawner(&launch, vec![], tracker(&Outbox::default()), Some(server));
        let printed = Arc::new(Mutex::new(Vec::new()));
        let (tx, rx) = mpsc::channel();

        let mut process = spawner
            .spawn(
                cwd.path(),
                &SessionId("sid-1".into()),
                false,
                Box::new(ExitSink(printed.clone(), Mutex::new(tx))),
            )
            .expect("spawned");
        let fields = printed_fields(&printed);
        process.write(b"\n").unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), Some(0));
        process.close();

        let settings: serde_json::Value = serde_json::from_str(&fields[0]).unwrap();
        assert_eq!(settings["statusLine"]["padding"], 1);
        assert_eq!(fields[1], "echo 'main · 3 files'");
        assert_eq!(std::fs::read_to_string(&settings_file).unwrap(), text);
        assert_eq!(
            std::fs::metadata(&settings_file)
                .unwrap()
                .modified()
                .unwrap(),
            modified
        );
    }

    #[cfg(unix)]
    #[test]
    fn pane_hook_url_adds_nothing_to_prompts() {
        use crate::hooks::test_client::post_url;

        let bin = tempfile::tempdir().unwrap();
        let cwd = tempfile::tempdir().unwrap();
        let launch = fake_claude(bin.path(), r#"printf '\001%s\002' "$4""#, 0);
        let server = Arc::new(HookServer::start().unwrap());
        let spawner = spawner(
            &launch,
            vec![],
            tracker(&Outbox::default()),
            Some(server.clone()),
        );
        let out = Arc::new(Mutex::new(Vec::new()));
        let (tx, rx) = mpsc::channel();

        let mut process = spawner
            .spawn(
                cwd.path(),
                &SessionId("sid-1".into()),
                true,
                Box::new(ExitSink(out.clone(), Mutex::new(tx))),
            )
            .expect("spawned");
        let fields = printed_fields(&out);
        let settings: serde_json::Value = serde_json::from_str(&fields[0]).unwrap();
        let url = hook_url(&settings, "UserPromptSubmit");

        let response = post_url(
            &url,
            r#"{"hook_event_name":"UserPromptSubmit","session_id":"sid-1","prompt":"thêm nút export"}"#,
        );
        assert!(response.starts_with("HTTP/1.1 200"), "{response}");
        assert!(response.ends_with("\r\n\r\n"), "{response}");

        process.write(b"\n").unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).unwrap(), Some(0));
        process.close();
    }

    #[test]
    fn pty_spawner_drops_the_token_when_claude_fails_to_start() {
        let dir = tempfile::tempdir().unwrap();
        let launch = Launch {
            claude: Some(dir.path().join("missing-claude")),
            path: String::new(),
        };
        let server = Arc::new(HookServer::start().unwrap());
        let spawner = spawner(
            &launch,
            vec![],
            tracker(&Outbox::default()),
            Some(server.clone()),
        );
        let (tx, _rx) = mpsc::channel();
        let sink = ExitSink(Arc::default(), Mutex::new(tx));

        assert!(
            spawner
                .spawn(dir.path(), &SessionId("s".into()), false, Box::new(sink))
                .is_none()
        );
        assert_eq!(server.registered(), 0);
    }

    #[test]
    fn pty_spawner_without_claude_starts_nothing() {
        let launch = Launch {
            claude: None,
            path: String::new(),
        };
        let server = Arc::new(HookServer::start().unwrap());
        let spawner = spawner(
            &launch,
            vec![],
            tracker(&Outbox::default()),
            Some(server.clone()),
        );
        let (tx, _rx) = mpsc::channel();
        let dir = tempfile::tempdir().unwrap();
        assert!(
            spawner
                .spawn(
                    dir.path(),
                    &SessionId("s".into()),
                    false,
                    Box::new(ExitSink(Arc::default(), Mutex::new(tx)))
                )
                .is_none()
        );
        assert_eq!(server.registered(), 0);
    }

    fn wait_for(calls: &Mutex<Vec<Call>>, n: usize) {
        let end = Instant::now() + Duration::from_secs(3);
        while calls.lock().unwrap().len() < n && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    fn states(out: &Outbox) -> Vec<String> {
        let sent = std::mem::take(&mut *out.0.lock().unwrap());
        sent.iter()
            .map(|s| serde_json::from_str::<serde_json::Value>(s).unwrap())
            .filter_map(|m| m["status"]["state"].as_str().map(str::to_string))
            .collect()
    }

    fn hook(tracker: &StatusTracker, name: &str) {
        let event = serde_json::json!({"hook_event_name": name, "tool_name": "Bash"});
        tracker.hook(&event, false, now_ms());
    }

    fn silent_channel() -> Channel<InvokeResponseBody> {
        Channel::new(|_| Ok(()))
    }

    #[test]
    fn a_dialog_in_the_output_is_seen_and_its_end_without_more_output() {
        let out = Outbox::default();
        let tracker = tracker(&out);
        let sink = ChannelSink {
            channel: silent_channel(),
            tracker: tracker.clone(),
        };
        hook(&tracker, "UserPromptSubmit");
        hook(&tracker, "PermissionRequest");
        sink.output(b" 1. Yes\r\n esc to cancel".to_vec());
        assert_eq!(states(&out), ["Running", "Needs Approval"]);

        sink.output(b"\x1b[2J\x1b[Hdone".to_vec());
        assert!(states(&out).is_empty(), "one redraw can arrive in pieces");
        let end = Instant::now() + Duration::from_secs(3);
        while out.0.lock().unwrap().is_empty() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(states(&out), ["Running"]);
    }

    /// A key only moves the dialog's cursor or types an answer, so it ends no wait.
    #[test]
    fn a_key_is_written_and_leaves_the_wait_alone() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let out = Outbox::default();
        let tracker = tracker(&out);
        hook(&tracker, "UserPromptSubmit");
        hook(&tracker, "PermissionRequest");
        tracker.output(b" esc to cancel", now_ms());
        states(&out);
        let mut process = tracked(calls.clone(), tracker);

        process.write(b"1").unwrap();
        wait_for(&calls, 1);

        assert!(states(&out).is_empty());
        assert_eq!(*calls.lock().unwrap(), [Call::Write(b"1".to_vec())]);
        process.close();
    }

    #[test]
    fn a_resize_reaches_the_screen_the_status_is_read_from() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let out = Outbox::default();
        let tracker = tracker(&out);
        let mut process = tracked(calls.clone(), tracker.clone());
        hook(&tracker, "UserPromptSubmit");
        hook(&tracker, "PermissionRequest");
        states(&out);

        process.resize(80, 60).unwrap();
        wait_for(&calls, 1);
        // More rows than the 24 it started with.
        let dialog = format!(" esc to cancel{}", "\r\n".repeat(50));
        tracker.output(dialog.as_bytes(), now_ms());

        assert_eq!(states(&out), ["Needs Approval"]);
        assert_eq!(*calls.lock().unwrap(), [Call::Resize(80, 60)]);
        process.close();
    }

    #[test]
    fn a_turn_that_leaves_a_background_shell_ends_in_background() {
        let out = Outbox::default();
        let tracker = tracker(&out);
        let hooks = PaneHooks {
            tracker,
            follower: Arc::new(SessionFollower::new("s".into(), Arc::new(Outbox::default()))),
            chat: None,
            activity: Arc::new(PaneActivity::new(Path::new("/w"), Arc::new(Outbox::default()))),
            book: book_run(),
            counting: Mutex::new(()),
            desk: Arc::new(PermissionDesk::new(Path::new("/w"), Arc::new(Outbox::default()))),
        };
        let stop = |tasks: serde_json::Value| serde_json::json!({"hook_event_name": "Stop", "background_tasks": tasks});

        hooks.hook(serde_json::json!({"hook_event_name": "UserPromptSubmit"}));
        hooks.hook(stop(serde_json::json!([{"id": "b1", "type": "shell", "status": "running"}])));
        hooks.hook(serde_json::json!({"hook_event_name": "UserPromptSubmit"}));
        hooks.hook(stop(serde_json::json!([])));

        assert_eq!(states(&out), ["Running", "Background", "Running", "Done"]);
    }

    fn desk_for(out: &Outbox) -> Arc<PermissionDesk> {
        Arc::new(PermissionDesk::new(Path::new("/w"), Arc::new(out.clone())))
    }

    /// The `request` messages sent since the last call.
    fn requests(out: &Outbox) -> Vec<serde_json::Value> {
        let sent = std::mem::take(&mut *out.0.lock().unwrap());
        sent.iter()
            .map(|s| serde_json::from_str::<serde_json::Value>(s).unwrap())
            .filter_map(|m| m.get("request").cloned())
            .collect()
    }

    /// A pane's hooks whose tracker reports to `desk`.
    fn pane_hooks(status: &Outbox, desk: Arc<PermissionDesk>) -> PaneHooks {
        let tracker = tracker(status);
        tracker.watch_desk(desk.clone());
        PaneHooks {
            tracker,
            follower: Arc::new(SessionFollower::new("s".into(), Arc::new(Outbox::default()))),
            chat: None,
            activity: Arc::new(PaneActivity::new(Path::new("/w"), Arc::new(Outbox::default()))),
            book: book_run(),
            counting: Mutex::new(()),
            desk,
        }
    }

    fn permission_request(command: &str) -> serde_json::Value {
        serde_json::json!({"hook_event_name": "PermissionRequest", "tool_name": "Bash", "tool_input": {"command": command}})
    }

    fn withdrawn(waiter: &crate::permission::Waiter) -> bool {
        matches!(waiter.wait(Duration::from_millis(50)), crate::permission::Wake::Withdrawn)
    }

    /// SRS-FR-163: the request goes to the window on the pane's channel.
    #[test]
    fn a_permission_request_is_held_and_sent_on_the_pane_channel() {
        let out = Outbox::default();
        let hooks = pane_hooks(&Outbox::default(), desk_for(&out));

        let HookReply::Wait(_waiter) = hooks.hook(permission_request("npm install")) else { panic!("not held") };

        let expected = serde_json::json!({"n": 1, "kind": "permission", "tool": "Bash", "detail": "npm install"});
        assert_eq!(requests(&out), [expected]);
        assert!(matches!(hooks.hook(serde_json::json!({"hook_event_name": "PreToolUse"})), HookReply::Done));
    }

    /// SRS-FR-223
    #[test]
    fn a_later_tool_hook_of_the_same_call_or_a_turn_or_session_hook_withdraws_the_waiting_request() {
        let same_call = |name: &str| serde_json::json!({"hook_event_name": name, "tool_name": "Bash", "tool_input": {"command": "x"}});
        let tool_hooks = ["PostToolUse", "PostToolUseFailure", "PermissionDenied"].map(same_call);
        let turn_hooks = ["UserPromptSubmit", "Stop", "StopFailure", "SessionEnd"].map(|name| serde_json::json!({"hook_event_name": name}));
        for event in tool_hooks.into_iter().chain(turn_hooks) {
            let out = Outbox::default();
            let hooks = pane_hooks(&Outbox::default(), desk_for(&out));
            let HookReply::Wait(waiter) = hooks.hook(permission_request("x")) else { panic!("not held") };
            requests(&out);

            hooks.hook(event.clone());

            assert_eq!(requests(&out), [serde_json::Value::Null], "{event}");
            assert!(withdrawn(&waiter), "{event}");
        }
    }

    /// SRS-FR-223: a Read running beside the waiting Bash, or a subagent's tool, is another call.
    #[test]
    fn a_tool_hook_of_another_call_leaves_the_request_waiting() {
        for name in ["PostToolUse", "PostToolUseFailure", "PermissionDenied"] {
            let desk = desk_for(&Outbox::default());
            let hooks = pane_hooks(&Outbox::default(), desk.clone());
            let HookReply::Wait(waiter) = hooks.hook(permission_request("x")) else { panic!("not held") };

            hooks.hook(serde_json::json!({"hook_event_name": name, "tool_name": "Read", "tool_input": {"file_path": "/w/a.rs"}}));
            hooks.hook(serde_json::json!({"hook_event_name": name, "agent_id": "A", "tool_name": "Bash", "tool_input": {"command": "x"}}));
            hooks.hook(serde_json::json!({"hook_event_name": name, "tool_name": "Bash", "tool_input": {"command": "y"}}));

            assert_eq!(desk.current().map(|v| v.n), Some(1), "{name}");
            assert!(!withdrawn(&waiter), "{name}");
        }
    }

    #[test]
    fn other_hooks_leave_the_request_waiting() {
        let desk = desk_for(&Outbox::default());
        let hooks = pane_hooks(&Outbox::default(), desk.clone());
        let HookReply::Wait(waiter) = hooks.hook(permission_request("x")) else { panic!("not held") };
        for name in ["PreToolUse", "Notification", "SubagentStart", "SubagentStop", "SessionStart"] {
            hooks.hook(serde_json::json!({"hook_event_name": name}));
        }
        assert_eq!(desk.current().map(|v| v.n), Some(1));
        assert!(!withdrawn(&waiter));
    }

    /// SRS-FR-223: the "No" option in Term fires no later hook; its dialog leaving the screen withdraws.
    #[test]
    fn the_dialog_leaving_the_screen_after_it_was_seen_withdraws_the_request() {
        let desk = desk_for(&Outbox::default());
        let hooks = pane_hooks(&Outbox::default(), desk.clone());
        hooks.hook(serde_json::json!({"hook_event_name": "UserPromptSubmit"}));
        let HookReply::Wait(waiter) = hooks.hook(permission_request("x")) else { panic!("not held") };
        let t0 = now_ms();
        let tracker = &hooks.tracker;

        tracker.output(b"\x1b[2J\x1b[Hworking", t0);
        tracker.look_again(t0 + 400);
        assert_eq!(desk.current().map(|v| v.n), Some(1), "its dialog was never on the screen");

        tracker.output(b" 1. Yes\r\n esc to cancel", t0 + 500);
        assert_eq!(desk.current().map(|v| v.n), Some(1), "its dialog is on the screen");
        tracker.output(b"\x1b[2J\x1b[Hdone", t0 + 600);
        assert_eq!(desk.current().map(|v| v.n), Some(1), "one redraw can arrive in pieces");
        tracker.look_again(t0 + 600 + crate::dialog_watch::DIALOG_GONE_MS);

        assert_eq!(desk.current(), None);
        assert!(withdrawn(&waiter));
    }

    #[test]
    fn the_exit_withdraws_the_request_before_the_exit_message_and_closes_the_desk() {
        let out = Outbox::default();
        let desk = desk_for(&out);
        let tracker = tracker(&out);
        tracker.watch_desk(desk.clone());
        let waiter = desk.open(&permission_request("x"), now_ms()).unwrap();
        out.0.lock().unwrap().clear();

        tracker.exited(Some(0), now_ms());

        let sent = out.0.lock().unwrap().clone();
        assert_eq!(sent.first().map(String::as_str), Some(r#"{"request":null}"#), "{sent:?}");
        assert_eq!(sent.last().map(String::as_str), Some(r#"{"exited":0}"#), "{sent:?}");
        assert!(withdrawn(&waiter));
        assert!(desk.open(&permission_request("y"), now_ms()).is_none(), "no connection stays held");
    }

    #[test]
    fn closing_the_pane_withdraws_the_request_and_closes_the_desk() {
        let desk = desk_for(&Outbox::default());
        let tracker = tracker(&Outbox::default());
        tracker.watch_desk(desk.clone());
        let waiter = desk.open(&permission_request("x"), now_ms()).unwrap();
        let mut process = tracked(Arc::new(Mutex::new(Vec::new())), tracker);
        assert!(process.desk().is_some_and(|d| Arc::ptr_eq(&d, &desk)));

        process.close();

        assert!(withdrawn(&waiter));
        assert!(desk.open(&permission_request("y"), now_ms()).is_none());
    }

    #[test]
    fn answer_request_hands_the_answer_to_the_waiting_hook() {
        use crate::permission::{ALLOW_BODY, test_support::serve};
        let desk = desk_for(&Outbox::default());
        let served = serve(desk.open(&permission_request("x"), now_ms()).unwrap(), true);

        assert_eq!(answer_on(Some(&desk), 1, &serde_json::json!({"decision": "allow"})), Ok(()));

        assert_eq!(served.recv_timeout(Duration::from_secs(2)).unwrap().as_deref(), Some(ALLOW_BODY));
        assert_eq!(answer_on(Some(&desk), 1, &serde_json::json!({"decision": "allow"})), Err("request_changed".into()));
    }

    #[test]
    fn answer_request_refuses_with_a_code() {
        use crate::permission::test_support::serve;
        let allow = serde_json::json!({"decision": "allow"});
        assert_eq!(answer_on(None, 1, &allow), Err("not_found".into()));
        let desk = desk_for(&Outbox::default());
        let _waiter = desk.open(&permission_request("x"), now_ms()).unwrap();
        assert_eq!(answer_on(Some(&desk), 1, &serde_json::json!({"decision": "maybe"})), Err("bad_answer".into()));
        assert_eq!(answer_on(Some(&desk), 2, &allow), Err("request_changed".into()));
        assert_eq!(answer_on(Some(&desk), 1, &serde_json::json!({"skip": true})), Err("request_changed".into()));
        assert_eq!(desk.current().map(|v| v.n), Some(1));

        let desk = desk_for(&Outbox::default());
        let _served = serve(desk.open(&permission_request("x"), now_ms()).unwrap(), false);
        assert_eq!(answer_on(Some(&desk), 1, &allow), Err("request_changed".into()), "the hook could not take it");
    }

    /// Each subagent's hooks come on a connection of their own.
    #[test]
    fn two_subagents_that_end_at_once_leave_no_background() {
        for round in 0..2_000 {
            let out = Outbox::default();
            let hooks = Arc::new(PaneHooks {
                tracker: tracker(&out),
                follower: Arc::new(SessionFollower::new("s".into(), Arc::new(Outbox::default()))),
                chat: None,
                activity: Arc::new(PaneActivity::new(Path::new("/w"), Arc::new(Outbox::default()))),
                book: book_run(),
                counting: Mutex::new(()),
                desk: Arc::new(PermissionDesk::new(Path::new("/w"), Arc::new(Outbox::default()))),
            });
            let event = |name: &str, agent: &str| serde_json::json!({"hook_event_name": name, "agent_id": agent});
            hooks.hook(event("SubagentStart", "a"));
            hooks.hook(event("SubagentStart", "b"));
            let ready = Arc::new(std::sync::Barrier::new(2));
            let ends = ["a", "b"].map(|agent| {
                let (hooks, ready, event) = (hooks.clone(), ready.clone(), event("SubagentStop", agent));
                std::thread::spawn(move || {
                    ready.wait();
                    hooks.hook(event);
                })
            });
            for end in ends {
                end.join().unwrap();
            }
            assert_eq!(states(&out).last().unwrap(), "Ready", "round {round}");
        }
    }

    /// A tracker at the size the usage panel was recorded at, showing it, and the panel's text.
    fn showing_usage() -> (Arc<StatusTracker>, String) {
        let out = Outbox::default();
        let shown = Arc::new(StatusTracker::new("/w".into(), Box::new(out.clone()), (120, 40), 1));
        for chunk in include_bytes!("fixtures/claude-2.1.357/panel-usage.bin").chunks(256) {
            shown.output(chunk, now_ms());
        }
        let sent = out.0.lock().unwrap().clone();
        let text = sent.iter().rev().find_map(|json| serde_json::from_str::<Value>(json).ok()?["panel"]["text"].as_str().map(str::to_string));
        (shown, text.expect("the usage panel"))
    }

    struct BrokenKeys;

    impl Keys for BrokenKeys {
        fn write(&self, _bytes: &[u8]) -> io::Result<()> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }

    #[test]
    fn press_panel_refuses_with_a_code() {
        assert_eq!(press_panel_on(None, "close", None), Err("not_found".into()));
        let (shown, _) = showing_usage();
        let input = PaneInput::new(shown, Box::new(BrokenKeys), Box::new(SystemClock));
        assert_eq!(press_panel_on(Some(&input), "tab", None), Err("bad_key".into()));
        assert_eq!(press_panel_on(Some(&input), "enter", None), Err("bad_key".into()));
        assert_eq!(press_panel_on(Some(&input), "enter", Some("another panel".into())), Err("panel_changed".into()));
        assert_eq!(press_panel_on(Some(&input), "close", None), Err("failed".into()));
        let idle = PaneInput::new(tracker(&Outbox::default()), Box::new(BrokenKeys), Box::new(SystemClock));
        assert_eq!(press_panel_on(Some(&idle), "close", None), Err("no_panel".into()));
    }

    #[test]
    fn an_enter_typed_in_term_holds_back_the_enter_from_chat() {
        let (shown, text) = showing_usage();
        let calls: Arc<Mutex<Vec<Call>>> = Arc::default();
        let mut process = tracked(calls.clone(), shown);
        process.write(b"\r").unwrap();
        let input = process.input().unwrap();
        assert_eq!(press_panel_on(Some(&input), "enter", Some(text)), Err("panel_changed".into()));
        wait_for(&calls, 1);
        assert_eq!(*calls.lock().unwrap(), [Call::Write(b"\r".to_vec())]);
        process.close();
    }

    fn tracked(calls: Arc<Mutex<Vec<Call>>>, tracker: Arc<StatusTracker>) -> TrackedProcess {
        TrackedProcess::new(
            QueuedProcess::new(Box::new(Recorder(calls)), None),
            tracker,
            Arc::new(SessionFollower::new("s".into(), Arc::new(Outbox::default()))),
            None,
            None,
        )
    }

    #[test]
    fn a_prompt_reaches_the_process_as_a_paste_then_enter() {
        let out = Outbox::default();
        let tracker = tracker(&out);
        let rule = "─".repeat(120);
        tracker.output(format!("\x1b[?2004h{rule}\r\n\u{276f} \r\n{rule}\r\n  manual mode on").as_bytes(), now_ms());
        let calls: Arc<Mutex<Vec<Call>>> = Arc::default();
        let mut process = tracked(calls.clone(), tracker.clone());
        let input = process.input().unwrap();
        let drawn = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            let rule = "─".repeat(120);
            tracker.output(format!("\x1b[2J\x1b[H{rule}\r\n\u{276f} hi\r\n{rule}\r\n  manual mode on").as_bytes(), now_ms());
        });
        assert_eq!(input.send_prompt("hi"), Ok(()));
        drawn.join().unwrap();
        wait_for(&calls, 2);
        let writes: Vec<Vec<u8>> = calls.lock().unwrap().iter().filter_map(|c| match c { Call::Write(w) => Some(w.clone()), _ => None }).collect();
        assert_eq!(writes, [b"\x1b[200~hi\x1b[201~".to_vec(), b"\r".to_vec()]);
        process.close();
    }

    #[test]
    fn an_esc_written_to_a_running_pane_ends_the_turn_once_the_box_is_back() {
        let out = Outbox::default();
        let tracker = tracker(&out);
        hook(&tracker, "UserPromptSubmit");
        states(&out);
        let mut process = tracked(Arc::default(), tracker.clone());
        process.write(b"\x1b").unwrap();
        let rule = "─".repeat(120);
        let back = format!("\x1b[2J\x1b[H{rule}\r\n\u{276f} go\r\n{rule}\r\n  manual mode on");
        let look_again = tracker.output(back.as_bytes(), now_ms());
        assert!(look_again.is_some());
        std::thread::sleep(Duration::from_millis(look_again.unwrap()));
        tracker.look_again(now_ms());
        assert_eq!(states(&out), ["Done"]);
        process.close();
    }

    struct TrackerSink(Arc<StatusTracker>, Mutex<Sender<()>>);

    impl OutputSink for TrackerSink {
        fn output(&self, _chunk: Vec<u8>) {}
        fn exited(&self, code: Option<i32>) {
            self.0.exited(code, now_ms());
            let _ = self.1.lock().unwrap().send(());
        }
    }

    /// F-M3: closing a busy pane sends `{"exited"}` without an `Interrupted` status,
    /// with and without a listener.
    #[cfg(unix)]
    #[test]
    fn closing_a_pane_sends_no_status_for_its_exit() {
        for listener in [false, true] {
            let bin = tempfile::tempdir().unwrap();
            let cwd = tempfile::tempdir().unwrap();
            let launch = fake_claude(bin.path(), "printf ready", 0);
            let out = Outbox::default();
            let tracker = tracker(&out);
            let hooks = listener.then(|| Arc::new(HookServer::start().unwrap()));
            let spawner = spawner(&launch, inherited_env(), tracker.clone(), hooks);
            let (tx, rx) = mpsc::channel();

            let mut process = spawner
                .spawn(
                    cwd.path(),
                    &SessionId("s".into()),
                    false,
                    Box::new(TrackerSink(tracker.clone(), Mutex::new(tx))),
                )
                .expect("spawned");
            hook(&tracker, "UserPromptSubmit");
            out.0.lock().unwrap().clear();
            process.close();

            rx.recv_timeout(Duration::from_secs(3)).expect("exited");
            let sent = out.0.lock().unwrap().clone();
            assert_eq!(sent.len(), 1, "listener {listener}: {sent:?}");
            assert!(sent[0].starts_with(r#"{"exited":"#), "{sent:?}");
        }
    }

    #[test]
    fn channel_sink_sends_the_final_status_before_exited() {
        let sent = Arc::new(Mutex::new(Vec::new()));
        let log = sent.clone();
        let channel = Channel::new(move |body| {
            if let InvokeResponseBody::Json(json) = body {
                log.lock().unwrap().push(json);
            }
            Ok(())
        });
        let tracker = Arc::new(StatusTracker::new(
            "/w".into(),
            Box::new(ChannelStatus(channel.clone())),
            (80, 24),
            1,
        ));
        let sink = ChannelSink { channel, tracker };

        sink.exited(Some(0));

        let sent = sent.lock().unwrap();
        assert_eq!(sent.len(), 2, "{sent:?}");
        let status: serde_json::Value = serde_json::from_str(&sent[0]).unwrap();
        assert_eq!(status["status"]["state"], "Ended");
        assert_eq!(sent[1], r#"{"exited":0}"#);
    }

    /// FR-029: a child that stops reading input must not keep close from ending it.
    #[cfg(unix)]
    #[test]
    fn close_ends_a_session_whose_writer_is_stuck() {
        struct Sink(Arc<Mutex<Vec<u8>>>);
        impl OutputSink for Sink {
            fn output(&self, chunk: Vec<u8>) {
                self.0.lock().unwrap().extend(chunk);
            }
            fn exited(&self, _code: Option<i32>) {}
        }

        let dir = tempfile::tempdir().unwrap();
        let out = Arc::new(Mutex::new(Vec::new()));
        let spec = SpawnSpec {
            program: "/bin/sh".into(),
            args: vec![
                "-c".into(),
                "stty raw -echo; printf 'pid=%s;' $$; exec sleep 1000".into(),
            ],
            cwd: dir.path().into(),
            env: vec![],
            cols: 80,
            rows: 24,
        };
        let session = PtySession::spawn(spec, Box::new(Sink(out.clone()))).unwrap();
        let killer = session.killer();
        let mut queued = QueuedProcess::new(Box::new(session), Some(killer));

        let pgid = {
            let end = Instant::now() + Duration::from_secs(3);
            loop {
                let text = String::from_utf8_lossy(&out.lock().unwrap()).into_owned();
                if let Some(pid) = text
                    .split_once("pid=")
                    .and_then(|(_, rest)| rest.split_once(';'))
                    .and_then(|(pid, _)| pid.parse::<libc::pid_t>().ok())
                {
                    break pid;
                }
                assert!(Instant::now() < end, "no pid in {text:?}");
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        queued.write(&vec![b'x'; 256 * 1024]).unwrap();
        queued.write(b"more").unwrap();
        std::thread::sleep(Duration::from_millis(200));

        let start = Instant::now();
        queued.close();

        assert!(
            start.elapsed() < Duration::from_secs(3),
            "{:?}",
            start.elapsed()
        );
        let rc = unsafe { libc::kill(-pgid, 0) };
        assert_eq!(rc, -1, "group {pgid} still alive");
        assert_eq!(io::Error::last_os_error().raw_os_error(), Some(libc::ESRCH));
    }

    mod chat {
        use super::*;
        use crate::transcript::expected_path;
        use serde_json::{Value, json};
        use std::io::Write;

        fn prompt_line(uuid: &str, text: &str) -> String {
            json!({"type": "user", "uuid": uuid, "message": {"role": "user", "content": text}})
                .to_string()
                + "\n"
        }

        fn prompt(uuid: &str, text: &str) -> Value {
            json!({"kind": "prompt", "key": format!("{uuid}:0"), "text": text})
        }

        fn append(path: &Path, text: &str) {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap();
            file.write_all(text.as_bytes()).unwrap();
        }

        /// `{"chat"}` and `{"session"}` messages sent so far.
        fn feed(out: &Outbox) -> Vec<Value> {
            out.0
                .lock()
                .unwrap()
                .iter()
                .map(|j| serde_json::from_str::<Value>(j).unwrap())
                .filter(|m| m.get("chat").is_some() || m.get("session").is_some())
                .collect()
        }

        fn wait_feed(out: &Outbox, n: usize) -> Vec<Value> {
            let end = Instant::now() + Duration::from_secs(3);
            loop {
                let sent = feed(out);
                if sent.len() >= n {
                    return sent;
                }
                assert!(Instant::now() < end, "{n} messages expected, got {sent:?}");
                std::thread::sleep(Duration::from_millis(5));
            }
        }

        /// Long enough for a running tail thread to have polled twice more.
        fn quiet() {
            std::thread::sleep(crate::transcript::POLL_INTERVAL * 2 + Duration::from_millis(100));
        }

        fn reset(items: Vec<Value>) -> Value {
            json!({"chat": {"reset": true, "items": items}})
        }

        struct Pane {
            out: Outbox,
            hooks: PaneHooks,
            chat: Arc<PaneChat>,
        }

        fn pane(projects: &Path, cwd: &Path, session: &str) -> Pane {
            let out = Outbox::default();
            let tracker = tracker(&out);
            let chat = Arc::new(PaneChat::new(
                projects,
                cwd,
                session,
                Arc::new(out.clone()),
                tracker.clone(),
            ));
            let hooks = PaneHooks {
                tracker,
                follower: Arc::new(SessionFollower::new(session.into(), Arc::new(out.clone()))),
                chat: Some(chat.clone()),
                activity: Arc::new(PaneActivity::new(cwd, Arc::new(out.clone()))),
                book: book_run(),
                counting: Mutex::new(()),
                desk: Arc::new(PermissionDesk::new(Path::new("/w"), Arc::new(Outbox::default()))),
            };
            chat.start();
            Pane { out, hooks, chat }
        }

        #[cfg(unix)]
        #[test]
        fn a_spawned_pane_first_sends_a_chat_reset() {
            let bin = tempfile::tempdir().unwrap();
            let cwd = tempfile::tempdir().unwrap();
            let projects = tempfile::tempdir().unwrap();
            let launch = fake_claude(bin.path(), "printf ready", 0);
            let out = Outbox::default();
            let mut spawner = spawner(&launch, vec![], tracker(&Outbox::default()), None);
            spawner.session_out = Arc::new(out.clone());
            spawner.projects_dir = Some(projects.path().into());
            let (tx, _rx) = mpsc::channel();

            let mut process = spawner
                .spawn(
                    cwd.path(),
                    &SessionId("s1".into()),
                    false,
                    Box::new(ExitSink(Arc::default(), Mutex::new(tx))),
                )
                .expect("spawned");

            assert_eq!(wait_feed(&out, 1)[0], reset(vec![]));
            process.close();
        }

        #[cfg(unix)]
        #[test]
        fn a_pane_without_a_projects_dir_sends_unreadable_once() {
            let bin = tempfile::tempdir().unwrap();
            let cwd = tempfile::tempdir().unwrap();
            let launch = fake_claude(bin.path(), "printf ready", 0);
            let out = Outbox::default();
            let mut spawner = spawner(&launch, vec![], tracker(&Outbox::default()), None);
            spawner.session_out = Arc::new(out.clone());
            let (tx, _rx) = mpsc::channel();

            let mut process = spawner
                .spawn(
                    cwd.path(),
                    &SessionId("s1".into()),
                    false,
                    Box::new(ExitSink(Arc::default(), Mutex::new(tx))),
                )
                .expect("spawned");
            quiet();

            assert_eq!(feed(&out), [json!({"chat": {"unreadable": true}})]);
            process.close();
        }

        #[cfg(unix)]
        #[test]
        fn closing_the_pane_stops_the_chat_thread() {
            let bin = tempfile::tempdir().unwrap();
            let cwd = tempfile::tempdir().unwrap();
            let projects = tempfile::tempdir().unwrap();
            let file = expected_path(projects.path(), cwd.path(), "s1");
            append(&file, &prompt_line("a", "một"));
            let launch = fake_claude(bin.path(), "printf ready", 0);
            let out = Outbox::default();
            let server = Arc::new(HookServer::start().unwrap());
            let mut spawner = spawner(&launch, vec![], tracker(&Outbox::default()), Some(server));
            spawner.session_out = Arc::new(out.clone());
            spawner.projects_dir = Some(projects.path().into());
            let (tx, _rx) = mpsc::channel();

            let mut process = spawner
                .spawn(
                    cwd.path(),
                    &SessionId("s1".into()),
                    false,
                    Box::new(ExitSink(Arc::default(), Mutex::new(tx))),
                )
                .expect("spawned");
            assert_eq!(wait_feed(&out, 1), [reset(vec![prompt("a", "một")])]);
            process.close();
            append(&file, &prompt_line("b", "hai"));
            quiet();

            assert_eq!(feed(&out), [reset(vec![prompt("a", "một")])]);
        }

        #[test]
        fn a_failed_spawn_sends_no_chat() {
            let dir = tempfile::tempdir().unwrap();
            let projects = tempfile::tempdir().unwrap();
            let launch = Launch {
                claude: Some(dir.path().join("missing-claude")),
                path: String::new(),
            };
            let out = Outbox::default();
            let mut spawner = spawner(&launch, vec![], tracker(&Outbox::default()), None);
            spawner.session_out = Arc::new(out.clone());
            spawner.projects_dir = Some(projects.path().into());
            let (tx, _rx) = mpsc::channel();

            assert!(
                spawner
                    .spawn(
                        dir.path(),
                        &SessionId("s".into()),
                        false,
                        Box::new(ExitSink(Arc::default(), Mutex::new(tx)))
                    )
                    .is_none()
            );
            quiet();
            assert_eq!(feed(&out), Vec::<Value>::new());
        }

        fn states(out: &Outbox) -> Vec<String> {
            out.0
                .lock()
                .unwrap()
                .iter()
                .filter_map(|j| {
                    let m: Value = serde_json::from_str(j).unwrap();
                    m["status"]["state"].as_str().map(String::from)
                })
                .collect()
        }

        #[test]
        fn an_interrupt_in_the_transcript_ends_a_running_turn() {
            let projects = tempfile::tempdir().unwrap();
            let cwd = Path::new("/work/app");
            let pane = pane(projects.path(), cwd, "s1");
            assert_eq!(wait_feed(&pane.out, 1), [reset(vec![])]);
            pane.hooks
                .hook(json!({"hook_event_name": "UserPromptSubmit", "session_id": "s1"}));
            assert_eq!(states(&pane.out), ["Running"]);

            let interrupt = json!({"type": "user", "uuid": "b", "message": {"role": "user",
                "content": [{"type": "text", "text": "[Request interrupted by user]"}]}});
            append(
                &expected_path(projects.path(), cwd, "s1"),
                &(interrupt.to_string() + "\n"),
            );

            let end = Instant::now() + Duration::from_secs(2);
            while states(&pane.out).len() < 2 {
                assert!(Instant::now() < end, "still {:?}", states(&pane.out));
                std::thread::sleep(Duration::from_millis(5));
            }
            assert_eq!(states(&pane.out), ["Running", "Done"]);
            pane.chat.stop();
        }

        #[test]
        fn the_pane_process_names_the_transcript_its_chat_reads() {
            let projects = tempfile::tempdir().unwrap();
            let elsewhere = tempfile::tempdir().unwrap();
            let cwd = Path::new("/work/app");
            let pane = pane(projects.path(), cwd, "s1");
            let process = TrackedProcess::new(
                QueuedProcess::new(Box::new(Recorder(Arc::default())), None),
                tracker(&Outbox::default()),
                Arc::new(SessionFollower::new("s1".into(), Arc::new(Outbox::default()))),
                None,
                Some(pane.chat.clone()),
            );
            assert_eq!(process.transcript(), Some(expected_path(projects.path(), cwd, "s1")));

            let moved = elsewhere.path().join("s1.jsonl");
            pane.hooks.hook(json!({"hook_event_name": "SessionStart", "session_id": "s1",
                "transcript_path": moved}));
            assert_eq!(process.transcript(), Some(moved));
            assert_eq!(tracked(Arc::default(), tracker(&Outbox::default())).transcript(), None);
        }

        #[test]
        fn a_hook_transcript_path_moves_the_tail() {
            let projects = tempfile::tempdir().unwrap();
            let elsewhere = tempfile::tempdir().unwrap();
            let other = elsewhere.path().join("s1.jsonl");
            append(&other, &prompt_line("a", "một"));
            let pane = pane(projects.path(), Path::new("/work/app"), "s1");
            assert_eq!(wait_feed(&pane.out, 1), [reset(vec![])]);

            pane.hooks.hook(json!({
                "hook_event_name": "SessionStart",
                "session_id": "s1",
                "transcript_path": other,
            }));

            assert_eq!(
                wait_feed(&pane.out, 2),
                [reset(vec![]), reset(vec![prompt("a", "một")])]
            );
            pane.chat.stop();
        }

        #[test]
        fn a_new_session_sends_session_then_a_reset_from_its_file_and_leaves_the_old_one() {
            let projects = tempfile::tempdir().unwrap();
            let cwd = Path::new("/work/app");
            let old = expected_path(projects.path(), cwd, "s1");
            let new = expected_path(projects.path(), cwd, "s2");
            append(&old, &prompt_line("a", "cũ"));
            append(&new, &prompt_line("b", "mới"));
            let pane = pane(projects.path(), cwd, "s1");
            assert_eq!(wait_feed(&pane.out, 1), [reset(vec![prompt("a", "cũ")])]);

            pane.hooks.hook(json!({
                "hook_event_name": "SessionStart",
                "session_id": "s2",
                "source": "clear",
                "transcript_path": new,
            }));
            // Late, names the old session and its file.
            pane.hooks.hook(json!({
                "hook_event_name": "SessionEnd",
                "session_id": "s1",
                "transcript_path": old,
            }));
            let sent = wait_feed(&pane.out, 3);
            append(&old, &prompt_line("c", "cũ nữa"));
            quiet();

            assert_eq!(
                feed(&pane.out),
                [
                    reset(vec![prompt("a", "cũ")]),
                    json!({"session": "s2"}),
                    reset(vec![prompt("b", "mới")]),
                ],
                "{sent:?}"
            );
            pane.chat.stop();
        }

        #[test]
        fn a_new_session_without_a_transcript_path_moves_to_its_expected_file() {
            let projects = tempfile::tempdir().unwrap();
            let cwd = Path::new("/work/app");
            append(
                &expected_path(projects.path(), cwd, "s2"),
                &prompt_line("b", "mới"),
            );
            let pane = pane(projects.path(), cwd, "s1");
            assert_eq!(wait_feed(&pane.out, 1), [reset(vec![])]);

            pane.hooks
                .hook(json!({"hook_event_name": "UserPromptSubmit", "session_id": "s2"}));

            assert_eq!(
                wait_feed(&pane.out, 3),
                [
                    reset(vec![]),
                    json!({"session": "s2"}),
                    reset(vec![prompt("b", "mới")]),
                ]
            );
            pane.chat.stop();
        }

        #[test]
        fn a_long_first_read_arrives_as_a_reset_of_500_and_appends() {
            let projects = tempfile::tempdir().unwrap();
            let cwd = Path::new("/work/app");
            let lines: String = (0..1200)
                .map(|i| prompt_line(&format!("u{i}"), &format!("p{i}")))
                .collect();
            append(&expected_path(projects.path(), cwd, "s1"), &lines);

            let pane = pane(projects.path(), cwd, "s1");
            let sent = wait_feed(&pane.out, 3);
            pane.chat.stop();

            let sizes: Vec<(bool, usize)> = sent
                .iter()
                .map(|m| {
                    (
                        m["chat"].get("reset").is_some(),
                        m["chat"]["items"].as_array().unwrap().len(),
                    )
                })
                .collect();
            assert_eq!(sizes, [(true, 500), (false, 500), (false, 200)]);
            assert_eq!(sent[0]["chat"]["reset"], true);
            assert_eq!(sent[1]["chat"]["items"][0], prompt("u500", "p500"));
            assert_eq!(sent[2]["chat"]["items"][199], prompt("u1199", "p1199"));
        }

        #[test]
        fn an_unreadable_transcript_sends_unreadable() {
            let projects = tempfile::tempdir().unwrap();
            let cwd = Path::new("/work/app");
            std::fs::create_dir_all(expected_path(projects.path(), cwd, "s1")).unwrap();

            let pane = pane(projects.path(), cwd, "s1");

            assert_eq!(
                wait_feed(&pane.out, 1),
                [json!({"chat": {"unreadable": true}})]
            );
            pane.chat.stop();
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn passwd_shell_is_an_absolute_path() {
        let shell = passwd_shell().expect("current user has a login shell");
        assert!(shell.starts_with('/'), "{shell}");
    }
}
