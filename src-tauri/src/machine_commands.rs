//! The window's command for the "Máy này" card (SRS-FR-250).

use tauri::{AppHandle, Manager};

use crate::machine_metrics::{MachineMetrics, Reading};

/// Reads the machine now; nothing is read between two calls.
#[tauri::command]
pub async fn machine_reading(app: AppHandle) -> Result<Reading, String> {
    tauri::async_runtime::spawn_blocking(move || app.state::<MachineMetrics>().read()).await.map_err(|e| e.to_string())
}
