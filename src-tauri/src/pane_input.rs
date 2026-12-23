//! Prompts and interrupts from the Composer, checked by the backend (SRS-FR-203 to SRS-FR-205).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::pane_screen::InputBox;
use crate::panel::{PanelKey, PanelRefusal};
use crate::pane_status::{Keys, STOP_SETTLE_MS, STOP_WATCH_MS, StatusTracker};
use crate::prompt_gate::{Refusal, normalise};

/// Enter waits this long after Claude Code's box shows the paste.
const ENTER_AFTER_SHOWN_MS: u64 = 200;
/// No Enter goes when the box shows no text this long after the paste (60 KB on one line took 2 s).
const ENTER_AT_LATEST_MS: u64 = 5000;
const ENTER_POLL_MS: u64 = 25;
const STOP_POLL_MS: u64 = 100;

pub trait Clock: Send + Sync {
    fn now(&self) -> u64;
    fn sleep(&self, ms: u64);
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> u64 {
        crate::pane_status::now_ms()
    }

    fn sleep(&self, ms: u64) {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

/// One pane's way in for prompts and interrupts; the calls block, so they run off the command thread.
pub struct PaneInput {
    tracker: Arc<StatusTracker>,
    keys: Box<dyn Keys>,
    clock: Box<dyn Clock>,
    delivering: AtomicBool,
}

impl PaneInput {
    pub fn new(tracker: Arc<StatusTracker>, keys: Box<dyn Keys>, clock: Box<dyn Clock>) -> Self {
        PaneInput { tracker, keys, clock, delivering: AtomicBool::new(false) }
    }

    /// Pastes `text`, then writes Enter once Claude Code's box shows it and no dialog came up.
    pub fn send_prompt(&self, text: &str) -> Result<(), Refusal> {
        if self.delivering.swap(true, Ordering::SeqCst) {
            return Err(Refusal::Busy);
        }
        let result = self.deliver(&normalise(text));
        self.delivering.store(false, Ordering::SeqCst);
        result
    }

    fn deliver(&self, text: &str) -> Result<(), Refusal> {
        let pasted_at = self.clock.now();
        self.tracker.paste(text, &*self.keys, pasted_at)?;
        // An Enter written before Claude Code took in the whole paste becomes a line of it.
        let mut shown_at = None;
        loop {
            let now = self.clock.now();
            if shown_at.is_none() && self.tracker.box_holds_text() {
                shown_at = Some(now);
            }
            if shown_at.is_some_and(|at| now.saturating_sub(at) >= ENTER_AFTER_SHOWN_MS) {
                return self.tracker.enter(pasted_at, &*self.keys);
            }
            if now.saturating_sub(pasted_at) >= ENTER_AT_LATEST_MS {
                return Err(Refusal::Unrecognized);
            }
            self.clock.sleep(ENTER_POLL_MS);
        }
    }

    /// A key of the command panel, checked against the screen (SRS-FR-221).
    pub fn press_panel(&self, key: &PanelKey) -> Result<(), PanelRefusal> {
        self.tracker.press_panel(key, &*self.keys, self.clock.now())
    }

    /// Esc to a running turn. The text Claude Code put back into its box, `""` for an empty box, or `None`
    /// when the box did not come back in time.
    pub fn interrupt(&self) -> Result<Option<String>, Refusal> {
        let start = self.clock.now();
        self.tracker.start_interrupt(&*self.keys)?;
        let mut back = None;
        loop {
            // The box is read once more: the stopped prompt may be drawn a frame later.
            if self.tracker.box_back().is_some() {
                self.clock.sleep(STOP_SETTLE_MS);
                back = self.tracker.box_back();
                if back.is_some() {
                    break;
                }
            }
            if self.clock.now().saturating_sub(start) >= STOP_WATCH_MS {
                break;
            }
            self.clock.sleep(STOP_POLL_MS);
        }
        let text = back.map(|input| match input {
            InputBox::Text(text) => text,
            _ => String::new(),
        });
        self.tracker.finish_interrupt(text.as_deref(), &*self.keys, self.clock.now());
        Ok(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_status::StatusOut;
    use std::sync::Mutex;
    use std::sync::atomic::AtomicU64;

    type Event = Box<dyn FnOnce() + Send>;

    #[derive(Default)]
    struct FakeClock {
        now: AtomicU64,
        events: Mutex<Vec<(u64, Event)>>,
    }

    impl Clock for Arc<FakeClock> {
        fn now(&self) -> u64 {
            self.now.load(Ordering::SeqCst)
        }

        fn sleep(&self, ms: u64) {
            let now = self.now.fetch_add(ms, Ordering::SeqCst) + ms;
            let due: Vec<Event> = {
                let mut events = self.events.lock().unwrap();
                let (due, later) = std::mem::take(&mut *events).into_iter().partition(|(at, _)| *at <= now);
                *events = later;
                due.into_iter().map(|(_, run)| run).collect()
            };
            due.into_iter().for_each(|run| run());
        }
    }

    /// Each write with the time it was made. While it holds the tracker it draws, as Claude Code does, a written
    /// prompt's first line in the box 20 ms later.
    #[derive(Clone)]
    struct Recorder(Arc<Mutex<Vec<(u64, Vec<u8>)>>>, Arc<FakeClock>, Arc<Mutex<Option<Arc<StatusTracker>>>>);

    impl Keys for Recorder {
        fn write(&self, bytes: &[u8]) -> std::io::Result<()> {
            let now = self.1.now();
            self.0.lock().unwrap().push((now, bytes.to_vec()));
            let text = String::from_utf8_lossy(bytes).replace("\x1b[200~", "").replace("\x1b[201~", "");
            let line = text.lines().next().unwrap_or("").to_string();
            if let (Some(tracker), false) = (self.2.lock().unwrap().clone(), line.trim().is_empty() || line.starts_with('\x1b')) {
                let run: Event = Box::new(move || {
                    tracker.output(redrawn(&back_screen(&line)).as_bytes(), now + 20);
                });
                self.1.events.lock().unwrap().push((now + 20, run));
            }
            Ok(())
        }
    }

    #[derive(Clone, Default)]
    struct Outbox(Arc<Mutex<Vec<String>>>);

    impl StatusOut for Outbox {
        fn send_json(&self, json: String) {
            self.0.lock().unwrap().push(json);
        }
    }

    const IDLE: &[u8] = include_bytes!("fixtures/claude-2.1.352/idle.bin");
    const RUNNING: &[u8] = include_bytes!("fixtures/claude-2.1.352/running.bin");
    const DIALOG: &[u8] = include_bytes!("fixtures/claude-2.1.349/permission.bin");
    const PASTE_START: &[u8] = b"\x1b[200~";
    const PASTE_END: &[u8] = b"\x1b[201~";

    struct Pane {
        input: Arc<PaneInput>,
        tracker: Arc<StatusTracker>,
        clock: Arc<FakeClock>,
        keys: Recorder,
        out: Outbox,
    }

    impl Pane {
        fn new() -> Pane {
            let clock = Arc::new(FakeClock::default());
            clock.now.store(10_000, Ordering::SeqCst);
            let out = Outbox::default();
            let tracker = Arc::new(StatusTracker::new("/work".into(), Box::new(out.clone()), (120, 40), 10_000));
            let keys = Recorder(Arc::default(), clock.clone(), Arc::new(Mutex::new(Some(tracker.clone()))));
            let input = Arc::new(PaneInput::new(tracker.clone(), Box::new(keys.clone()), Box::new(clock.clone())));
            Pane { input, tracker, clock, keys, out }
        }

        /// Claude Code leaves the box as it was, as while it still takes in a long paste.
        fn draws_nothing(&self) {
            self.keys.2.lock().unwrap().take();
        }

        fn idle() -> Pane {
            let p = Pane::new();
            p.feed(IDLE);
            p
        }

        fn running() -> Pane {
            let p = Pane::new();
            p.hook("UserPromptSubmit");
            p.feed(RUNNING);
            p
        }

        fn feed(&self, bytes: &[u8]) {
            bytes.chunks(256).for_each(|chunk| {
                self.tracker.output(chunk, self.clock.now());
            });
        }

        fn shows(&self, text: &str) {
            self.feed(redrawn(text).as_bytes());
        }

        fn hook(&self, name: &str) {
            let event = serde_json::json!({"hook_event_name": name, "tool_name": "Bash"});
            self.tracker.hook(&event, false, self.clock.now());
        }

        /// Runs `run` once the clock reaches `ms` past now.
        fn after(&self, ms: u64, run: impl FnOnce() + Send + 'static) {
            let at = self.clock.now() + ms;
            self.clock.events.lock().unwrap().push((at, Box::new(run)));
        }

        fn writes(&self) -> Vec<(u64, Vec<u8>)> {
            self.keys.0.lock().unwrap().iter().map(|(at, bytes)| (at - 10_000, bytes.clone())).collect()
        }

        fn states(&self) -> Vec<String> {
            self.out.0.lock().unwrap().drain(..)
                .filter_map(|m| serde_json::from_str::<serde_json::Value>(&m).unwrap()["status"]["state"].as_str().map(String::from))
                .collect()
        }
    }

    fn redrawn(screen: &str) -> String {
        format!("\x1b[2J\x1b[H{}", screen.replace('\n', "\r\n"))
    }

    fn pasted(text: &str) -> Vec<u8> {
        [PASTE_START, text.as_bytes(), PASTE_END].concat()
    }

    const RULE: &str = "────────────────────────────────────────────────────────────────────────────────────────────────────────────────────────";

    fn turn_screen() -> String {
        format!("❯ sửa lỗi\n✢ Sketching…\n{RULE}\n❯ \n{RULE}\n  ⏸ manual mode on · esc to interrupt")
    }

    fn back_screen(text: &str) -> String {
        format!("{RULE}\n❯ {text}\n{RULE}\n  ⏸ manual mode on")
    }

    mod send {
        use super::*;

        #[test]
        fn enter_follows_the_paste_shown_in_the_box() {
            let p = Pane::idle();
            assert_eq!(p.input.send_prompt("chạy lại test"), Ok(()));
            assert_eq!(p.writes(), [(0, pasted("chạy lại test")), (225, b"\r".to_vec())]);
        }

        #[test]
        fn output_before_the_box_shows_the_paste_brings_no_enter() {
            let p = Pane::idle();
            p.draws_nothing();
            let tracker = p.tracker.clone();
            p.after(50, move || {
                tracker.output(b"\x1b[?25l", 10_050);
            });
            let tracker = p.tracker.clone();
            p.after(2000, move || {
                tracker.output(redrawn(&back_screen("[Pasted text #1]")).as_bytes(), 12_000);
            });
            assert_eq!(p.input.send_prompt(&"x".repeat(60 * 1024)), Ok(()));
            assert_eq!(p.writes()[1], (2200, b"\r".to_vec()));
        }

        #[test]
        fn no_enter_when_the_box_never_shows_the_paste() {
            let p = Pane::idle();
            p.draws_nothing();
            assert_eq!(p.input.send_prompt("chạy lại test"), Err(Refusal::Unrecognized));
            assert_eq!(p.writes(), [(0, pasted("chạy lại test"))]);
            assert!(p.clock.now() - 10_000 >= ENTER_AT_LATEST_MS);
        }

        #[test]
        fn line_endings_are_sent_as_line_breaks() {
            let p = Pane::idle();
            assert_eq!(p.input.send_prompt("sửa lỗi\r\nrồi chạy test"), Ok(()));
            assert_eq!(p.writes()[0].1, pasted("sửa lỗi\nrồi chạy test"));
        }

        #[test]
        fn nothing_is_written_over_a_dialog() {
            let p = Pane::new();
            p.feed(DIALOG);
            assert_eq!(p.input.send_prompt("1 thêm test"), Err(Refusal::Approval));
            assert!(p.writes().is_empty());
        }

        #[test]
        fn nothing_is_written_right_after_a_request_hook() {
            let p = Pane::idle();
            p.hook("PermissionRequest");
            p.clock.sleep(1000);
            assert_eq!(p.input.send_prompt("chạy lại test"), Err(Refusal::Approval));
            assert!(p.writes().is_empty());
            p.clock.sleep(1000);
            assert_eq!(p.input.send_prompt("chạy lại test"), Ok(()));
        }

        #[test]
        fn no_enter_when_a_dialog_shows_after_the_paste() {
            let p = Pane::idle();
            let tracker = p.tracker.clone();
            p.after(50, move || DIALOG.chunks(256).for_each(|chunk| {
                tracker.output(chunk, 10_050);
            }));
            assert_eq!(p.input.send_prompt("chạy lại test"), Err(Refusal::Approval));
            assert_eq!(p.writes(), [(0, pasted("chạy lại test"))]);
        }

        #[test]
        fn no_enter_when_a_request_hook_comes_after_the_paste() {
            let p = Pane::idle();
            let tracker = p.tracker.clone();
            p.after(50, move || tracker.hook(&serde_json::json!({"hook_event_name": "PermissionRequest"}), false, 10_050));
            assert_eq!(p.input.send_prompt("chạy lại test"), Err(Refusal::Approval));
            assert_eq!(p.writes().len(), 1);
        }

        #[test]
        fn bad_text_is_refused_before_anything_is_written() {
            let p = Pane::idle();
            assert_eq!(p.input.send_prompt(&"a".repeat(70 * 1024)), Err(Refusal::TooLong));
            assert_eq!(p.input.send_prompt("a\x1b[201~b"), Err(Refusal::ControlCharacter));
            assert_eq!(p.input.send_prompt("  "), Err(Refusal::Empty));
            assert!(p.writes().is_empty());
        }

        #[test]
        fn a_second_prompt_while_one_is_delivered_is_busy() {
            let p = Pane::idle();
            let input = p.input.clone();
            let second = Arc::new(Mutex::new(None));
            let seen = second.clone();
            p.after(50, move || *seen.lock().unwrap() = Some(input.send_prompt("hai")));
            assert_eq!(p.input.send_prompt("một"), Ok(()));
            assert_eq!(*second.lock().unwrap(), Some(Err(Refusal::Busy)));
            assert_eq!(p.writes().len(), 2);
        }

        #[test]
        fn without_bracketed_paste_one_line_is_typed() {
            let p = Pane::new();
            p.shows(&back_screen(""));
            assert_eq!(p.input.send_prompt("xin chào"), Ok(()));
            assert_eq!(p.writes()[0].1, b"xin ch\xc3\xa0o".to_vec());
            assert_eq!(p.input.send_prompt("một\nhai"), Err(Refusal::Unrecognized));
        }

        #[test]
        fn no_enter_once_a_stop_began() {
            let p = Pane::running();
            let (tracker, keys) = (p.tracker.clone(), p.keys.clone());
            p.after(10, move || {
                let _ = tracker.start_interrupt(&keys);
            });
            assert_eq!(p.input.send_prompt("/btw 2+2"), Err(Refusal::Interrupting));
            assert_eq!(p.writes().iter().map(|(_, w)| w.clone()).collect::<Vec<_>>(), [pasted("/btw 2+2"), b"\x1b".to_vec()]);
        }

        #[test]
        fn a_running_turn_takes_only_side_commands() {
            let p = Pane::running();
            assert_eq!(p.input.send_prompt("chạy lại test"), Err(Refusal::Running));
            assert_eq!(p.input.send_prompt("/btw 2+2"), Ok(()));
            assert_eq!(p.writes()[0].1, pasted("/btw 2+2"));
        }
    }

    mod interrupt {
        use super::*;

        fn running() -> Pane {
            let p = Pane::new();
            p.hook("UserPromptSubmit");
            p.shows(&turn_screen());
            p.states();
            p
        }

        #[test]
        fn only_a_running_turn_is_interrupted() {
            let p = Pane::idle();
            assert_eq!(p.input.interrupt(), Err(Refusal::NotRunning));
            assert!(p.writes().is_empty());
        }

        #[test]
        fn the_prompt_put_back_is_taken_out_of_the_box() {
            let p = running();
            let tracker = p.tracker.clone();
            p.after(300, move || {
                tracker.output(format!("\x1b[2J\x1b[H{}", back_screen("sửa lỗi").replace('\n', "\r\n")).as_bytes(), 10_300);
            });
            assert_eq!(p.input.interrupt(), Ok(Some("sửa lỗi".into())));
            let writes = p.writes();
            assert_eq!(writes[0], (0, b"\x1b".to_vec()));
            assert_eq!(writes[1].1, b"\x03".to_vec());
            assert_eq!(p.states(), ["Done"]);
        }

        #[test]
        fn an_empty_box_is_left_as_it_is() {
            let p = running();
            let tracker = p.tracker.clone();
            p.after(300, move || {
                tracker.output(format!("\x1b[2J\x1b[H{}", back_screen("").replace('\n', "\r\n")).as_bytes(), 10_300);
            });
            assert_eq!(p.input.interrupt(), Ok(Some(String::new())));
            assert_eq!(p.writes().len(), 1);
            assert_eq!(p.states(), ["Done"]);
        }

        #[test]
        fn a_box_drawn_before_the_esc_is_not_the_stop() {
            let p = Pane::new();
            p.hook("UserPromptSubmit");
            p.shows(&back_screen(""));
            p.states();
            assert_eq!(p.input.interrupt(), Ok(None));
            assert!(p.states().is_empty());
        }

        #[test]
        fn a_box_that_does_not_come_back_leaves_the_turn() {
            let p = running();
            assert_eq!(p.input.interrupt(), Ok(None));
            assert!(p.clock.now() - 10_000 >= STOP_WATCH_MS);
            assert_eq!(p.writes().len(), 1);
            assert!(p.states().is_empty());
            assert!(p.input.interrupt().is_ok(), "the next interrupt may go");
        }

        #[test]
        fn a_second_interrupt_and_a_prompt_wait_for_the_first() {
            let p = running();
            let input = p.input.clone();
            let seen = Arc::new(Mutex::new(Vec::new()));
            let during = seen.clone();
            p.after(100, move || {
                during.lock().unwrap().push(input.interrupt().map(|_| ()));
                during.lock().unwrap().push(input.send_prompt("/btw 2+2"));
            });
            p.input.interrupt().unwrap();
            assert_eq!(*seen.lock().unwrap(), [Err(Refusal::Interrupting), Err(Refusal::Interrupting)]);
            assert_eq!(p.writes()[0].1, b"\x1b".to_vec());
            assert_eq!(p.writes().iter().filter(|(_, k)| k == b"\x1b").count(), 1);
        }
    }
}
