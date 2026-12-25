use std::path::Path;
use std::sync::{Arc, Mutex};

use tauri::State;

use crate::hooks::HookServer;
use crate::pane_commands::LaunchLookup;
use crate::panes::PaneRegistry;
use crate::shell::ShellRegistry;
use crate::workspace::{
    AddOutcome, DiskProbe, OpenPanes, RemoveError, WorkspaceId, WorkspaceList, WorkspaceStore,
    WorkspaceView, create_folder,
};

/// Lock order: `list` before `panes` before `shells` whenever more than one is held.
pub struct AppState {
    pub list: Mutex<WorkspaceList>,
    pub store: WorkspaceStore,
    pub settings: Arc<crate::settings::SettingsStore>,
    pub panes: Mutex<PaneRegistry>,
    pub book: Arc<crate::session_book::SessionBook>,
    pub profiles: Arc<crate::profiles::Profiles>,
    pub shells: Mutex<ShellRegistry>,
    pub launch: Arc<LaunchLookup>,
    /// None when the hook listener could not start; panes then run untracked.
    pub hooks: Option<Arc<HookServer>>,
    pub watchdog: Mutex<crate::watchdog::Watchdog>,
    /// Prompt File folder name to the pane that saved it; not persisted, so a restart forgets owners.
    pub prompt_owners: Mutex<std::collections::HashMap<String, String>>,
    pub usage: Arc<crate::usage::UsageBoard>,
}

#[tauri::command]
pub fn list_workspaces(state: State<'_, AppState>) -> Vec<WorkspaceView> {
    state.list.lock().unwrap().entries(&DiskProbe)
}

#[tauri::command]
pub fn add_workspace(path: String, state: State<'_, AppState>) -> Result<AddOutcome, String> {
    let path = Path::new(&path);
    validate_folder(path)?;
    let mut list = state.list.lock().unwrap();
    add_and_save(&mut list, &state.store, path)
}

/// Tạo folder con: makes `name` inside `parent` and adds it as a workspace (SRS-FR-228, SRS-FR-229).
#[tauri::command]
pub fn create_workspace_folder(
    parent: String,
    name: String,
    state: State<'_, AppState>,
) -> Result<AddOutcome, String> {
    let folder = make_folder(Path::new(&parent), &name)?;
    let mut list = state.list.lock().unwrap();
    add_and_save(&mut list, &state.store, &folder)
}

#[tauri::command]
pub fn remove_workspace(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let mut list = state.list.lock().unwrap();
    let panes = state.panes.lock().unwrap();
    remove_and_save(&mut list, &state.store, &WorkspaceId(id), &*panes)
}

fn validate_folder(path: &Path) -> Result<(), String> {
    if path.is_absolute() && path.is_dir() {
        Ok(())
    } else {
        Err("invalid_folder".to_string())
    }
}

// On a failed save the list is restored, so memory never diverges from disk.
fn add_and_save(
    list: &mut WorkspaceList,
    store: &WorkspaceStore,
    path: &Path,
) -> Result<AddOutcome, String> {
    let before = list.paths().to_vec();
    let outcome = list.add(path);
    if matches!(outcome, AddOutcome::Added(_))
        && let Err(e) = store.save(list)
    {
        *list = WorkspaceList::from_paths(before);
        return Err(e.to_string());
    }
    Ok(outcome)
}

#[cfg(test)]
fn create_and_add(
    list: &mut WorkspaceList,
    store: &WorkspaceStore,
    parent: &Path,
    name: &str,
) -> Result<AddOutcome, String> {
    let folder = make_folder(parent, name)?;
    add_and_save(list, store, &folder)
}

// Disk work stays outside the list lock, so a slow drive does not hold up the Sidebar.
fn make_folder(parent: &Path, name: &str) -> Result<std::path::PathBuf, String> {
    validate_folder(parent)?;
    create_folder(parent, name).map_err(|e| e.to_string())
}

fn remove_and_save(
    list: &mut WorkspaceList,
    store: &WorkspaceStore,
    id: &WorkspaceId,
    panes: &dyn OpenPanes,
) -> Result<(), String> {
    let before = list.paths().to_vec();
    list.remove(id, panes).map_err(|e| match e {
        RemoveError::HasOpenPanes => "has_open_panes".to_string(),
        RemoveError::NotFound => "not_found".to_string(),
    })?;
    if let Err(e) = store.save(list) {
        *list = WorkspaceList::from_paths(before);
        return Err(e.to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::NoPanes;
    use tempfile::{NamedTempFile, tempdir};

    // A store whose directory is a regular file, so every save fails.
    fn failing_store() -> (NamedTempFile, WorkspaceStore) {
        let f = NamedTempFile::new().unwrap();
        let store = WorkspaceStore::new(f.path().to_path_buf());
        (f, store)
    }

    #[test]
    fn failed_save_on_add_leaves_list_unchanged() {
        let (_f, store) = failing_store();
        let existing = tempdir().unwrap();
        let new = tempdir().unwrap();
        let mut list = WorkspaceList::from_paths(vec![existing.path().to_path_buf()]);
        assert!(add_and_save(&mut list, &store, new.path()).is_err());
        assert_eq!(list.paths(), [existing.path().to_path_buf()]);
    }

    #[test]
    fn duplicate_add_does_not_touch_disk() {
        let (_f, store) = failing_store();
        let existing = tempdir().unwrap();
        // Canonical, so the list recognises the folder (tmp is a symlink on macOS).
        let canonical = dunce::canonicalize(existing.path()).unwrap();
        let mut list = WorkspaceList::from_paths(vec![canonical]);
        let outcome = add_and_save(&mut list, &store, existing.path()).unwrap();
        assert!(matches!(outcome, AddOutcome::AlreadyPresent(_)));
    }

    #[test]
    fn create_and_add_makes_the_folder_and_saves_it_in_the_list() {
        let data = tempdir().unwrap();
        let store = WorkspaceStore::new(data.path().to_path_buf());
        let parent = tempdir().unwrap();
        let mut list = WorkspaceList::new();
        let outcome = create_and_add(&mut list, &store, parent.path(), "demo").unwrap();
        assert!(matches!(outcome, AddOutcome::Added(_)));
        let made = dunce::canonicalize(parent.path().join("demo")).unwrap();
        assert_eq!(list.paths(), [made.clone()]);
        assert_eq!(store.load().unwrap().paths(), [made]);
    }

    #[test]
    fn create_and_add_refuses_a_bad_name_or_parent_and_keeps_the_list() {
        let data = tempdir().unwrap();
        let store = WorkspaceStore::new(data.path().to_path_buf());
        let parent = tempdir().unwrap();
        let mut list = WorkspaceList::new();
        assert_eq!(
            create_and_add(&mut list, &store, parent.path(), "CON"),
            Err("reserved_name".to_string())
        );
        assert_eq!(
            create_and_add(&mut list, &store, Path::new("relative"), "demo"),
            Err("invalid_folder".to_string())
        );
        assert!(list.paths().is_empty());
    }

    #[test]
    fn validate_folder_accepts_existing_absolute_dir() {
        let dir = tempdir().unwrap();
        assert_eq!(validate_folder(dir.path()), Ok(()));
    }

    #[test]
    fn validate_folder_rejects_relative_missing_and_file() {
        let dir = tempdir().unwrap();
        let file = NamedTempFile::new().unwrap();
        let invalid = Err("invalid_folder".to_string());
        assert_eq!(validate_folder(Path::new("relative/dir")), invalid);
        assert_eq!(validate_folder(&dir.path().join("missing")), invalid);
        assert_eq!(validate_folder(file.path()), invalid);
    }

    #[test]
    fn failed_save_on_remove_leaves_list_unchanged() {
        let (_f, store) = failing_store();
        let existing = tempdir().unwrap();
        let mut list = WorkspaceList::from_paths(vec![existing.path().to_path_buf()]);
        let id = WorkspaceId(existing.path().to_string_lossy().into_owned());
        assert!(remove_and_save(&mut list, &store, &id, &NoPanes).is_err());
        assert_eq!(list.paths(), [existing.path().to_path_buf()]);
    }
}
