pub mod activity;
pub mod cache_cleanup;
mod cache_commands;
pub mod chat_image;
pub mod claude_version;
mod commands;
pub mod diag;
mod diag_commands;
pub mod dialog_watch;
pub mod hooks;
pub mod launcher;
mod machine_commands;
pub mod machine_metrics;
mod pane_chat;
mod pane_commands;
pub mod pane_input;
mod profile_commands;
mod prompt_file_commands;
pub mod pane_screen;
pub mod pane_status;
pub mod panel;
pub mod panes;
pub mod permission;
pub mod prompt_files;
pub mod profile_share;
pub mod profiles;
pub mod prompt_gate;
pub mod pty;
mod session_commands;
mod usage_commands;
pub mod session_book;
pub mod session_list;
pub mod session_title;
pub mod session_trash;
pub mod settings;
pub mod shell;
pub mod status;
pub mod status_line;
pub mod suggest;
pub mod transcript;
pub mod trust_accept;
pub mod transcript_copy;
pub mod usage;
pub mod watchdog;
pub mod workspace;

use std::io;
use std::sync::{Arc, Mutex};

use tauri::webview::PageLoadEvent;
use tauri::{Manager, RunEvent};

use commands::AppState;
use hooks::HookServer;
use pane_commands::LaunchLookup;
use panes::PaneRegistry;
use shell::ShellRegistry;
use workspace::WorkspaceStore;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Err(e) = app
                .path()
                .app_log_dir()
                .map_err(io::Error::other)
                .and_then(|dir| diag::init(&dir))
            {
                diag::error(
                    "app",
                    &format!("log folder unavailable, logging to stderr: {e}"),
                );
            }
            diag::install_panic_hook();
            diag::info(
                "app",
                &format!(
                    "agent-deck {} on {} {}, pid {}",
                    env!("CARGO_PKG_VERSION"),
                    std::env::consts::OS,
                    std::env::consts::ARCH,
                    std::process::id()
                ),
            );
            let data_dir = app.path().app_data_dir()?;
            let settings = settings::SettingsStore::load(data_dir.clone())?;
            let (book, warning) = session_book::SessionBook::load(data_dir.clone());
            if let Some(warning) = warning {
                diag::warn("sessions", &warning);
            }
            let launch = Arc::new(LaunchLookup::start());
            let lookup = launch.clone();
            let probe = profiles::ClaudeAuthProbe {
                launch: Box::new(move || {
                    let l = lookup.get();
                    (l.claude.clone(), l.path.clone())
                }),
            };
            // USERPROFILE on Windows, the same home `launch_for` uses.
            let (profiles, warning) = profiles::Profiles::open(&data_dir, std::env::home_dir(), Box::new(probe));
            if let Some(warning) = warning {
                diag::warn("profiles", &warning);
            }
            let profiles = Arc::new(profiles);
            let reading = profiles.clone();
            let usage = Arc::new(usage::UsageBoard::new(
                &data_dir,
                Box::new(move || reading.active()),
                Box::new(usage_commands::WindowUsage(app.handle().clone())),
            ));
            let store = WorkspaceStore::new(data_dir);
            let list = store.load()?;
            app.manage(AppState {
                list: Mutex::new(list),
                store,
                settings: Arc::new(settings),
                panes: Mutex::new(PaneRegistry::new()),
                book: Arc::new(book),
                profiles,
                shells: Mutex::new(ShellRegistry::new()),
                launch,
                hooks: HookServer::start()
                    .map_err(|e| {
                        diag::error("hooks", &format!("hook listener could not start: {e}"))
                    })
                    .ok()
                    .map(Arc::new),
                watchdog: Mutex::new(watchdog::Watchdog::new()),
                prompt_owners: Mutex::new(Default::default()),
                usage,
            });
            app.manage(prompt_file_commands::Uploads::default());
            app.manage(cache_commands::CacheState::new());
            app.manage(machine_metrics::MachineMetrics::new());
            diag_commands::start_sampler(app.handle().clone());
            prompt_file_commands::start_expiry(app.handle().clone());
            Ok(())
        })
        .on_page_load(|webview, payload| {
            if payload.event() == PageLoadEvent::Started {
                pane_commands::close_all_on_reload(webview.app_handle());
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_workspaces,
            commands::add_workspace,
            commands::create_workspace_folder,
            commands::remove_workspace,
            settings::get_settings,
            settings::set_permission_mode,
            settings::set_code_mode,
            settings::set_quick_prompts,
            claude_version::claude_version_info,
            profile_commands::list_profiles,
            usage_commands::usage,
            profile_commands::add_profile,
            profile_commands::choose_profile,
            profile_commands::profile_login_command,
            pane_commands::open_pane,
            pane_commands::session_book,
            pane_commands::import_sessions,
            pane_commands::hold_pane,
            pane_commands::reopen_pane,
            pane_commands::pane_write,
            pane_commands::pane_send_prompt,
            pane_commands::pane_interrupt,
            pane_commands::chat_image,
            pane_commands::answer_request,
            pane_commands::press_panel,
            pane_commands::pane_resize,
            pane_commands::list_commands,
            pane_commands::list_files,
            prompt_file_commands::begin_prompt_file,
            prompt_file_commands::append_prompt_file,
            prompt_file_commands::finish_prompt_file,
            prompt_file_commands::copy_prompt_file,
            prompt_file_commands::cancel_prompt_file,
            cache_commands::cache_scan,
            cache_commands::cache_clear,
            machine_commands::machine_reading,
            pane_commands::close_pane,
            pane_commands::open_shell,
            pane_commands::open_home_shell,
            pane_commands::shell_write,
            pane_commands::shell_resize,
            pane_commands::shell_activity,
            session_commands::list_sessions,
            session_commands::delete_session,
            diag_commands::diag_log,
            diag_commands::diag_report
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");
    app.run(|app, event| {
        if let RunEvent::Exit = event {
            pane_commands::close_all_on_exit(app);
        }
    });
}
