//! What a pane's terminal shows, kept by the backend so a dialog is seen while the window is hidden.

use std::num::NonZero;

/// Words that only a dialog waiting for the user holds, in lower case: 2.1.332 writes "Esc to cancel".
const DIALOG_WORDS: [&str; 2] = ["esc to cancel", "would you like to proceed?"];
/// Enough for the top of a panel taller than the screen.
const PANEL_HISTORY_ROWS: usize = 200;

pub struct PaneScreen {
    parser: vt100::Parser,
}

impl PaneScreen {
    pub fn new(cols: u16, rows: u16) -> Self {
        PaneScreen {
            parser: vt100::Parser::new(size(rows), size(cols), PANEL_HISTORY_ROWS),
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) {
        self.parser.process(bytes);
    }

    pub fn size(&self) -> (u16, u16) {
        let (rows, cols) = self.parser.screen().size();
        (cols.get(), rows.get())
    }

    pub fn resize(&mut self, cols: u16, rows: u16) {
        self.parser.screen_mut().set_size(size(rows), size(cols));
    }

    /// The rows as drawn, one line each: a wrapped row is not joined to the next.
    pub fn text(&self) -> String {
        let rows: Vec<String> = self.rows().into_iter().map(|row| row.text).collect();
        rows.join("\n").trim_end_matches('\n').to_string()
    }

    /// Claude Code hides the cursor while a panel or a box has the keys and shows it in its input bar.
    pub fn cursor_hidden(&self) -> bool {
        self.parser.screen().hide_cursor()
    }

    /// The rows that scrolled off the top, oldest first.
    pub fn scrolled_rows(&mut self) -> Vec<String> {
        let cols = self.parser.screen().size().1.get();
        let screen = self.parser.screen_mut();
        // vt100 clamps the offset to the rows it kept.
        screen.set_scrollback(usize::MAX);
        let kept = screen.scrollback();
        let rows = (1..=kept)
            .rev()
            .map(|back| {
                screen.set_scrollback(back);
                screen.rows(0, cols).next().unwrap_or_default()
            })
            .collect();
        screen.set_scrollback(0);
        rows
    }

    /// Whether a dialog that waits for the user is on the screen. A narrow pane wraps its words.
    pub fn shows_dialog(&self) -> bool {
        let contents = self.parser.screen().contents().to_lowercase();
        let text = contents.split_whitespace().collect::<Vec<_>>().join(" ");
        DIALOG_WORDS.iter().any(|words| text.contains(words))
    }
}

/// What Claude Code's input box holds, read off the screen (RULE-12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputBox {
    /// Nothing but the dim placeholder or a dim suggestion.
    Empty,
    /// Typed or put back text, its rows joined by line breaks.
    Text(String),
    /// No input box the reader knows.
    Missing,
}

/// The footer of a running turn; a narrow pane cuts it off, then only the progress line tells.
const WORKING_MARK: &str = "esc to interrupt";
/// How many rows above the box's top rule the progress line may sit: a notice or a blank row comes between.
const PROGRESS_REACH: usize = 2;
/// Where a notice drawn at the right edge starts at the earliest.
const NOTICE_INDENT: usize = 10;
/// Task list marks; a long task is cut with `…`.
const TASK_GLYPHS: [char; 3] = ['✔', '◻', '◼'];
/// Markdown bullets of a reply.
const BULLET_GLYPHS: [char; 3] = ['-', '*', '•'];
/// The bar down the left of a tool result's wrapped lines.
const RESULT_BAR: char = '│';
/// `●` starts reply and tool rows and `❯` a prompt echo; either may end in `…`.
const NEVER_SPINNER_GLYPHS: [char; 2] = ['●', '❯'];

/// One screen row: its text, trailing blanks cut, and the dim flag of each char.
struct Row {
    text: String,
    dim: Vec<bool>,
    wrapped: bool,
}

impl PaneScreen {
    /// Claude Code's input box: the last `❯` row right under a `─` rule, its continuation rows indented two
    /// spaces, closed by a second rule.
    pub fn input_box(&self) -> InputBox {
        let Some(lines) = self.box_rows() else {
            return InputBox::Missing;
        };
        if is_empty_box(&lines) {
            return InputBox::Empty;
        }
        let first = lines[0].text.trim_start_matches('❯');
        let first = first.strip_prefix([' ', '\u{a0}']).unwrap_or(first);
        let rest = lines[1..].iter().map(|row| row.text.strip_prefix("  ").unwrap_or(&row.text));
        let text = std::iter::once(first).chain(rest).map(str::trim_end).collect::<Vec<_>>().join("\n");
        InputBox::Text(text.trim_end_matches('\n').to_string())
    }

    /// The prompt suggestion Claude Code draws dim in its empty one-row box (SRS-FR-210). The `Try "…"`
    /// placeholder is drawn the same way, so it is told apart by its wording.
    pub fn suggestion(&self) -> Option<String> {
        let lines = self.box_rows()?;
        if lines.len() != 1 || !is_empty_box(&lines) {
            return None;
        }
        let text = lines[0].text.trim_start_matches('❯').trim();
        (!text.is_empty() && !text.starts_with("Try \"")).then(|| text.to_string())
    }

    /// The rows of the input box, from its `❯` row to the row above its closing rule.
    fn box_rows(&self) -> Option<Vec<Row>> {
        let mut rows = self.rows();
        let cols = self.parser.screen().size().1.get();
        let is_rule = |row: &Row| is_rule(&row.text, cols);
        let prompt = (1..rows.len()).rev().find(|&at| is_prompt_row(&rows[at].text) && is_rule(&rows[at - 1]))?;
        let close = (prompt + 1..rows.len()).find(|&at| !(rows[at].text.is_empty() || rows[at].text.starts_with("  ")))?;
        if !is_rule(&rows[close]) {
            return None;
        }
        rows.truncate(close);
        Some(rows.split_off(prompt))
    }

    /// A turn runs: its footer offers to interrupt it, or its progress line sits above the input box.
    pub fn shows_turn(&self) -> bool {
        let rows = self.rows();
        let cols = self.parser.screen().size().1.get();
        let bottom = rows.iter().rposition(|row| is_rule(&row.text, cols));
        // Under the input box, as a reply above it may quote the footer's words; anywhere when no box shows.
        let footer = &rows[bottom.map_or(0, |at| at + 1)..];
        if footer.iter().any(|row| row.text.to_lowercase().contains(WORKING_MARK)) {
            return true;
        }
        let Some(bottom) = bottom else { return false };
        let Some(top) = rows[..bottom].iter().rposition(|row| is_rule(&row.text, cols)) else { return false };
        let lines = logical_lines(&rows[..top]);
        if lines[lines.len().saturating_sub(PROGRESS_REACH)..].iter().any(|line| looks_like_spinner(line)) {
            return true;
        }
        let mut blanks = 0;
        for line in lines.iter().rev() {
            if line.trim().is_empty() {
                blanks += 1;
                if blanks > 1 {
                    return false;
                }
            } else if !is_turn_row(line) {
                return looks_like_spinner(line);
            }
        }
        false
    }

    /// Whether the session asked for bracketed paste, so a pasted line break does not submit.
    pub fn bracketed_paste(&self) -> bool {
        self.parser.screen().bracketed_paste()
    }

    fn rows(&self) -> Vec<Row> {
        let screen = self.parser.screen();
        let (rows, cols) = (screen.size().0.get(), screen.size().1.get());
        (0..rows)
            .map(|r| {
                let (mut text, mut dim) = (String::new(), Vec::new());
                for c in 0..cols {
                    let Some(cell) = screen.cell(r, c) else { continue };
                    if cell.is_wide_continuation() {
                        continue;
                    }
                    let chars = if cell.has_contents() { cell.contents() } else { " " };
                    for ch in chars.chars() {
                        text.push(ch);
                        dim.push(cell.dim());
                    }
                }
                let end = text.trim_end().chars().count();
                Row { text: text.chars().take(end).collect(), dim: dim[..end].to_vec(), wrapped: screen.row_wrapped(r) }
            })
            .collect()
    }
}

/// Nothing but dim text or blanks after the `❯`.
fn is_empty_box(lines: &[Row]) -> bool {
    let typed = |row: &Row, skip: usize| row.text.chars().zip(&row.dim).skip(skip).any(|(c, &dim)| !c.is_whitespace() && !dim);
    !typed(&lines[0], 1) && !lines[1..].iter().any(|row| typed(row, 0))
}

/// A rule at least half the screen wide: the input box spans it.
fn is_rule(text: &str, cols: u16) -> bool {
    let count = text.chars().count();
    count > 0 && count * 2 >= usize::from(cols) && text.chars().all(|c| c == '─')
}

/// A `❯` row that is not a menu choice such as `❯ 1. Yes`.
fn is_prompt_row(text: &str) -> bool {
    let Some(rest) = text.strip_prefix('❯') else { return false };
    if !(rest.is_empty() || rest.starts_with([' ', '\u{a0}'])) {
        return false;
    }
    let rest = rest.trim_start();
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    !(digits > 0 && rest[digits..].starts_with(". "))
}

/// The rows as lines: a row the terminal wrapped goes on with the next.
fn logical_lines(rows: &[Row]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut joining = false;
    for row in rows {
        match lines.last_mut() {
            Some(last) if joining => last.push_str(&row.text),
            _ => lines.push(row.text.clone()),
        }
        joining = row.wrapped;
    }
    lines
}

/// A turn's progress line: a glyph, a word and an ellipsis, such as `· Catapulting… (2s · thinking)`.
fn looks_like_spinner(line: &str) -> bool {
    let line = line.trim();
    let mut chars = line.chars();
    let Some(glyph) = chars.next() else { return false };
    let rest = chars.as_str();
    !glyph.is_alphanumeric()
        && !TASK_GLYPHS.contains(&glyph)
        && !BULLET_GLYPHS.contains(&glyph)
        && glyph != RESULT_BAR
        && !NEVER_SPINNER_GLYPHS.contains(&glyph)
        && rest.starts_with(' ')
        && rest.trim_start().starts_with(char::is_alphabetic)
        && (line.ends_with('…') || line.contains("… ("))
}

/// A row a running turn draws between its progress line and the box: a right-edge notice, a `⎿` tip, a task row.
fn is_turn_row(line: &str) -> bool {
    let text = line.trim();
    let indent = line.len() - line.trim_start().len();
    indent >= NOTICE_INDENT || text.starts_with('⎿') || text.starts_with(TASK_GLYPHS) || text.starts_with("… +") || is_task_header(text)
}

/// `6 tasks (3 done, 3 open)` or `1 task (…`.
fn is_task_header(text: &str) -> bool {
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && [" tasks (", " task ("].iter().any(|word| text[digits..].starts_with(word))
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

fn recorded(name: &str, cols: u16) -> PaneScreen {
        let bytes = match name {
            "idle" => include_bytes!("fixtures/claude-2.1.352/idle.bin").as_slice(),
            "typed" => include_bytes!("fixtures/claude-2.1.352/typed.bin"),
            "running" => include_bytes!("fixtures/claude-2.1.352/running.bin"),
            "running-16" => include_bytes!("fixtures/claude-2.1.352/running-16.bin"),
            "after-esc" => include_bytes!("fixtures/claude-2.1.352/after-esc.bin"),
            "after-esc-16" => include_bytes!("fixtures/claude-2.1.352/after-esc-16.bin"),
            "done" => include_bytes!("fixtures/claude-2.1.352/done.bin"),
            "permission" => include_bytes!("fixtures/claude-2.1.349/permission.bin"),
            _ => unreachable!(),
        };
        let mut s = PaneScreen::new(cols, 40);
        bytes.chunks(256).for_each(|chunk| s.feed(chunk));
        s
    }

    fn text_box(text: &str) -> InputBox {
        InputBox::Text(text.into())
    }

    #[test]
    fn the_recorded_input_box_is_read() {
        for (name, cols, input, turn) in [
            ("idle", 120, InputBox::Empty, false),
            ("typed", 120, text_box("hello"), false),
            ("running", 120, InputBox::Empty, true),
            ("running-16", 16, InputBox::Empty, true),
            ("after-esc", 120, text_box("SLOWX go"), false),
            ("after-esc-16", 16, text_box("SLOWX go"), false),
            ("done", 120, InputBox::Empty, false),
        ] {
            let s = recorded(name, cols);
            assert_eq!(s.input_box(), input, "{name}:\n{}", text(&s));
            assert_eq!(s.shows_turn(), turn, "{name}:\n{}", text(&s));
        }
    }

    #[test]
    fn a_dialog_has_no_input_box() {
        assert_eq!(recorded("permission", 120).input_box(), InputBox::Missing);
    }

    const RULE: &str = "────────────────────────────────────────";

    fn boxed(above: &str, input: &str) -> PaneScreen {
        screen(40, 12, &format!("{above}\n{RULE}\n{input}\n{RULE}\n  ⏸ manual mode on"))
    }

    #[test]
    fn dim_text_in_the_box_is_a_placeholder() {
        let s = boxed("● Done.", "❯ \x1b[2mTry \"fix lint errors\"\x1b[0m");
        assert_eq!(s.input_box(), InputBox::Empty);
        let s = boxed("● Done.", "❯ \x1b[2mTry\x1b[0m fix");
        assert_eq!(s.input_box(), text_box("Try fix"));
    }

    #[test]
    fn a_dim_suggestion_in_an_empty_box_is_read() {
        let s = boxed("● Done.", "❯ \x1b[2mrun the tests\x1b[0m");
        assert_eq!(s.suggestion(), Some("run the tests".to_string()));
        let s = boxed("● Done.", "❯\u{a0}\x1b[2m/dev-bug sửa phía app\x1b[0m");
        assert_eq!(s.suggestion(), Some("/dev-bug sửa phía app".to_string()));
    }

    #[test]
    fn placeholder_typed_text_and_tall_boxes_hold_no_suggestion() {
        for input in [
            "❯ \x1b[2mTry \"fix lint errors\"\x1b[0m",
            "❯ hello",
            "❯ \x1b[2mrun\x1b[0m the tests",
            "❯ ",
            "❯ \x1b[2m2. run the tests\x1b[0m",
            "❯ \x1b[2mrun\x1b[0m\n  \x1b[2mthe tests\x1b[0m",
        ] {
            assert_eq!(boxed("● Done.", input).suggestion(), None, "{input:?}");
        }
        assert_eq!(recorded("permission", 120).suggestion(), None);
        assert_eq!(recorded("typed", 120).suggestion(), None);
    }

    #[test]
    fn lines_of_the_box_are_joined_with_line_breaks() {
        let s = boxed("● Done.", "❯ sửa lỗi đăng nhập\n  rồi chạy test");
        assert_eq!(s.input_box(), text_box("sửa lỗi đăng nhập\nrồi chạy test"));
    }

    #[test]
    fn no_box_without_both_rules() {
        for text in [
            "❯ hello\n  ⏸ manual mode on",
            &format!("{RULE}\n❯ hello"),
            &format!("{RULE}\n❯ 1. Yes\n{RULE}"),
            "",
        ] {
            assert_eq!(screen(40, 12, text).input_box(), InputBox::Missing, "{text}");
        }
    }

    #[test]
    fn a_short_rule_is_no_box_border() {
        let s = screen(40, 12, "──────\n❯ hello\n──────");
        assert_eq!(s.input_box(), InputBox::Missing);
    }

    #[test]
    fn a_progress_line_above_the_box_is_a_turn() {
        for above in [
            "✶ Catapulting… (2s · thinking)",
            "· Swirling…",
            "✻ Brewing…\n  ⎿  Tip: use /btw for a side question",
            "✢ Sketching…\n\n                      ◐ medium · /effort",
            "✳ Thinking…\n  ◻ Fix login\n  ◼ Run tests",
        ] {
            assert!(boxed(above, "❯ ").shows_turn(), "{above}");
        }
    }

    #[test]
    fn rows_ending_in_an_ellipsis_are_no_progress_line() {
        for above in [
            "● Reading the files…",
            "❯ go on…",
            "  ◻ Fix the redirect after login so that it…",
            "- step one…",
            "  │ the hook said no because the file was…",
            "✻ Cogitated for 0s · done 9:33 PM",
            "Wait for it…\nplain prose under it",
        ] {
            assert!(!boxed(above, "❯ ").shows_turn(), "{above}");
        }
    }

    #[test]
    fn the_working_words_in_a_reply_are_no_turn() {
        let s = screen(60, 12, &format!("● Press esc to interrupt a turn.\n\n{RULE}\n❯\n{RULE}\n  ⏸ manual mode on"));
        assert!(!s.shows_turn());
    }

    #[test]
    fn the_working_footer_is_a_turn() {
        let s = screen(60, 12, &format!("{RULE}\n❯\n{RULE}\n  ⏸ manual mode on · esc to interrupt"));
        assert!(s.shows_turn());
    }

    #[test]
    fn bracketed_paste_follows_the_session() {
        assert!(recorded("idle", 120).bracketed_paste());
        let mut s = PaneScreen::new(80, 24);
        assert!(!s.bracketed_paste());
        s.feed(b"\x1b[?2004h");
        assert!(s.bracketed_paste());
    }

    #[test]
    fn the_cursor_is_hidden_only_between_hide_and_show() {
        let mut s = PaneScreen::new(20, 5);
        assert!(!s.cursor_hidden());
        s.feed(b"\x1b[?25l");
        assert!(s.cursor_hidden());
        s.feed(b"\x1b[?25h");
        assert!(!s.cursor_hidden());
    }

    #[test]
    fn rows_that_scrolled_off_are_read_back_and_leave_the_screen_alone() {
        let mut s = screen(40, 2, "one\n\n  three\nfour\nfive");
        assert_eq!(s.scrolled_rows(), ["one", "", "  three"]);
        assert_eq!(s.text(), "four\nfive");
        assert_eq!(text(&s), "four\nfive");
    }

    /// In the recorded 2.1.357 fullscreen screens a blank row wraps into the next and pushed its text a row's width right.
    #[test]
    fn the_text_keeps_each_row_on_its_own_line() {
        let s = screen(10, 4, &format!("{}  x\nnext", " ".repeat(10)));
        assert_eq!(s.text(), "\n  x\nnext");
    }

    #[test]
    fn only_the_last_200_scrolled_rows_are_kept() {
        let mut s = PaneScreen::new(10, 1);
        for n in 0..=205 {
            s.feed(format!("\r\n{n}").as_bytes());
        }
        let rows = s.scrolled_rows();
        assert_eq!((rows.len(), rows.last().unwrap().as_str()), (PANEL_HISTORY_ROWS, "204"));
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
                s.input_box();
                s.shows_turn();
            }
        }
    }
}
