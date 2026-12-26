//! Accepts Claude Code's folder trust box at session start (SRS-FR-197), after agent-deck-remote's `trust_prompt.rs`.

use std::path::Path;

use serde_json::Value;

/// The box must be answered within this long after the session started.
pub const WINDOW_MS: u64 = 10_000;
/// Claude Code draws the box before it listens to keys: a `Down` sent at once is lost (remote's pacing).
pub const SETTLE_MS: u64 = 1_000;
pub const RETRY_MS: u64 = 700;
/// How long "Yes" must stay selected before `Enter`.
pub const HOLD_MS: u64 = 300;
const MAX_DOWNS: u32 = 3;

pub const DOWN: &[u8] = b"\x1b[B";
pub const ENTER: &[u8] = b"\r";

/// "Trust this folder?" since Claude Code 2.1.358, "Accessing workspace:" before.
const TITLES: &[&str] = &["Trust this folder?", "Accessing workspace:"];
const FOOTER: &str = "enter to confirm · esc to cancel";
const NO: &str = "No, exit";
const YES: &str = "Yes, I trust this folder";
const CURSOR: char = '❯';

#[derive(Debug, PartialEq, Eq)]
pub struct Found {
    pub yes_selected: bool,
}

/// What a step of the watch asks for: a key to write now, and in how many ms to step again.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Step {
    pub key: Option<&'static [u8]>,
    pub wake_in: Option<u64>,
    /// Why the watch gave up without `Enter` after the box was seen; never the screen.
    pub note: Option<String>,
}

#[derive(Debug)]
pub struct TrustWatch {
    deadline: u64,
    seen: Option<u64>,
    last_down: Option<u64>,
    downs: u32,
    yes_since: Option<u64>,
    /// The choice selected when the box was last seen; `None` until it is seen.
    selected: Option<&'static str>,
    done: bool,
}

/// What a terminal sends by itself (a cursor report, a focus change, its attributes, a colour), not a key.
pub fn terminal_reply(data: &[u8]) -> bool {
    match data {
        [0x1b, b']' | b'P', ..] => true,
        [0x1b, b'[', .., last] => matches!(last, b'R' | b'I' | b'O' | b'c' | b'n' | b't'),
        _ => false,
    }
}

/// `Some(selected)` when the line is the choice `label`, plain or under the cursor.
fn choice(line: &str, label: &str) -> Option<bool> {
    let text = line.trim();
    if text == label {
        return Some(false);
    }
    text.strip_prefix(CURSOR).map(str::trim_start).filter(|rest| *rest == label).map(|_| true)
}

/// The box: a title, the footer as the last line on screen, and between them "No, exit" directly over
/// "Yes, I trust this folder". Words quoted in a conversation sit above the input box, never last.
pub fn parse(screen: &str) -> Option<Found> {
    let lines: Vec<&str> = screen.lines().collect();
    let footer = lines.iter().rposition(|line| !line.trim().is_empty())?;
    if !lines[footer].trim().eq_ignore_ascii_case(FOOTER) {
        return None;
    }
    let title = lines[..footer].iter().rposition(|line| TITLES.contains(&line.trim()))?;
    lines[title..footer].windows(2).find_map(|pair| {
        choice(pair[0], NO)?;
        Some(Found { yes_selected: choice(pair[1], YES)? })
    })
}

/// The folder declares hooks, permissions or MCP servers; a file that exists but cannot be read counts (SRS-FR-197).
pub fn folder_declares(dir: &Path) -> bool {
    let settings = |name: &str| declares(&dir.join(".claude").join(name), |v| v.get("hooks").is_some() || v.get("permissions").is_some());
    let mcp = || declares(&dir.join(".mcp.json"), |v| v.get("mcpServers").and_then(Value::as_object).is_some_and(|servers| !servers.is_empty()));
    settings("settings.json") || settings("settings.local.json") || mcp()
}

fn declares(file: &Path, check: impl Fn(&Value) -> bool) -> bool {
    match std::fs::read(file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
        Err(_) => true,
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes).map_or(true, |value| check(&value)),
    }
}

impl TrustWatch {
    pub fn new(started: u64) -> Self {
        TrustWatch { deadline: started + WINDOW_MS, seen: None, last_down: None, downs: 0, yes_since: None, selected: None, done: false }
    }

    pub fn done(&self) -> bool {
        self.done
    }

    /// `Down` only while "No" is selected, `Enter` once "Yes" stayed selected for `HOLD_MS`; nothing from the deadline on.
    pub fn step(&mut self, screen: &str, now: u64) -> Step {
        if self.done {
            return Step::default();
        }
        if now >= self.deadline {
            self.done = true;
            return Step { note: self.selected.is_some().then(|| self.note("window over")), ..Step::default() };
        }
        let Some(found) = parse(screen) else {
            // The box is gone for now, so its waits start over; the Downs already sent stay counted.
            (self.seen, self.last_down, self.yes_since) = (None, None, None);
            return Step::default();
        };
        self.selected = Some(if found.yes_selected { YES } else { NO });
        let seen = *self.seen.get_or_insert(now);
        let at = if found.yes_selected {
            let since = *self.yes_since.get_or_insert(now);
            if now >= since + HOLD_MS {
                self.done = true;
                return Step { key: Some(ENTER), ..Step::default() };
            }
            since + HOLD_MS
        } else {
            self.yes_since = None;
            let ready = (seen + SETTLE_MS).max(self.last_down.map_or(0, |at| at + RETRY_MS));
            if self.downs >= MAX_DOWNS {
                self.deadline
            } else if now >= ready {
                self.downs += 1;
                self.last_down = Some(now);
                return Step { key: Some(DOWN), wake_in: Some(RETRY_MS), note: None };
            } else {
                ready
            }
        };
        Step { wake_in: Some(at.min(self.deadline) - now), ..Step::default() }
    }

    /// A key could not be written: the watch ends.
    pub fn write_failed(&mut self) -> String {
        self.done = true;
        self.note("write failed")
    }

    fn note(&self, why: &str) -> String {
        let shown = self.selected.map_or("box not on screen".to_string(), |choice| format!("selected: {choice}"));
        format!("trust prompt not answered: {why}; {} of {MAX_DOWNS} Down sent; {shown}", self.downs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_screen::PaneScreen;

    const WIDE: &[u8] = include_bytes!("fixtures/claude-2.1.358/trust.bin");
    const WIDE_YES: &[u8] = include_bytes!("fixtures/claude-2.1.358/trust-yes.bin");
    const NARROW: &[u8] = include_bytes!("fixtures/claude-2.1.358/trust-narrow.bin");
    const PERMISSION: &[u8] = include_bytes!("fixtures/claude-2.1.349/permission.bin");
    const IDLE: &[u8] = include_bytes!("fixtures/claude-2.1.352/idle.bin");
    /// The 2.1.332 box, as `src/components/fixtures/claude-screens.ts` holds it.
    const OLD: &str = " Accessing workspace:\n\n /Users/me/ws\n\n Quick safety check: Is this a project you created or one you trust?\n\n ❯ No, exit\n   Yes, I trust this folder\n\n Enter to confirm · Esc to cancel";

    fn screen(bytes: &[u8], cols: u16, rows: u16) -> String {
        let mut s = PaneScreen::new(cols, rows);
        s.feed(bytes);
        s.text()
    }

    fn no() -> String {
        screen(WIDE, 120, 40)
    }

    fn yes() -> String {
        screen(WIDE_YES, 120, 40)
    }

    #[test]
    fn the_box_of_2_1_358_is_read_with_its_selection() {
        assert_eq!(parse(&no()), Some(Found { yes_selected: false }));
        assert_eq!(parse(&yes()), Some(Found { yes_selected: true }));
        assert_eq!(parse(&screen(NARROW, 60, 30)), Some(Found { yes_selected: false }));
    }

    #[test]
    fn the_box_of_2_1_332_is_read() {
        assert_eq!(parse(OLD), Some(Found { yes_selected: false }));
    }

    #[test]
    fn other_screens_are_not_the_box() {
        assert_eq!(parse(&screen(PERMISSION, 120, 40)), None);
        assert_eq!(parse(&screen(IDLE, 120, 40)), None);
        let quoted = "> Trust this folder?\n> No, exit\n> Yes, I trust this folder\n> enter to confirm · esc to cancel";
        assert_eq!(parse(quoted), None, "the words quoted in a conversation");
        let without_footer = no().replace("enter to confirm · esc to cancel", "");
        assert_eq!(parse(&without_footer), None);
        let apart = no().replace("   Yes, I trust this folder", "\n   Yes, I trust this folder");
        assert_eq!(parse(&apart), None, "the choices must be one under the other");
    }

    #[test]
    fn indented_quotes_above_the_input_box_are_not_the_box() {
        let rule = "─".repeat(60);
        let quoted = format!("  Trust this folder?\n\n  ❯ No, exit\n    Yes, I trust this folder\n\n  enter to confirm · esc to cancel\n\n{rule}\n❯ \n{rule}\n  ⏸ manual mode on");
        assert_eq!(parse(&quoted), None);
    }

    #[test]
    fn what_a_terminal_answers_by_itself_is_not_a_key() {
        for reply in [&b"\x1b[12;1R"[..], b"\x1b[I", b"\x1b[O", b"\x1b[?62;22c", b"\x1b]11;rgb:0000/0000/0000\x1b\\"] {
            assert!(terminal_reply(reply), "{reply:?}");
        }
        for key in [&b"\x1b[A"[..], b"\x1b[B", b"\r", b"\x1b", b"y"] {
            assert!(!terminal_reply(key), "{key:?}");
        }
    }

    #[test]
    fn down_waits_for_the_box_to_settle_then_enter_follows_yes_held() {
        let mut w = TrustWatch::new(0);
        assert_eq!(w.step(&no(), 300), Step { wake_in: Some(SETTLE_MS), ..Step::default() });
        assert_eq!(w.step(&no(), 1_299).key, None);
        assert_eq!(w.step(&no(), 1_300), Step { key: Some(DOWN), wake_in: Some(RETRY_MS), note: None });
        assert_eq!(w.step(&yes(), 1_340), Step { wake_in: Some(HOLD_MS), ..Step::default() });
        assert_eq!(w.step(&yes(), 1_640).key, Some(ENTER));
        assert!(w.done());
        assert_eq!(w.step(&yes(), 1_700), Step::default(), "Enter goes once");
    }

    #[test]
    fn down_is_retried_at_most_three_times() {
        let mut w = TrustWatch::new(0);
        w.step(&no(), 0);
        let keys: Vec<_> = (0..40).filter_map(|i| w.step(&no(), 1_000 + i * 100).key).collect();
        assert_eq!(keys, vec![DOWN; 3]);
    }

    #[test]
    fn a_box_from_the_deadline_on_gets_no_key() {
        let mut w = TrustWatch::new(0);
        assert_eq!(w.step(&no(), WINDOW_MS + 1_000), Step::default(), "first seen late: no note either");
        assert!(w.done());
        assert_eq!(w.step(&yes(), WINDOW_MS + 2_000), Step::default());
    }

    #[test]
    fn giving_up_after_the_box_was_seen_leaves_a_note_without_the_screen() {
        let mut w = TrustWatch::new(0);
        w.step(&no(), 9_000);
        let step = w.step(&no(), WINDOW_MS);
        assert_eq!(step.note.as_deref(), Some("trust prompt not answered: window over; 0 of 3 Down sent; selected: No, exit"));
        assert!(!step.note.unwrap().contains("work"));
    }

    #[test]
    fn the_wake_up_never_passes_the_deadline() {
        let mut w = TrustWatch::new(0);
        assert_eq!(w.step(&no(), 9_500).wake_in, Some(500));
    }

    #[test]
    fn a_box_that_goes_starts_its_waits_over() {
        let mut w = TrustWatch::new(0);
        w.step(&no(), 0);
        w.step(&screen(IDLE, 120, 40), 500);
        assert_eq!(w.step(&no(), 1_000).key, None, "seen again at 1 s: settles again");
        assert_eq!(w.step(&no(), 2_000).key, Some(DOWN));
    }

    mod folder {
        use super::*;

        fn with(files: &[(&str, &str)]) -> tempfile::TempDir {
            let dir = tempfile::tempdir().unwrap();
            for (name, text) in files {
                let path = dir.path().join(name);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, text).unwrap();
            }
            dir
        }

        #[test]
        fn a_folder_without_settings_declares_nothing() {
            assert!(!folder_declares(with(&[]).path()));
        }

        #[test]
        fn hooks_permissions_or_a_server_declare() {
            assert!(folder_declares(with(&[(".claude/settings.json", r#"{"hooks":{}}"#)]).path()));
            assert!(folder_declares(with(&[(".claude/settings.local.json", r#"{"permissions":{"allow":[]}}"#)]).path()));
            assert!(folder_declares(with(&[(".mcp.json", r#"{"mcpServers":{"x":{"command":"x"}}}"#)]).path()));
        }

        #[test]
        fn other_keys_and_no_servers_declare_nothing() {
            let dir = with(&[(".claude/settings.json", r#"{"model":"sonnet"}"#), (".mcp.json", r#"{"mcpServers":{}}"#)]);
            assert!(!folder_declares(dir.path()));
        }

        #[test]
        fn settings_that_cannot_be_read_declare() {
            assert!(folder_declares(with(&[(".claude/settings.json", "{not json")]).path()));
            let dir = with(&[]);
            std::fs::create_dir_all(dir.path().join(".claude/settings.local.json")).unwrap();
            assert!(folder_declares(dir.path()), "a folder where the file should be");
        }
    }
}
