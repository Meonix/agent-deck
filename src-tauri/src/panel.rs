//! The command panel Claude Code draws over its input bar (`/model`, `/btw`, `/usage`), read off the pane's screen
//! (SRS-FR-221). Ported from agent-deck-remote's `guard.rs`.

use serde::{Deserialize, Serialize};

/// Claude Code 2.1.349 and later write their hints in lower case, 2.1.332 wrote "Esc to cancel".
const WORKING_MARK: &str = "esc to interrupt";
const PANEL_HINT: &str = "esc to ";
/// How a side question panel ends.
const PANEL_CLOSE_HINT: &str = "esc to close";
/// The line Claude Code leaves in the conversation for the side question, above its panel.
const SIDE_QUESTION_ECHO: &str = "❯ /btw";
const SIDE_QUESTION_LINE: &str = "  /btw ";
const SIDE_ANSWER_INDENT: usize = 4;
/// A narrow screen wraps the hint over this many lines at most.
const PANEL_HINT_LINES: usize = 3;
/// Claude Code 2.1.332 indents a command panel by at least this much, a tool permission box by 1 and a question box by 0.
const COMMAND_PANEL_INDENT: usize = 2;
const MAX_BAR_LINES: usize = 20;

/// Footers of the boxes that ask to run a tool, answer a question or trust an MCP server; 2.1.349 turned the question
/// box's footer around.
const ASKING_FOOTERS: [&str; 4] = ["tab to amend", "enter to select · ↑/↓ to navigate", "↑/↓ to navigate · enter to select", "esc to reject"];
/// Rows from the bottom that may hold such a footer: a task list can sit under it.
const ASKING_FOOTER_REACH: usize = 12;
/// The first choice of every captured tool permission and plan box.
const ASKING_FIRST_CHOICE: &str = "1. Yes";
const BYPASS_CHOICE: &str = "Yes, I accept";
/// The trust box's first choice, from agent-deck-remote's `trust_prompt.rs`.
const TRUST_CHOICE: &str = "Yes, I trust this folder";
/// From the text of claude 2.1.332's MCP input box, which has not been captured.
const MCP_INPUT_MARK: &str = "requests your input";

fn lower_contains(text: &str, words: &str) -> bool {
    text.to_lowercase().contains(words)
}

fn lower_ends_with(text: &str, words: &str) -> bool {
    text.to_lowercase().ends_with(words)
}

fn is_rule(line: &str) -> bool {
    let line = line.trim();
    line.chars().count() >= 10 && line.chars().all(|c| c == '─')
}

fn last_line(screen: &str) -> Option<&str> {
    screen.lines().rev().find(|line| !line.trim().is_empty())
}

/// The line right under the last border: notices can add lines under the footer.
fn line_under_border(screen: &str) -> Option<&str> {
    let lines: Vec<&str> = screen.lines().filter(|line| !line.trim().is_empty()).collect();
    let border = lines.iter().rposition(|line| is_rule(line))?;
    lines.get(border + 1).copied()
}

/// "esc to <word>" ending the hint or its last line, so a tip such as "double tap esc to clear input" is none.
fn ends_with_esc_hint(lines: &[&str]) -> bool {
    // Read in any case, "esc to interrupt" in a running turn's footer would pass for a hint.
    let ends = |text: &str| {
        let text = text.to_lowercase().replace(WORKING_MARK, "");
        let last = text.rsplit('·').next().unwrap_or_default().trim();
        last.strip_prefix(PANEL_HINT).is_some_and(|key| !key.is_empty() && !key.contains(char::is_whitespace))
    };
    ends(&panel_hint(lines)) || lines.last().is_some_and(|line| ends(line))
}

fn footer_has(screen: &str, mark: &str) -> bool {
    last_line(screen).is_some_and(|line| lower_contains(line, mark)) || line_under_border(screen).is_some_and(|line| lower_contains(line, mark))
}

fn starts_with_option_number(text: &str) -> bool {
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && text[digits..].starts_with('.')
}

/// The input box whose bottom rule is at `bottom`; `None` without a top rule, or with a rule or a `❯` line right above
/// it (a torn redraw).
fn bar_box<'a, 'b>(lines: &'b [&'a str], bottom: usize) -> Option<&'b [&'a str]> {
    let top = lines[..bottom].iter().rposition(|line| is_rule(line))?;
    if top > 0 {
        let above = lines[top - 1];
        if is_rule(above) || above.starts_with('❯') {
            return None;
        }
    }
    Some(&lines[top + 1..bottom])
}

/// At most 20 lines, the `❯` prompt line first and indented continuations after it; no menu choice, slash command or
/// mention being typed. The 2.1.357 empty bar is a bare `❯` once the row's trailing blanks are cut.
fn bar_box_has_prompt_shape(lines: &[&str], bottom: usize) -> bool {
    let Some((first, continuation)) = bar_box(lines, bottom).and_then(<[&str]>::split_first) else { return false };
    if continuation.len() >= MAX_BAR_LINES || !continuation.iter().all(|line| line.starts_with("  ")) {
        return false;
    }
    first
        .strip_prefix('❯')
        .filter(|rest| rest.is_empty() || rest.starts_with(char::is_whitespace))
        .map(str::trim)
        .is_some_and(|text| !starts_with_option_number(text) && !text.starts_with('/') && !text.contains('@'))
}

fn non_empty_lines(screen: &str) -> Vec<&str> {
    screen.lines().map(str::trim_end).filter(|line| !line.trim().is_empty()).collect()
}

/// The text of the panel a slash command opens over the input bar, or `None`. Never a tool permission, question, plan
/// or trust box.
pub fn panel_text(screen: &str) -> Option<String> {
    panel_text_under(screen, &[])
}

/// `panel_text` with `top`, the rows of a cut panel that scrolled off.
pub fn panel_text_under(screen: &str, top: &[String]) -> Option<String> {
    if shows_asking_box(screen) {
        return None;
    }
    let lines: Vec<&str> = screen.lines().collect();
    let mut below = bordered_panel(&lines).or_else(|| command_panel(&lines))?;
    if panel_is_cut(screen) {
        below.splice(0..0, top.iter().map(String::as_str));
    }
    Some(without_shared_indent(&below))
}

fn without_shared_indent(lines: &[&str]) -> String {
    let indent = lines.iter().map(|line| indent_of(line)).min().unwrap_or(0);
    lines.iter().map(|line| &line[indent..]).collect::<Vec<_>>().join("\n")
}

/// Where a panel may be on a screen.
pub struct PanelArea {
    text: String,
    above_bar: bool,
}

impl PanelArea {
    /// During a turn Claude Code 2.1.332 draws a panel above a live input bar. The words of a panel may stand there in
    /// a reply too, so that area counts only with both signs of an open panel: no cursor and no offer to interrupt.
    pub fn of(screen: &str, cursor_hidden: bool) -> PanelArea {
        let above = if cursor_hidden { above_live_bar(screen) } else { None };
        PanelArea { above_bar: above.is_some(), text: above.unwrap_or_else(|| screen.to_string()) }
    }

    /// Over a live bar, where an Esc with no panel open stops the turn.
    pub fn is_above_bar(&self) -> bool {
        self.above_bar
    }

    /// A command panel that fills the area, so its top may have scrolled off.
    pub fn is_cut(&self) -> bool {
        panel_is_cut(&self.text) && self.side_question().is_none()
    }

    /// The panel in the area, with `top`, the rows of a cut one that scrolled off.
    pub fn panel(&self, top: &[String]) -> Option<String> {
        match self.side_question() {
            Some(lines) => Some(without_shared_indent(&lines)),
            None => panel_text_under(&self.text, top),
        }
    }

    fn side_question(&self) -> Option<Vec<&str>> {
        if !self.above_bar {
            return None;
        }
        side_question_above_bar(&self.text.lines().collect::<Vec<_>>())
    }
}

fn above_live_bar(screen: &str) -> Option<String> {
    if footer_has(screen, WORKING_MARK) {
        return None;
    }
    let lines: Vec<&str> = screen.lines().collect();
    let bottom = lines.iter().rposition(|line| is_rule(line))?;
    let top = lines[..bottom].iter().rposition(|line| is_rule(line))?;
    let footer = filled(&lines[bottom + 1..]);
    let is_bar = bar_box_has_prompt_shape(&lines, bottom) && !footer.iter().any(|line| lower_contains(line, PANEL_HINT));
    is_bar.then(|| lines[..top].join("\n"))
}

/// Above a live bar a `/btw` panel has neither a rule nor the line of its command: it starts at its questions, the
/// earlier ones first.
fn side_question_above_bar<'a>(lines: &[&'a str]) -> Option<Vec<&'a str>> {
    let under_rule = lines.iter().rposition(|line| is_rule(line)).map_or(0, |rule| rule + 1);
    let lines = &lines[under_rule..];
    let last = lines.iter().rposition(|line| line.starts_with(SIDE_QUESTION_LINE))?;
    let questions = lines[..=last].iter().rev().take_while(|line| line.starts_with(SIDE_QUESTION_LINE)).count();
    let below = filled(&lines[last + 1..]);
    let answer = below.iter().take_while(|line| indent_of(line) >= SIDE_ANSWER_INDENT).count();
    let hint = &below[answer..];
    let closes = hint.len() <= PANEL_HINT_LINES && hint.iter().all(|line| in_command_panel(line)) && lower_ends_with(&panel_hint(hint), PANEL_CLOSE_HINT);
    closes.then(|| filled(&lines[last + 1 - questions..]))
}

/// Wants the whole screen. It looks at the choices and footer, which a box draws below the command, not at words the
/// conversation may use.
pub fn shows_asking_box(screen: &str) -> bool {
    let lines = non_empty_lines(screen);
    let choice = |line: &&str| {
        let text = line.trim().trim_start_matches('❯').trim_start();
        text.starts_with(ASKING_FIRST_CHOICE) || text == BYPASS_CHOICE || text == TRUST_CHOICE || text.contains(MCP_INPUT_MARK)
    };
    // A narrow screen wraps a footer over two lines.
    let tail = lines[lines.len().saturating_sub(ASKING_FOOTER_REACH)..].iter().flat_map(|line| line.split_whitespace()).collect::<Vec<_>>().join(" ");
    lines.iter().any(choice) || ASKING_FOOTERS.iter().any(|footer| lower_contains(&tail, footer))
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

fn filled<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    lines.iter().map(|line| line.trim_end()).filter(|line| !line.is_empty()).collect()
}

/// The fullscreen renderer draws a `▔` border over its panels.
fn bordered_panel<'a>(lines: &[&'a str]) -> Option<Vec<&'a str>> {
    let border = lines.iter().rposition(|line| line.trim_start().chars().take(10).filter(|&c| c == '▔').count() == 10)?;
    let below = filled(&lines[border + 1..]);
    (!below.is_empty() && below.iter().all(|line| !is_rule(line))).then_some(below)
}

/// A command panel that fills the screen, so its top may have scrolled off.
pub fn panel_is_cut(screen: &str) -> bool {
    let lines: Vec<&str> = screen.lines().collect();
    !lines.iter().rev().any(|line| is_rule(line)) && bordered_panel(&lines).is_none() && side_question_start(&lines, 0).is_none() && command_panel(&lines).is_some()
}

/// The rows of a panel above the screen's first line, as long as they can be told to belong to it.
#[derive(Debug, Default)]
pub struct PanelTop {
    history: Vec<String>,
    first_line: String,
    rows: Vec<String>,
    /// The history whose rows are no longer part of the panel.
    forgotten: Vec<String>,
}

impl PanelTop {
    pub fn rows(&self) -> &[String] {
        &self.rows
    }

    /// Takes the scrolled rows and the area of a cut panel. A first line that changed while nothing scrolled off is
    /// another panel drawn over this one.
    pub fn follow(&mut self, history: Vec<String>, area: &PanelArea) {
        let first_line = area.text.lines().find(|line| !line.trim().is_empty()).unwrap_or_default();
        if history != self.history {
            self.rows = scrolled_top(rows_after(&self.forgotten, &history));
            if area.above_bar {
                drop_rows_drawn_again(&mut self.rows);
            }
            self.history = history;
            self.first_line = first_line.to_string();
        } else if first_line != self.first_line {
            self.rows.clear();
        }
    }

    /// No row kept so far fits what is drawn next: after a resize Claude 2.1.332 draws a panel again only as far as the
    /// screen shows, and above a live bar another tab leaves rows of the one before it.
    pub fn forget(&mut self, history: Vec<String>) {
        self.rows.clear();
        self.forgotten = history.clone();
        self.history = history;
    }
}

/// A running turn draws the screen again and again, and each time the rows over the panel's visible part may scroll
/// off once more. What follows the last new row is such a repeat, up to the row right above the screen.
fn drop_rows_drawn_again(rows: &mut Vec<String>) {
    let Some(last) = rows.last().cloned() else { return };
    let newest = (0..rows.len()).rev().find(|&at| !rows[..at].contains(&rows[at])).unwrap_or(0);
    let end = (newest..rows.len()).find(|&at| rows[at] == last).unwrap_or(newest);
    rows.truncate(end + 1);
}

/// The rows of `now` that came after `before`, whose oldest rows may have been dropped since.
fn rows_after<'a>(before: &[String], now: &'a [String]) -> &'a [String] {
    let kept = (0..before.len()).map(|dropped| &before[dropped..]).find(|kept| now.starts_with(kept));
    &now[kept.map_or(0, |kept| kept.len())..]
}

/// The rows under the last rule. A panel drawn again without a rule repeats its first line; it starts at the last one.
fn scrolled_top(history: &[String]) -> Vec<String> {
    let Some(rule) = history.iter().rposition(|row| is_rule(row)) else { return Vec::new() };
    let under: Vec<&str> = history[rule + 1..].iter().map(String::as_str).collect();
    let rows = filled(&under);
    let start = rows.first().and_then(|first| rows.iter().rposition(|row| row == first)).unwrap_or(0);
    let rows = &rows[start..];
    if rows.iter().all(|row| in_command_panel(row)) { rows.iter().map(|row| row.to_string()).collect() } else { Vec::new() }
}

fn in_command_panel(line: &str) -> bool {
    indent_of(line) >= COMMAND_PANEL_INDENT || is_scroll_hint(line)
}

/// A key the panel card can press, by its name on the pane channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PanelKeyName {
    Up,
    Down,
    Left,
    Right,
    Space,
    Enter,
    Close,
}

const LIST_POINTER: char = '❯';
const ARROW_KEYS: [char; 2] = ['↑', '↓'];
const SPACE_KEY: &str = "space";
const ENTER_KEY: &str = "enter";
const TAB_KEYS: &str = "←/→";
const SHIFTED_TAB_KEYS: &str = "⇧←/→";
/// Fewer names than this in a row are a title with a gap, not tabs.
const MIN_TABS: usize = 3;
const TAB_GAP: &str = "  ";

/// The keys `panel` listens to. Hints leave keys out: a `❯` list may not name its arrows, nor a row of tabs its own.
pub fn panel_keys(panel: &str) -> Vec<PanelKeyName> {
    let lines: Vec<&str> = panel.lines().collect();
    let hint = panel_hint(&lines);
    let words: Vec<String> = hint.to_lowercase().split(|c: char| !c.is_alphanumeric()).map(str::to_string).collect();
    let names = |key: &str| words.iter().any(|word| word == key);
    let list = lines.iter().any(|line| line.trim_start().starts_with(LIST_POINTER));
    let tabs = lines.first().is_some_and(|line| line.split(TAB_GAP).filter(|name| !name.trim().is_empty()).count() >= MIN_TABS);
    let moves = list || hint.contains(ARROW_KEYS);
    let switches = tabs || hint.replace(SHIFTED_TAB_KEYS, "").contains(TAB_KEYS);
    [
        (PanelKeyName::Up, moves),
        (PanelKeyName::Down, moves),
        (PanelKeyName::Left, switches),
        (PanelKeyName::Right, switches),
        (PanelKeyName::Space, names(SPACE_KEY)),
        (PanelKeyName::Enter, list || names(ENTER_KEY)),
        (PanelKeyName::Close, true),
    ]
    .into_iter()
    .filter_map(|(key, used)| used.then_some(key))
    .collect()
}

fn panel_hint(lines: &[&str]) -> String {
    lines[lines.len().saturating_sub(PANEL_HINT_LINES)..].iter().map(|line| line.trim()).collect::<Vec<_>>().join(" ")
}

/// A panel under a `─` rule; one taller than the screen has no rule left, so there the whole screen must be the panel.
fn command_panel<'a>(lines: &[&'a str]) -> Option<Vec<&'a str>> {
    let under_rule = lines.iter().rposition(|line| is_rule(line)).map_or(0, |rule| rule + 1);
    let top = side_question_start(lines, under_rule).unwrap_or(under_rule);
    let below = filled(&lines[top..]);
    let indented = below.iter().all(|line| in_command_panel(line));
    (indented && ends_with_esc_hint(&below)).then_some(below)
}

/// A `/btw` panel has no rule above it, only the line of its command. The same text right under a rule is an input bar
/// half drawn, and an Esc there could stop a turn.
fn side_question_start(lines: &[&str], under_rule: usize) -> Option<usize> {
    let echo = lines.iter().rposition(|line| line.starts_with('❯'))?;
    let in_bar = under_rule > 0 && echo == under_rule;
    let is_echo = echo >= under_rule && !in_bar && lines[echo].starts_with(SIDE_QUESTION_ECHO);
    (is_echo && lower_ends_with(&panel_hint(&filled(&lines[echo + 1..])), PANEL_CLOSE_HINT)).then_some(echo + 1)
}

/// ` ↑ 31 more lines`, drawn inside a panel taller than the screen.
fn is_scroll_hint(line: &str) -> bool {
    line.starts_with(" ↑ ") && line.ends_with(" more lines")
}

/// Why a panel key was not written; the window shows its own words for each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PanelRefusal {
    NoPanel,
    PanelChanged,
    Failed,
}

/// A key for the panel. `seen` is the panel text the user was looking at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelKey {
    Up,
    Down,
    Left,
    Right,
    Close,
    Enter { seen: String },
    Space { seen: String },
}

const ARROW_LEFT: &[u8] = b"\x1b[D";
const ARROW_RIGHT: &[u8] = b"\x1b[C";
/// The keys that open another tab of a panel; the last two are what a terminal in application cursor mode types.
const TAB_KEY_BYTES: [&[u8]; 4] = [ARROW_LEFT, ARROW_RIGHT, b"\x1bOD", b"\x1bOC"];

pub fn holds_tab_key(typed: &[u8]) -> bool {
    TAB_KEY_BYTES.iter().any(|key| typed.windows(key.len()).any(|part| part == *key))
}

impl PanelKey {
    /// `None` for an unknown name, or Enter or Space without the panel the user saw.
    pub fn parse(key: &str, seen: Option<String>) -> Option<PanelKey> {
        let name: PanelKeyName = serde_json::from_value(serde_json::Value::from(key)).ok()?;
        Some(match name {
            PanelKeyName::Up => PanelKey::Up,
            PanelKeyName::Down => PanelKey::Down,
            PanelKeyName::Left => PanelKey::Left,
            PanelKeyName::Right => PanelKey::Right,
            PanelKeyName::Close => PanelKey::Close,
            PanelKeyName::Enter => PanelKey::Enter { seen: seen? },
            PanelKeyName::Space => PanelKey::Space { seen: seen? },
        })
    }

    pub fn bytes(&self) -> &'static [u8] {
        match self {
            PanelKey::Up => b"\x1b[A",
            PanelKey::Down => b"\x1b[B",
            PanelKey::Left => ARROW_LEFT,
            PanelKey::Right => ARROW_RIGHT,
            PanelKey::Close => b"\x1b",
            PanelKey::Enter { .. } => b"\r",
            PanelKey::Space { .. } => b" ",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane_screen::PaneScreen;
    use PanelKeyName::*;

    /// Claude Code's output as recorded, fed in reads of 256 bytes.
    fn recorded(name: &str) -> PaneScreen {
        let (cols, rows, bytes): (u16, u16, &[u8]) = match name {
            "model" => (120, 40, include_bytes!("fixtures/claude-2.1.357/panel-model.bin")),
            "model-classic" => (120, 40, include_bytes!("fixtures/claude-2.1.357/panel-model-classic.bin")),
            "permissions" => (120, 40, include_bytes!("fixtures/claude-2.1.357/panel-permissions.bin")),
            "permissions-45x14" => (45, 14, include_bytes!("fixtures/claude-2.1.357/panel-permissions-45x14.bin")),
            "btw" => (120, 40, include_bytes!("fixtures/claude-2.1.357/panel-btw.bin")),
            "btw-classic" => (120, 40, include_bytes!("fixtures/claude-2.1.357/panel-btw-classic.bin")),
            "btw-running" => (120, 40, include_bytes!("fixtures/claude-2.1.357/panel-btw-running.bin")),
            "usage" => (120, 40, include_bytes!("fixtures/claude-2.1.357/panel-usage.bin")),
            "permission" => (120, 40, include_bytes!("fixtures/claude-2.1.349/permission.bin")),
            "permission-44" => (44, 40, include_bytes!("fixtures/claude-2.1.349/permission-44-columns.bin")),
            "permission-allowed" => (120, 40, include_bytes!("fixtures/claude-2.1.349/permission-allowed.bin")),
            "question" => (120, 40, include_bytes!("fixtures/claude-2.1.349/question.bin")),
            "plan" => (120, 40, include_bytes!("fixtures/claude-2.1.349/plan.bin")),
            "subagent" => (120, 40, include_bytes!("fixtures/claude-2.1.349/subagent-permission.bin")),
            "idle" => (120, 40, include_bytes!("fixtures/claude-2.1.352/idle.bin")),
            "typed" => (120, 40, include_bytes!("fixtures/claude-2.1.352/typed.bin")),
            "running" => (120, 40, include_bytes!("fixtures/claude-2.1.352/running.bin")),
            "running-16" => (16, 40, include_bytes!("fixtures/claude-2.1.352/running-16.bin")),
            "after-esc" => (120, 40, include_bytes!("fixtures/claude-2.1.352/after-esc.bin")),
            "after-esc-16" => (16, 40, include_bytes!("fixtures/claude-2.1.352/after-esc-16.bin")),
            "done" => (120, 40, include_bytes!("fixtures/claude-2.1.352/done.bin")),
            "shortcuts-help" => (120, 40, include_bytes!("fixtures/claude-2.1.357/shortcuts-help.bin")),
            _ => unreachable!(),
        };
        let mut s = PaneScreen::new(cols, rows);
        bytes.chunks(256).for_each(|chunk| s.feed(chunk));
        s
    }

    fn area(s: &PaneScreen) -> PanelArea {
        PanelArea::of(&s.text(), s.cursor_hidden())
    }

    fn panel(name: &str) -> String {
        let s = recorded(name);
        area(&s).panel(&[]).unwrap_or_else(|| panic!("{name}:\n{}", s.text()))
    }

    const DIALOGS: [&str; 6] = ["permission", "permission-44", "question", "plan", "subagent", "permission-allowed"];
    const INPUT_BARS: [&str; 7] = ["idle", "typed", "running", "running-16", "after-esc", "after-esc-16", "done"];

    #[test]
    fn the_model_list_is_read_under_its_border_in_both_renderers() {
        for name in ["model", "model-classic"] {
            let text = panel(name);
            assert!(text.starts_with("Select model\n"), "{name}: {text}");
            assert!(text.contains("\n  2. Opus") || text.contains("\n❯ 2. Opus"), "{name}: {text}");
            assert!(text.ends_with("◐ Medium effort (default) ←/→ to adjust\n↑/↓ to navigate · s to use this session only · enter to save · esc to cancel"), "{name}: {text}");
            assert_eq!(panel_keys(&text), [Up, Down, Left, Right, Enter, Close], "{name}");
        }
    }

    #[test]
    fn a_down_key_moves_the_pointer_in_the_text() {
        let mut s = PaneScreen::new(120, 40);
        let mut seen: Vec<String> = Vec::new();
        // In small reads: one of 256 bytes ends the first frame and starts the second.
        for chunk in include_bytes!("fixtures/claude-2.1.357/panel-model-classic.bin").chunks(16) {
            s.feed(chunk);
            if let Some(text) = area(&s).panel(&[])
                && seen.last() != Some(&text)
            {
                seen.push(text);
            }
        }
        let first = seen.iter().position(|text| text.contains("❯ 1. Default")).expect("the list as opened");
        let moved = seen.iter().position(|text| text.contains("❯ 2. Opus")).expect("the list after Down");
        assert!(first < moved, "{seen:?}");
    }

    #[test]
    fn the_permissions_panel_takes_its_tabs_and_list() {
        let text = panel("permissions");
        assert!(text.starts_with("Permissions  Recently blocked   Allow   Ask   Deny   Auto mode   Workspace\n"), "{text}");
        assert!(text.ends_with("❯ Add a new rule…\n↓ to navigate · ←/→ to switch · / to search · esc to close"), "{text}");
        assert_eq!(panel_keys(&text), [Up, Down, Left, Right, Enter, Close]);
    }

    #[test]
    fn a_narrow_permissions_panel_keeps_its_wrapped_tabs() {
        let text = panel("permissions-45x14");
        assert!(text.starts_with("Permissions  Recently blocked   Allow\n Ask   Deny   Auto mode   Workspace\n"), "{text}");
        assert!(text.ends_with("/ to search · esc to close"), "{text}");
        assert_eq!(panel_keys(&text), [Up, Down, Left, Right, Enter, Close]);
    }

    #[test]
    fn the_side_question_is_read_in_both_renderers() {
        for name in ["btw", "btw-classic"] {
            let text = panel(name);
            assert_eq!(text, "/btw hi\n  All done.\nc to copy · f to fork · esc to close", "{name}");
            assert_eq!(panel_keys(&text), [Close], "{name}");
        }
    }

    #[test]
    fn a_side_question_above_the_bar_of_a_running_turn_is_read_while_the_cursor_is_hidden() {
        let s = recorded("btw-running");
        let area = area(&s);
        assert!(area.is_above_bar());
        let text = area.panel(&[]).unwrap();
        assert_eq!(text, "/btw hi\n  ✢ Answering…\nesc to close");
        assert_eq!(panel_keys(&text), [Close]);
        assert_eq!(PanelArea::of(&s.text(), false).panel(&[]), None, "the cursor shows in the bar");
        let working = s.text().replace("manual mode on", "manual mode on · esc to interrupt");
        assert_eq!(PanelArea::of(&working, true).panel(&[]), None, "the footer offers to interrupt");
    }

    #[test]
    fn the_usage_panel_is_read_from_its_tabs_down() {
        let text = panel("usage");
        assert!(text.starts_with("Settings  Status   Config   Usage   Stats\n"), "{text}");
        assert!(text.ends_with("←/→ to switch · esc to close"), "{text}");
        assert_eq!(panel_keys(&text), [Left, Right, Close]);
    }

    #[test]
    fn no_dialog_and_no_input_bar_is_a_panel() {
        for name in DIALOGS.into_iter().chain(INPUT_BARS) {
            let s = recorded(name);
            for cursor_hidden in [false, true] {
                assert_eq!(PanelArea::of(&s.text(), cursor_hidden).panel(&[]), None, "{name}:\n{}", s.text());
            }
        }
    }

    #[test]
    fn the_shortcuts_list_and_an_esc_tip_under_the_bar_are_not_panels() {
        let help = recorded("shortcuts-help").text();
        assert!(help.contains("esc twice to clear input"), "{help}");
        let rule = "─".repeat(40);
        let tip = format!("● Hello.\n\n{rule}\n❯\n{rule}\n  ? for shortcuts\n  double tap esc to clear input");
        for screen in [help, tip] {
            for cursor_hidden in [false, true] {
                assert_eq!(PanelArea::of(&screen, cursor_hidden).panel(&[]), None, "{screen}");
            }
        }
    }

    #[test]
    fn no_dialog_cut_at_any_row_is_a_panel() {
        for name in DIALOGS {
            let screen = recorded(name).text();
            let lines: Vec<&str> = screen.lines().collect();
            for cut in 0..lines.len() {
                let part = lines[cut..].join("\n");
                if part.contains('❯') {
                    assert_eq!(panel_text(&part), None, "{name} cut at {cut}:\n{part}");
                }
            }
        }
    }

    #[test]
    fn a_dialog_whose_command_draws_a_border_is_not_a_panel() {
        let screen = recorded("permission").text();
        let at = screen.lines().position(|line| line.contains("Do you want to proceed?")).expect("the question");
        for border in ["   ▔▔▔▔▔▔▔▔▔▔▔▔", "   ────────────", "   ──────────\n   x Esc to close"] {
            let mut lines: Vec<&str> = screen.lines().collect();
            lines.insert(at, border);
            assert_eq!(panel_text(&lines.join("\n")), None, "{border}");
        }
    }

    #[test]
    fn words_of_an_asking_box_in_the_conversation_above_do_not_hide_a_panel() {
        for name in ["model-classic", "btw-classic"] {
            for words in ["● Do you want to proceed?", "● The plan is ready. Would you like to proceed?", "● Press Yes, I accept to go on."] {
                let screen = recorded(name).text();
                assert!(panel_text(&format!("{words}\n{screen}")).is_some(), "{name} {words}");
            }
        }
    }

    #[test]
    fn the_hint_of_2_1_332_is_read_in_upper_case_too() {
        let screen = "────────────────────\n  Select model\n  ❯ 1. Default\n  Enter to confirm · Esc to cancel";
        assert_eq!(panel_text(screen).as_deref(), Some("Select model\n❯ 1. Default\nEnter to confirm · Esc to cancel"));
        let side = "❯ /btw hi\n\n  /btw hi\n    Four\n  Esc to close";
        assert_eq!(panel_text(side).as_deref(), Some("/btw hi\n  Four\nEsc to close"));
    }

    fn cut(text: &str) -> (PaneScreen, PanelArea, PanelTop) {
        let mut s = PaneScreen::new(60, 6);
        s.feed(text.replace('\n', "\r\n").as_bytes());
        let area = PanelArea::of(&s.text(), false);
        let mut top = PanelTop::default();
        top.follow(s.scrolled_rows(), &area);
        (s, area, top)
    }

    #[test]
    fn a_panel_taller_than_the_screen_keeps_the_rows_that_scrolled_off() {
        let (mut s, area, mut top) = cut("────────────\n  Title\n  a\n  b\n  c\n  d\n  e\n  Enter to confirm · Esc to cancel");
        assert!(area.is_cut());
        assert_eq!(area.panel(top.rows()).as_deref(), Some("Title\na\nb\nc\nd\ne\nEnter to confirm · Esc to cancel"));
        top.forget(s.scrolled_rows());
        assert_eq!(area.panel(top.rows()).as_deref(), Some("a\nb\nc\nd\ne\nEnter to confirm · Esc to cancel"));
    }

    #[test]
    fn conversation_rows_above_a_tall_panel_are_not_part_of_it() {
        let (_, area, top) = cut("────────────\n● a reply\n  more of it\n  one\n  two\n  three\n  four\n  five\n  Enter to confirm · Esc to cancel");
        assert!(area.is_cut());
        assert_eq!(area.panel(top.rows()).as_deref(), Some("one\ntwo\nthree\nfour\nfive\nEnter to confirm · Esc to cancel"));
    }

    #[test]
    fn a_panel_with_its_top_in_view_is_not_cut() {
        for name in ["model", "model-classic", "permissions", "permissions-45x14", "btw", "btw-classic", "btw-running", "usage"] {
            assert!(!area(&recorded(name)).is_cut(), "{name}");
        }
    }

    #[test]
    fn space_and_enter_are_words_of_the_hint() {
        let keys = |hint: &str| panel_keys(&format!("Title\n{hint}"));
        assert_eq!(keys("Space to toggle · Enter to confirm · Esc to cancel"), [Space, Enter, Close]);
        assert_eq!(keys("space to toggle · enter to confirm · esc to cancel"), [Space, Enter, Close]);
        assert_eq!(keys("Workspace · Entering · esc to close"), [Close]);
        assert_eq!(keys("⇧←/→ to cycle · esc to close"), [Close]);
    }

    #[test]
    fn keys_are_parsed_by_their_wire_names() {
        let seen = || Some("panel".to_string());
        assert_eq!(PanelKey::parse("up", None), Some(PanelKey::Up));
        assert_eq!(PanelKey::parse("close", seen()), Some(PanelKey::Close));
        assert_eq!(PanelKey::parse("enter", seen()), Some(PanelKey::Enter { seen: "panel".into() }));
        assert_eq!(PanelKey::parse("space", seen()), Some(PanelKey::Space { seen: "panel".into() }));
        assert_eq!(PanelKey::parse("enter", None), None);
        assert_eq!(PanelKey::parse("space", None), None);
        assert_eq!(PanelKey::parse("tab", None), None);
        let bytes: Vec<&[u8]> = ["up", "down", "left", "right", "space", "enter", "close"].iter().map(|key| PanelKey::parse(key, seen()).unwrap().bytes()).collect();
        assert_eq!(bytes, [b"\x1b[A".as_slice(), b"\x1b[B", b"\x1b[D", b"\x1b[C", b" ", b"\r", b"\x1b"]);
    }

    #[test]
    fn key_names_go_on_the_wire_in_lower_case() {
        assert_eq!(serde_json::to_string(&[Up, Close]).unwrap(), r#"["up","close"]"#);
    }
}
