//! The window's side of the usage board (SRS-FR-241 to SRS-FR-244).

use tauri::{AppHandle, Emitter, State};

use crate::commands::AppState;
use crate::profile_share::unix_now;
use crate::usage::{UsageEvent, UsageOut, UsageView};

pub const USAGE_EVENT: &str = "usage";

pub struct WindowUsage(pub AppHandle);

impl UsageOut for WindowUsage {
    fn send(&self, event: UsageEvent) {
        if let Err(e) = self.0.emit(USAGE_EVENT, event) {
            crate::diag::warn("usage", &format!("cannot tell the window: {e}"));
        }
    }
}

/// The active profile's numbers for the first paint; later ones come as the `usage` event.
#[tauri::command]
pub fn usage(state: State<'_, AppState>) -> UsageView {
    state.usage.view(unix_now())
}
