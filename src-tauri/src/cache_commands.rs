//! The window's commands for Dọn bộ nhớ (SRS-FR-179, SRS-FR-180).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use tauri::{AppHandle, Manager, State};

use crate::cache_cleanup::{self, Cleared, Keep, Roots, Total};
use crate::commands::AppState;

/// Lets one clear run at a time.
#[derive(Default)]
pub struct ClearGuard(AtomicBool);

impl ClearGuard {
    pub fn run<T>(&self, f: impl FnOnce() -> T) -> Result<T, String> {
        if self.0.swap(true, Ordering::AcqRel) {
            return Err("clearing".to_string());
        }
        let _free = Free(&self.0);
        Ok(f())
    }
}

/// Frees the guard when the clear ends, a panic included.
struct Free<'a>(&'a AtomicBool);

impl Drop for Free<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

pub struct CacheState {
    pub guard: ClearGuard,
    /// Every session the app runs started after this, in unix seconds.
    pub launched: u64,
}

impl CacheState {
    pub fn new() -> Self {
        let launched = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        CacheState { guard: ClearGuard::default(), launched }
    }
}

/// The roots, the ready profiles' config folders and what to keep, read on the calling thread.
fn inputs(app: &AppHandle, state: &AppState, cache: &CacheState) -> Result<(Roots, Vec<Roots>, Keep), String> {
    let prompt_files = crate::prompt_file_commands::root(app)?;
    let roots = cache_cleanup::system_roots(&prompt_files, std::env::home_dir().as_deref(), &cache_cleanup::system_temp());
    let profiles = state.profiles.ready_config_dirs().iter().map(|dir| cache_cleanup::config_roots(dir)).collect();
    let keep = Keep {
        conversations: state.book.entries().into_iter().map(|e| e.conversation).collect(),
        earliest_created: Some(cache.launched),
        prompt_folders_in_use: crate::prompt_file_commands::in_use(state),
    };
    Ok((roots, profiles, keep))
}

#[tauri::command]
pub async fn cache_scan(app: AppHandle, state: State<'_, AppState>, cache: State<'_, CacheState>) -> Result<Vec<Total>, String> {
    let (roots, profiles, keep) = inputs(&app, &state, &cache)?;
    tauri::async_runtime::spawn_blocking(move || cache_cleanup::scan(&roots, &profiles, &keep, SystemTime::now())).await.map_err(|e| e.to_string())
}

/// Deletes the chosen groups for good; a second call while one runs gets `clearing`.
#[tauri::command]
pub async fn cache_clear(groups: Vec<String>, app: AppHandle, state: State<'_, AppState>) -> Result<Vec<Cleared>, String> {
    let cache = app.state::<CacheState>();
    let (roots, profiles, keep) = inputs(&app, &state, &cache)?;
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || app.state::<CacheState>().guard.run(|| cache_cleanup::clear(&roots, &profiles, &keep, SystemTime::now(), &groups)))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_clear_while_one_runs_is_refused() {
        let guard = ClearGuard::default();
        let inner = guard.run(|| guard.run(|| 1));
        assert_eq!(inner, Ok(Err("clearing".to_string())));
        assert_eq!(guard.run(|| 2), Ok(2), "the guard is free again after a clear");
    }

    #[test]
    fn a_clear_that_panics_frees_the_guard() {
        let guard = ClearGuard::default();
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| guard.run(|| panic!("boom"))));
        assert_eq!(guard.run(|| 3), Ok(3));
    }
}
