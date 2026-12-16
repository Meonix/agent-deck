//! What a pane's terminal shows, kept by the backend so a dialog is seen while the window is hidden.

use std::num::NonZero;

/// Words that only a dialog waiting for the user holds, in lower case: 2.1.332 writes "Esc to cancel".
const DIALOG_WORDS: [&str; 2] = ["esc to cancel", "would you like to proceed?"];

pub struct PaneScreen {
    parser: vt100::Parser,
}

impl PaneScreen {
    pub fn new(cols: u16, rows: u16) -> Self {
        PaneScreen {
            parser: vt100::Parser::new(size(rows), size(cols), 0),
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        self.parser.process(bytes);
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        self.parser.screen_mut().set_size(size(rows), size(cols));
    }

    /// Whether a dialog that waits for the user is on the screen. A narrow pane wraps its words.
    pub fn shows_dialog(&self) -> bool {
        let contents = self.parser.screen().contents().to_lowercase();
        let text = contents.split_whitespace().collect::<Vec<_>>().join(" ");
        DIALOG_WORDS.iter().any(|words| text.contains(words))
    }
}

fn size(n: u16) -> NonZero<u16> {
    NonZero::new(n).unwrap_or(NonZero::<u16>::MIN)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(cols: u16, rows: u16, text: &str) -> PaneScreen {
        let mut s = PaneScreen::new(cols, rows);
        s.feed(text.replace('\n', "\r\n").as_bytes());
        s
    }

    fn text(s: &PaneScreen) -> String {
        s.parser.screen().contents()
    }

    #[test]
    fn the_dialogs_of_both_versions_are_seen() {
        for dialog in [
            // 2.1.349: a permission, a question, a plan, a subagent's permission.
            " Do you want to proceed?\n ❯ 1. Yes\n   2. No\n\n tab to amend · esc to cancel",
            "  Ask · Pick\n\n  Which one?\n  ❯ 1. Zod\n\n  ↑/↓ to navigate · enter to select · esc to cancel",
            " Would you like to proceed?\n\n ❯ 1. Yes, and use auto mode",
            " ❯ 1. Yes\n\n tab to amend · ctrl+x ctrl+k twice to stop background agents · esc to cancel",
            // 2.1.332
            " ❯ 1. Yes\n   2. No\n\n Esc to cancel · Tab to amend",
            " Claude has written up a plan and is ready to execute. Would you like to proceed?",
        ] {
            assert!(screen(120, 40, dialog).shows_dialog(), "{dialog}");
        }
    }

    /// The output Claude Code 2.1.349 wrote, up to the dialog, in pieces.
    #[test]
    fn the_recorded_dialogs_of_2_1_349_are_seen() {
        let recorded: [(&str, u16, &[u8]); 5] = [
            (
                "permission",
                120,
                include_bytes!("fixtures/claude-2.1.349/permission.bin"),
            ),
            (
                "question",
                120,
                include_bytes!("fixtures/claude-2.1.349/question.bin"),
            ),
            (
                "plan",
                120,
                include_bytes!("fixtures/claude-2.1.349/plan.bin"),
            ),
            (
                "subagent",
                120,
                include_bytes!("fixtures/claude-2.1.349/subagent-permission.bin"),
            ),
            (
                "narrow",
                44,
                include_bytes!("fixtures/claude-2.1.349/permission-44-columns.bin"),
            ),
        ];
        for (name, cols, bytes) in recorded {
            let mut s = PaneScreen::new(cols, 40);
            assert!(!s.shows_dialog());
            bytes.chunks(256).for_each(|chunk| s.feed(chunk));
            assert!(s.shows_dialog(), "{name}:\n{}", text(&s));
        }
    }

    #[test]
    fn a_recorded_dialog_is_gone_after_its_answer() {
        let mut s = PaneScreen::new(120, 40);
        let mut seen = vec![false];
        for chunk in include_bytes!("fixtures/claude-2.1.349/permission-allowed.bin").chunks(256) {
            s.feed(chunk);
            if seen.last() != Some(&s.shows_dialog()) {
                seen.push(s.shows_dialog());
            }
        }
        assert_eq!(seen, [false, true, false]);
    }

    #[test]
    fn a_running_turn_and_an_idle_box_are_no_dialog() {
        for text in [
            "",
            "✢ Choreographing…\n❯\n  ⏸ manual mode on · esc to interrupt · ← for agents",
            "❯ Try \"how do I log an error?\"\n  ⏸ manual mode on · ? for shortcuts",
            "  ←/→ to switch · esc to close",
        ] {
            assert!(!screen(120, 40, text).shows_dialog(), "{text}");
        }
    }

    #[test]
    fn words_wrapped_over_two_rows_are_seen() {
        assert!(screen(30, 10, " tab to amend · esc to\n cancel").shows_dialog());
        assert!(screen(30, 10, "  Would you like to\n  proceed?").shows_dialog());
    }

    #[test]
    fn a_dialog_that_was_cleared_is_gone() {
        let mut s = screen(80, 10, " esc to cancel");
        s.feed(b"\x1b[2J\x1b[H");
        assert!(!s.shows_dialog());
    }

    #[test]
    fn shrinking_keeps_the_dialog_at_the_bottom() {
        let mut s = screen(40, 5, "one\ntwo\nthree\n ❯ 1. Yes\n esc to cancel");
        s.resize(40, 3);
        assert_eq!(text(&s), "three\n ❯ 1. Yes\n esc to cancel");
        assert!(s.shows_dialog());
    }

    #[test]
    fn shrinking_drops_blank_rows_under_the_cursor_first() {
        let mut s = screen(20, 5, "one\ntwo\nthree");
        s.resize(20, 3);
        assert_eq!(text(&s), "one\ntwo\nthree");
    }

    /// A release build aborts on a panic, so no output and no size may cause one.
    #[test]
    fn no_output_and_no_size_panics() {
        let parts: [&[u8]; 12] = [
            b"\x1b[999;999H",
            b"\x1b[0;0r",
            b"\x1b[5;2r",
            b"\x1b[65535S",
            b"\x1b[65535L\x1b[65535M",
            b"\x1b[99999999999999X",
            "漢字 ❯ ế 👩‍👩‍👧".as_bytes(),
            b"\xff\xfe\x1b]0;title",
            b"\x1b[?1049h\x1b[2J",
            b"\x1b[?1049l\x1b8\x1b7",
            b"\x1b[65535P\x1b[65535@\x1b[K",
            b"\r\n\t\x08\x1bM\x1bD",
        ];
        let mut s = PaneScreen::new(80, 24);
        let mut seed = 7u32;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) as usize % n
        };
        for _ in 0..3_000 {
            s.feed(parts[next(parts.len())]);
            if next(20) == 0 {
                s.resize(next(60) as u16, next(30) as u16);
            }
            if next(50) == 0 {
                s.shows_dialog();
            }
        }
    }
}
