use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use crate::pty::{OutputSink, PaneProcess};
use crate::workspace::{OpenPanes, WorkspaceId, WorkspaceView};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct PaneId(pub String);

impl PaneId {
    /// The Home Terminal's shell; a pane id is never this, so it cannot clash with a pane's shell.
    pub fn home() -> Self {
        PaneId("home".into())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
pub struct SessionId(pub String);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    WorkspaceMissing,
    WorkspaceNotFound,
    /// A pane is already running the session asked to resume.
    AlreadyOpen(PaneId),
    /// The session last ran with Code Mode on and Code Mode is now off (SRS-FR-182).
    CodeModeOff,
    PaneNotFound,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Start {
    New(SessionId),
    Resume(SessionId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidSessionId;

/// Only a UUID may reach the command line, so an id can never be read as a flag.
pub fn resume_id(raw: &str) -> Result<SessionId, InvalidSessionId> {
    uuid::Uuid::parse_str(raw)
        .map(|id| SessionId(id.to_string()))
        .map_err(|_| InvalidSessionId)
}

/// The pane runs another session than the one asked for.
#[derive(Debug)]
pub struct WrongSession;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opened {
    pub pane_id: PaneId,
    pub session_id: SessionId,
    pub started: bool,
}

pub trait Spawner {
    /// None = claude could not be found/started; Some = running process.
    fn spawn(
        &self,
        cwd: &Path,
        session_id: &SessionId,
        resume: bool,
        sink: Box<dyn OutputSink>,
    ) -> Option<Box<dyn PaneProcess>>;

    /// Refuses a start before a pane is registered for it.
    fn preflight(&self, _session_id: &SessionId, _resume: bool) -> Result<(), OpenError> {
        Ok(())
    }
}

impl Pane {
    fn current_session(&self) -> SessionId {
        self.process
            .as_ref()
            .and_then(|p| p.session())
            .map_or_else(|| self.session.clone(), SessionId)
    }
}

struct Pane {
    workspace: WorkspaceId,
    session: SessionId,
    /// None when claude could not be started; the pane stays until the UI closes it.
    process: Option<Box<dyn PaneProcess>>,
    /// Set when the process exits; the pane stays until the UI closes it.
    ended: Arc<AtomicBool>,
}

/// The flag is set before forwarding so a pane the UI has already seen end no longer blocks a resume (`AlreadyOpen`).
pub(crate) struct EndSink {
    pub(crate) ended: Arc<AtomicBool>,
    pub(crate) inner: Box<dyn OutputSink>,
}

impl OutputSink for EndSink {
    fn output(&self, chunk: Vec<u8>) {
        self.inner.output(chunk);
    }

    fn exited(&self, code: Option<i32>) {
        self.ended.store(true, Ordering::SeqCst);
        self.inner.exited(code);
    }
}

impl Pane {
    fn is_running(&self) -> bool {
        self.process.is_some() && !self.ended.load(Ordering::SeqCst)
    }
}

#[derive(Default)]
pub struct PaneRegistry {
    panes: HashMap<PaneId, Pane>,
}

impl PaneRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(
        &mut self,
        pane_id: PaneId,
        workspace: &WorkspaceView,
        start: Start,
        spawner: &dyn Spawner,
        sink: Box<dyn OutputSink>,
    ) -> Result<Opened, OpenError> {
        if workspace.missing {
            return Err(OpenError::WorkspaceMissing);
        }
        let (session_id, resume) = match start {
            Start::New(id) => (id, false),
            Start::Resume(id) => {
                self.refuse_running(&id)?;
                (id, true)
            }
        };
        spawner.preflight(&session_id, resume)?;
        let ended = Arc::new(AtomicBool::new(false));
        let sink = Box::new(EndSink {
            ended: ended.clone(),
            inner: sink,
        });
        let process = spawner.spawn(&workspace.path, &session_id, resume, sink);
        let started = process.is_some();
        self.panes.insert(
            pane_id.clone(),
            Pane {
                workspace: workspace.id.clone(),
                session: session_id.clone(),
                process,
                ended,
            },
        );
        Ok(Opened {
            pane_id,
            session_id,
            started,
        })
    }

    /// Registers a pane without a process, so a session that stopped keeps its place: its
    /// shell can run and its workspace cannot be removed. A pane already there stays as it is.
    pub fn hold(&mut self, pane: PaneId, workspace: WorkspaceId, session: SessionId) {
        self.panes.entry(pane).or_insert_with(|| Pane {
            workspace,
            session,
            process: None,
            ended: Arc::default(),
        });
    }

    /// Starts a session in a pane that has no running process. Hands back whether it started,
    /// and the process it replaced for the caller to close outside the lock.
    pub fn reopen(
        &mut self,
        pane: &PaneId,
        workspace: &WorkspaceView,
        start: Start,
        spawner: &dyn Spawner,
        sink: Box<dyn OutputSink>,
    ) -> Result<(bool, Option<Box<dyn PaneProcess>>), OpenError> {
        if workspace.missing {
            return Err(OpenError::WorkspaceMissing);
        }
        let (session, resume) = match start {
            Start::New(id) => (id, false),
            Start::Resume(id) => (id, true),
        };
        match self.panes.get(pane) {
            None => return Err(OpenError::PaneNotFound),
            Some(open) if open.is_running() => return Err(OpenError::AlreadyOpen(pane.clone())),
            Some(_) => self.refuse_running(&session)?,
        }
        spawner.preflight(&session, resume)?;
        let ended = Arc::new(AtomicBool::new(false));
        let sink = Box::new(EndSink {
            ended: ended.clone(),
            inner: sink,
        });
        let Some(process) = spawner.spawn(&workspace.path, &session, resume, sink) else {
            return Ok((false, None));
        };
        let replaced = self.panes.insert(
            pane.clone(),
            Pane {
                workspace: workspace.id.clone(),
                session,
                process: Some(process),
                ended,
            },
        );
        Ok((true, replaced.and_then(|p| p.process)))
    }

    fn refuse_running(&self, session: &SessionId) -> Result<(), OpenError> {
        let running = |p: &Pane| p.session == *session && p.is_running();
        match self.panes.iter().find(|(_, p)| running(p)) {
            Some((pane, _)) => Err(OpenError::AlreadyOpen(pane.clone())),
            None => Ok(()),
        }
    }

    pub fn write(&mut self, pane: &PaneId, data: &[u8]) -> io::Result<()> {
        self.process(pane)?.write(data)
    }

    pub fn input(&mut self, pane: &PaneId) -> Option<std::sync::Arc<crate::pane_input::PaneInput>> {
        self.process(pane).ok()?.input()
    }

    pub fn transcript(&mut self, pane: &PaneId) -> Option<std::path::PathBuf> {
        self.process(pane).ok()?.transcript()
    }

    pub fn desk(&mut self, pane: &PaneId) -> Option<std::sync::Arc<crate::permission::PermissionDesk>> {
        self.process(pane).ok()?.desk()
    }

    pub fn resize(&mut self, pane: &PaneId, cols: u16, rows: u16) -> io::Result<()> {
        self.process(pane)?.resize(cols, rows)
    }

    /// Forgets the pane and hands back its process, so the caller can close it
    /// (which may block) outside any lock around the registry.
    pub fn take(&mut self, pane: &PaneId) -> Option<Box<dyn PaneProcess>> {
        self.panes.remove(pane)?.process
    }

    /// Like `take`, but only when the pane runs that session; otherwise the pane stays.
    pub fn take_for_session(
        &mut self,
        pane: &PaneId,
        session: &SessionId,
    ) -> Result<Option<Box<dyn PaneProcess>>, WrongSession> {
        match self.panes.get(pane) {
            Some(open) if open.current_session() != *session => Err(WrongSession),
            _ => Ok(self.take(pane)),
        }
    }

    /// Closes the process if any and forgets the pane; an unknown id is a no-op.
    pub fn close(&mut self, pane: &PaneId) {
        if let Some(mut process) = self.take(pane) {
            process.close();
        }
    }

    pub fn take_all(&mut self) -> Vec<Box<dyn PaneProcess>> {
        self.panes
            .drain()
            .filter_map(|(_, pane)| pane.process)
            .collect()
    }

    pub fn close_all(&mut self) {
        close_in_parallel(self.take_all());
    }

    /// Process id of every pane whose process started.
    pub fn pids(&self) -> Vec<(PaneId, u32)> {
        self.panes
            .iter()
            .filter_map(|(id, pane)| Some((id.clone(), pane.process.as_ref()?.pid()?)))
            .collect()
    }

    pub fn is_running(&self, pane: &PaneId) -> bool {
        self.panes.get(pane).is_some_and(Pane::is_running)
    }

    pub fn session_of(&self, pane: &PaneId) -> Option<SessionId> {
        self.panes.get(pane).map(Pane::current_session)
    }

    pub fn workspace_of(&self, pane: &PaneId) -> Option<WorkspaceId> {
        self.panes.get(pane).map(|p| p.workspace.clone())
    }

    fn process(&mut self, pane: &PaneId) -> io::Result<&mut Box<dyn PaneProcess>> {
        self.panes
            .get_mut(pane)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "unknown pane"))?
            .process
            .as_mut()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "pane was not started"))
    }
}

impl OpenPanes for PaneRegistry {
    fn has_open_panes(&self, id: &WorkspaceId) -> bool {
        self.panes.values().any(|p| p.workspace == *id)
    }
}

/// Each close can take up to ~2 s, so they run side by side.
pub fn close_in_parallel(processes: Vec<Box<dyn PaneProcess>>) {
    std::thread::scope(|scope| {
        for mut process in processes {
            scope.spawn(move || process.close());
        }
    });
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum Call {
        Write(Vec<u8>),
        Resize(u16, u16),
        Close,
    }

    type Log = Arc<Mutex<Vec<Call>>>;

    struct FakeProcess(Log, Option<String>);

    impl PaneProcess for FakeProcess {
        fn session(&self) -> Option<String> {
            self.1.clone()
        }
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

    struct NullSink;
    impl OutputSink for NullSink {
        fn output(&self, _chunk: Vec<u8>) {}
        fn exited(&self, _code: Option<i32>) {}
    }

    /// Records each spawn and hands out a fake process with its own call log.
    struct FakeSpawner {
        starts: bool,
        spawns: RefCell<Vec<(PathBuf, SessionId)>>,
        resumes: RefCell<Vec<bool>>,
        sinks: RefCell<Vec<Box<dyn OutputSink>>>,
        logs: RefCell<Vec<Log>>,
        /// The session id its processes report, as after a `/clear`.
        reports: RefCell<Option<String>>,
        refuse: Option<OpenError>,
    }

    impl FakeSpawner {
        fn new(starts: bool) -> Self {
            FakeSpawner {
                starts,
                spawns: RefCell::default(),
                resumes: RefCell::default(),
                sinks: RefCell::default(),
                logs: RefCell::default(),
                reports: RefCell::default(),
                refuse: None,
            }
        }

        fn log(&self, index: usize) -> Vec<Call> {
            self.logs.borrow()[index].lock().unwrap().clone()
        }

        fn exit(&self, index: usize) {
            self.sinks.borrow()[index].exited(Some(0));
        }
    }

    impl Spawner for FakeSpawner {
        fn preflight(&self, _session_id: &SessionId, resume: bool) -> Result<(), OpenError> {
            match (&self.refuse, resume) {
                (Some(e), true) => Err(e.clone()),
                _ => Ok(()),
            }
        }

        fn spawn(
            &self,
            cwd: &Path,
            session_id: &SessionId,
            resume: bool,
            sink: Box<dyn OutputSink>,
        ) -> Option<Box<dyn PaneProcess>> {
            self.spawns
                .borrow_mut()
                .push((cwd.to_path_buf(), session_id.clone()));
            self.resumes.borrow_mut().push(resume);
            self.sinks.borrow_mut().push(sink);
            if !self.starts {
                return None;
            }
            let log = Log::default();
            self.logs.borrow_mut().push(log.clone());
            Some(Box::new(FakeProcess(log, self.reports.borrow().clone())))
        }
    }

    fn workspace(path: &str, missing: bool) -> WorkspaceView {
        WorkspaceView {
            id: WorkspaceId(path.into()),
            name: path.rsplit('/').next().unwrap().into(),
            path: PathBuf::from(path),
            missing,
        }
    }

    #[test]
    fn a_refused_resume_spawns_nothing_and_registers_no_pane() {
        let mut reg = PaneRegistry::new();
        let ws = workspace("/w", false);
        let mut spawner = FakeSpawner::new(true);
        spawner.refuse = Some(OpenError::CodeModeOff);

        let result = reg.open(
            PaneId(new_id()),
            &ws,
            Start::Resume(SessionId("s1".into())),
            &spawner,
            Box::new(NullSink),
        );

        assert_eq!(result, Err(OpenError::CodeModeOff));
        assert!(spawner.spawns.borrow().is_empty());
        assert!(reg.panes.is_empty());
    }

    fn open(reg: &mut PaneRegistry, ws: &WorkspaceView, spawner: &FakeSpawner) -> Opened {
        let start = Start::New(SessionId(new_id()));
        reg.open(PaneId(new_id()), ws, start, spawner, Box::new(NullSink))
            .unwrap()
    }

    #[test]
    fn open_in_a_missing_workspace_fails_without_spawning() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let ws = workspace("/w/gone", true);

        let start = Start::New(SessionId(new_id()));
        let result = reg.open(PaneId(new_id()), &ws, start, &spawner, Box::new(NullSink));

        assert_eq!(result, Err(OpenError::WorkspaceMissing));
        assert!(spawner.spawns.borrow().is_empty());
        assert!(!reg.has_open_panes(&ws.id));
    }

    #[test]
    fn open_spawns_in_the_workspace_and_marks_only_it_busy() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let a = workspace("/w/a", false);
        let b = workspace("/w/b", false);

        let opened = open(&mut reg, &a, &spawner);

        assert!(opened.started);
        assert_eq!(
            spawner.spawns.borrow().as_slice(),
            [(PathBuf::from("/w/a"), opened.session_id.clone())]
        );
        assert_eq!(reg.session_of(&opened.pane_id), Some(opened.session_id));
        assert!(reg.has_open_panes(&a.id));
        assert!(!reg.has_open_panes(&b.id));
    }

    #[test]
    fn write_and_resize_reach_the_process() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let opened = open(&mut reg, &workspace("/w/a", false), &spawner);

        reg.write(&opened.pane_id, b"hi").unwrap();
        reg.resize(&opened.pane_id, 120, 40).unwrap();

        assert_eq!(
            spawner.log(0),
            [Call::Write(b"hi".to_vec()), Call::Resize(120, 40)]
        );
    }

    #[test]
    fn write_to_an_unknown_pane_is_not_found() {
        let mut reg = PaneRegistry::new();
        let unknown = PaneId("nope".into());
        assert_eq!(
            reg.write(&unknown, b"x").unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert_eq!(
            reg.resize(&unknown, 1, 1).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }

    #[test]
    fn close_ends_the_process_and_frees_the_workspace() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let a = workspace("/w/a", false);
        let opened = open(&mut reg, &a, &spawner);

        reg.close(&opened.pane_id);

        assert_eq!(spawner.log(0), [Call::Close]);
        assert!(!reg.has_open_panes(&a.id));
        assert_eq!(reg.session_of(&opened.pane_id), None);
        reg.close(&opened.pane_id);
        assert_eq!(spawner.log(0), [Call::Close]);
    }

    #[test]
    fn workspace_of_names_the_workspace_of_a_listed_pane_only() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let a = workspace("/w/a", false);
        let opened = open(&mut reg, &a, &spawner);

        assert_eq!(reg.workspace_of(&opened.pane_id), Some(a.id));
        assert_eq!(reg.workspace_of(&PaneId("nope".into())), None);
        reg.take(&opened.pane_id);
        assert_eq!(reg.workspace_of(&opened.pane_id), None);
    }

    #[test]
    fn take_forgets_the_pane_without_closing_it() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let a = workspace("/w/a", false);
        let opened = open(&mut reg, &a, &spawner);

        let process = reg.take(&opened.pane_id);

        assert!(process.is_some());
        assert!(spawner.log(0).is_empty());
        assert!(!reg.has_open_panes(&a.id));
    }

    #[test]
    fn a_pane_follows_the_session_its_process_reports() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        *spawner.reports.borrow_mut() = Some("after-clear".into());
        let opened = open(&mut reg, &workspace("/w/a", false), &spawner);
        let moved = SessionId("after-clear".into());

        assert_eq!(reg.session_of(&opened.pane_id), Some(moved.clone()));
        assert!(matches!(reg.take_for_session(&opened.pane_id, &opened.session_id), Err(WrongSession)));
        assert!(reg.take_for_session(&opened.pane_id, &moved).unwrap().is_some());
    }

    #[test]
    fn take_for_session_hands_over_only_the_pane_of_that_session() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let a = workspace("/w/a", false);
        let opened = open(&mut reg, &a, &spawner);

        let wrong = reg.take_for_session(&opened.pane_id, &SessionId("someone-else".into()));
        assert!(wrong.is_err());
        assert!(reg.has_open_panes(&a.id));

        let process = reg
            .take_for_session(&opened.pane_id, &opened.session_id)
            .unwrap();
        assert!(process.is_some());
        assert!(spawner.log(0).is_empty());
        assert!(!reg.has_open_panes(&a.id));
    }

    #[test]
    fn a_pane_that_failed_to_start_is_still_listed() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(false);
        let a = workspace("/w/a", false);

        let opened = open(&mut reg, &a, &spawner);

        assert!(!opened.started);
        assert!(reg.has_open_panes(&a.id));
        assert_eq!(
            reg.write(&opened.pane_id, b"x").unwrap_err().kind(),
            io::ErrorKind::NotConnected
        );
        assert!(reg.take(&opened.pane_id).is_none());
        assert!(!reg.has_open_panes(&a.id));
    }

    #[test]
    fn close_all_closes_every_process() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let a = workspace("/w/a", false);
        let b = workspace("/w/b", false);
        open(&mut reg, &a, &spawner);
        open(&mut reg, &a, &spawner);
        open(&mut reg, &b, &spawner);

        reg.close_all();

        for i in 0..3 {
            assert_eq!(spawner.log(i), [Call::Close], "process {i}");
        }
        assert!(!reg.has_open_panes(&a.id));
        assert!(!reg.has_open_panes(&b.id));
    }

    fn hold(reg: &mut PaneRegistry, ws: &WorkspaceView) -> PaneId {
        let pane = PaneId(new_id());
        reg.hold(pane.clone(), ws.id.clone(), SessionId(SID.into()));
        pane
    }

    fn reopen(
        reg: &mut PaneRegistry,
        pane: &PaneId,
        ws: &WorkspaceView,
        spawner: &FakeSpawner,
    ) -> Result<(bool, Option<Box<dyn PaneProcess>>), OpenError> {
        let start = Start::Resume(SessionId(SID.into()));
        reg.reopen(pane, ws, start, spawner, Box::new(NullSink))
    }

    #[test]
    fn a_held_pane_keeps_its_workspace_and_session_without_a_process() {
        let mut reg = PaneRegistry::new();
        let ws = workspace("/w/gone", true);

        let pane = hold(&mut reg, &ws);

        assert!(reg.has_open_panes(&ws.id));
        assert_eq!(reg.workspace_of(&pane), Some(ws.id));
        assert_eq!(reg.session_of(&pane), Some(SessionId(SID.into())));
        assert_eq!(reg.write(&pane, b"x").unwrap_err().kind(), io::ErrorKind::NotConnected);
    }

    #[test]
    fn holding_a_running_pane_changes_nothing() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let ws = workspace("/w/a", false);
        let opened = open(&mut reg, &ws, &spawner);

        reg.hold(opened.pane_id.clone(), ws.id, SessionId(SID.into()));

        assert_eq!(reg.session_of(&opened.pane_id), Some(opened.session_id));
        assert!(reg.write(&opened.pane_id, b"x").is_ok());
    }

    #[test]
    fn reopen_resumes_the_session_in_the_same_pane() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let ws = workspace("/w/a", false);
        let pane = hold(&mut reg, &ws);

        let (started, replaced) = reopen(&mut reg, &pane, &ws, &spawner).unwrap();

        assert!(started && replaced.is_none());
        assert_eq!(
            spawner.spawns.borrow().as_slice(),
            [(PathBuf::from("/w/a"), SessionId(SID.into()))]
        );
        assert_eq!(*spawner.resumes.borrow(), [true]);
        reg.write(&pane, b"hi").unwrap();
        assert_eq!(spawner.log(0), [Call::Write(b"hi".to_vec())]);
    }

    #[test]
    fn reopen_after_an_exit_hands_back_the_ended_process() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let ws = workspace("/w/a", false);
        let first = resume(&mut reg, &ws, &spawner).unwrap();
        spawner.exit(0);

        let (started, replaced) = reopen(&mut reg, &first.pane_id, &ws, &spawner).unwrap();

        assert!(started);
        replaced.expect("the ended process").close();
        assert_eq!(spawner.log(0), [Call::Close]);
        reg.write(&first.pane_id, b"hi").unwrap();
        assert_eq!(spawner.log(1), [Call::Write(b"hi".to_vec())]);
    }

    #[test]
    fn reopen_is_refused_while_the_session_runs_here_or_in_another_pane() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let ws = workspace("/w/a", false);
        let pane = hold(&mut reg, &ws);
        let running = resume(&mut reg, &ws, &spawner).unwrap().pane_id;

        for target in [&running, &pane] {
            let refused = reopen(&mut reg, target, &ws, &spawner).err();
            assert_eq!(refused, Some(OpenError::AlreadyOpen(running.clone())));
        }
        assert_eq!(spawner.spawns.borrow().len(), 1);
    }

    #[test]
    fn a_reopen_that_cannot_start_leaves_the_pane_held() {
        let mut reg = PaneRegistry::new();
        let ws = workspace("/w/a", false);
        let pane = hold(&mut reg, &ws);
        let mut refusing = FakeSpawner::new(true);
        refusing.refuse = Some(OpenError::CodeModeOff);

        assert_eq!(reopen(&mut reg, &pane, &ws, &refusing).err(), Some(OpenError::CodeModeOff));
        let gone = workspace("/w/a", true);
        assert_eq!(reopen(&mut reg, &pane, &gone, &refusing).err(), Some(OpenError::WorkspaceMissing));
        assert!(refusing.spawns.borrow().is_empty());
        let (started, _) = reopen(&mut reg, &pane, &ws, &FakeSpawner::new(false)).unwrap();
        assert!(!started);

        assert!(reg.has_open_panes(&ws.id));
        assert!(reopen(&mut reg, &pane, &ws, &FakeSpawner::new(true)).unwrap().0);
    }

    #[test]
    fn reopen_of_an_unknown_pane_fails() {
        let mut reg = PaneRegistry::new();
        let ws = workspace("/w/a", false);
        let result = reopen(&mut reg, &PaneId("nope".into()), &ws, &FakeSpawner::new(true));
        assert_eq!(result.err(), Some(OpenError::PaneNotFound));
    }

    const SID: &str = "0b6f9a52-6c4e-4a39-9d6e-3f1f4f2a7c10";

    fn resume(
        reg: &mut PaneRegistry,
        ws: &WorkspaceView,
        spawner: &FakeSpawner,
    ) -> Result<Opened, OpenError> {
        reg.open(
            PaneId(new_id()),
            ws,
            Start::Resume(SessionId(SID.into())),
            spawner,
            Box::new(NullSink),
        )
    }

    #[test]
    fn resume_keeps_the_session_id_and_spawns_a_resume_in_the_workspace() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);

        let opened = resume(&mut reg, &workspace("/w/a", false), &spawner).unwrap();

        assert_eq!(opened.session_id, SessionId(SID.into()));
        assert!(opened.started);
        assert_eq!(
            spawner.spawns.borrow().as_slice(),
            [(PathBuf::from("/w/a"), SessionId(SID.into()))]
        );
        assert_eq!(*spawner.resumes.borrow(), [true]);
        assert_eq!(reg.session_of(&opened.pane_id), Some(SessionId(SID.into())));
    }

    #[test]
    fn a_new_open_is_not_a_resume() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);

        open(&mut reg, &workspace("/w/a", false), &spawner);

        assert_eq!(*spawner.resumes.borrow(), [false]);
    }

    #[test]
    fn resume_in_a_missing_workspace_fails_without_spawning() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);

        let result = resume(&mut reg, &workspace("/w/gone", true), &spawner);

        assert_eq!(result, Err(OpenError::WorkspaceMissing));
        assert!(spawner.spawns.borrow().is_empty());
    }

    #[test]
    fn resume_of_a_running_session_is_refused_without_spawning() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let ws = workspace("/w/a", false);
        let first = resume(&mut reg, &ws, &spawner).unwrap();

        let second = resume(&mut reg, &ws, &spawner);

        assert_eq!(second, Err(OpenError::AlreadyOpen(first.pane_id)));
        assert_eq!(spawner.spawns.borrow().len(), 1);
    }

    #[test]
    fn resume_is_allowed_again_after_the_pane_exited() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let ws = workspace("/w/a", false);
        let first = resume(&mut reg, &ws, &spawner).unwrap();

        spawner.exit(0);
        let second = resume(&mut reg, &ws, &spawner).unwrap();

        assert_ne!(second.pane_id, first.pane_id);
        assert_eq!(second.session_id, first.session_id);
        assert_eq!(spawner.spawns.borrow().len(), 2);
    }

    #[test]
    fn the_pane_is_marked_ended_before_the_exit_is_forwarded() {
        struct Probe(Arc<AtomicBool>, Arc<AtomicBool>);
        impl OutputSink for Probe {
            fn output(&self, _chunk: Vec<u8>) {}
            fn exited(&self, _code: Option<i32>) {
                self.1
                    .store(self.0.load(Ordering::SeqCst), Ordering::SeqCst);
            }
        }
        let ended = Arc::new(AtomicBool::new(false));
        let seen = Arc::new(AtomicBool::new(false));
        let sink = EndSink {
            ended: ended.clone(),
            inner: Box::new(Probe(ended, seen.clone())),
        };

        sink.exited(Some(0));

        assert!(seen.load(Ordering::SeqCst));
    }

    #[test]
    fn resume_is_allowed_again_after_the_pane_was_closed() {
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let ws = workspace("/w/a", false);
        let first = resume(&mut reg, &ws, &spawner).unwrap();

        reg.close(&first.pane_id);

        assert!(resume(&mut reg, &ws, &spawner).is_ok());
    }

    #[test]
    fn a_pane_that_never_started_does_not_block_a_resume() {
        let mut reg = PaneRegistry::new();
        let ws = workspace("/w/a", false);
        let broken = FakeSpawner::new(false);
        assert!(!resume(&mut reg, &ws, &broken).unwrap().started);

        let working = FakeSpawner::new(true);

        assert!(resume(&mut reg, &ws, &working).unwrap().started);
    }

    #[test]
    fn exit_reaches_the_inner_sink_unchanged() {
        struct Recording(Arc<Mutex<Vec<Option<i32>>>>);
        impl OutputSink for Recording {
            fn output(&self, _chunk: Vec<u8>) {}
            fn exited(&self, code: Option<i32>) {
                self.0.lock().unwrap().push(code);
            }
        }
        let mut reg = PaneRegistry::new();
        let spawner = FakeSpawner::new(true);
        let codes = Arc::new(Mutex::new(Vec::new()));
        reg.open(
            PaneId(new_id()),
            &workspace("/w/a", false),
            Start::New(SessionId(new_id())),
            &spawner,
            Box::new(Recording(codes.clone())),
        )
        .unwrap();

        spawner.sinks.borrow()[0].exited(Some(7));

        assert_eq!(*codes.lock().unwrap(), [Some(7)]);
    }

    #[test]
    fn resume_id_accepts_a_uuid_in_canonical_lower_case() {
        assert_eq!(resume_id(SID), Ok(SessionId(SID.into())));
        assert_eq!(resume_id(&SID.to_uppercase()), Ok(SessionId(SID.into())));
    }

    #[test]
    fn resume_id_rejects_anything_that_is_not_a_uuid() {
        for raw in [
            "",
            "--help",
            "../x",
            "/tmp/a.jsonl",
            &format!("{SID}x"),
            &format!("{SID} --fork-session"),
        ] {
            assert_eq!(resume_id(raw), Err(InvalidSessionId), "{raw:?}");
        }
    }

    #[test]
    fn ids_serialize_as_plain_strings() {
        assert_eq!(
            serde_json::to_string(&PaneId("p".into())).unwrap(),
            r#""p""#
        );
    }
}
