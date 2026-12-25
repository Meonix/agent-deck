//! The window's commands for Claude profiles (SRS-FR-234 to SRS-FR-237).

use serde::Serialize;
use tauri::State;

use crate::commands::AppState;
use crate::profiles::Listing;

/// Probes the profiles that are not ready yet, so it runs off the main thread.
#[tauri::command]
pub async fn list_profiles(state: State<'_, AppState>) -> Result<Listing, String> {
    let profiles = state.profiles.clone();
    tauri::async_runtime::spawn_blocking(move || profiles.list()).await.map_err(|e| e.to_string())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddedProfile {
    pub id: String,
    /// None while `claude` is not found: the window then has nothing to run.
    pub login_command: Option<String>,
}

#[tauri::command]
pub async fn add_profile(state: State<'_, AppState>) -> Result<AddedProfile, String> {
    let profiles = state.profiles.clone();
    let launch = state.launch.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let id = profiles.add().map_err(|e| e.code())?;
        let login_command = launch.get().claude.as_deref().and_then(|claude| profiles.login_command(&id, claude));
        Ok(AddedProfile { id, login_command })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn choose_profile(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let profiles = state.profiles.clone();
    let usage = state.usage.clone();
    tauri::async_runtime::spawn_blocking(move || {
        profiles.choose(&id).map_err(|e| e.code())?;
        usage.publish(crate::profile_share::unix_now());
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The Home Terminal line that logs in on `id` again.
#[tauri::command]
pub async fn profile_login_command(id: String, state: State<'_, AppState>) -> Result<String, String> {
    let profiles = state.profiles.clone();
    let launch = state.launch.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let claude = launch.get().claude.clone().ok_or("claude_missing")?;
        profiles.login_command(&id, &claude).ok_or_else(|| "profile_not_found".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
