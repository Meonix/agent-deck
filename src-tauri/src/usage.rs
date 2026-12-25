//! How much of each profile's Claude limits is used, and the one warning per window at 80% (SRS-FR-241 to SRS-FR-243).
//! A limit belongs to the account behind a profile, not to a session.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::profile_share::Secs;

const FULL_PERCENT: f64 = 100.0;
const HOUR: Secs = 3600;
const DAY: Secs = 24 * HOUR;
const WARNED_FILE: &str = "usage-warned.json";
/// The share at which a window is warned once (SRS-FR-243) and its row takes the warning colour.
const WARN_PERCENT: u8 = 80;
/// A reset time may shift between reports of one window.
const SAME_WINDOW: Secs = HOUR;

/// A limit of the account with its own reset time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Window {
    FiveHour,
    Week,
}

impl Window {
    pub const ALL: [Window; 2] = [Window::FiveHour, Window::Week];

    /// The name in `usage-warned.json`.
    fn key(self) -> &'static str {
        match self {
            Window::FiveHour => "five_hour",
            Window::Week => "week",
        }
    }

    /// The name under `rate_limits` in Claude Code's status line input.
    fn payload_key(self) -> &'static str {
        match self {
            Window::FiveHour => "five_hour",
            Window::Week => "seven_day",
        }
    }

    /// A reset time further ahead than this is a mistake.
    fn max_reset_ahead(self) -> Secs {
        match self {
            Window::FiveHour => 6 * HOUR,
            Window::Week => 8 * DAY,
        }
    }
}

/// One limit as Claude Code's status line input gives it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct UsageReport {
    #[serde(alias = "used_percentage")]
    pub percent: f64,
    #[serde(deserialize_with = "whole_secs")]
    pub resets_at: Secs,
}

fn whole_secs<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Secs, D::Error> {
    let secs = f64::deserialize(d)?;
    if secs.is_finite() && secs >= 0.0 { Ok(secs as Secs) } else { Err(serde::de::Error::custom("not a time")) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(into = "ShownUsage")]
pub struct Usage {
    pub percent: u8,
    pub resets_at: Secs,
}

/// A `Usage` as the window gets it, so the row's colour follows `WARN_PERCENT` (SRS-FR-244).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ShownUsage {
    percent: u8,
    resets_at: Secs,
    warn: bool,
}

impl From<Usage> for ShownUsage {
    fn from(usage: Usage) -> Self {
        ShownUsage { percent: usage.percent, resets_at: usage.resets_at, warn: usage.percent >= WARN_PERCENT }
    }
}

#[derive(Default)]
pub struct UsageStore {
    kept: Mutex<HashMap<(String, Window), Usage>>,
}

impl UsageStore {
    /// `profile` is the profile of the session whose status line sent `input`. True when a kept number changed.
    pub fn on_status_line(&self, profile: &str, input: &Value, now: Secs) -> bool {
        let mut changed = false;
        for window in Window::ALL {
            if let Ok(report) = UsageReport::deserialize(&input["rate_limits"][window.payload_key()]) {
                changed |= self.report(profile, window, report, now);
            }
        }
        changed
    }

    /// An idle session repeats the numbers of its last answer, so neither the reset time nor its percent goes back.
    pub fn report(&self, profile: &str, window: Window, report: UsageReport, now: Secs) -> bool {
        if report.resets_at <= now || report.resets_at - now > window.max_reset_ahead() {
            return false;
        }
        let reported = Usage { percent: report.percent.clamp(0.0, FULL_PERCENT).round() as u8, resets_at: report.resets_at };
        let mut kept = self.kept.lock().unwrap();
        let key = (profile.to_string(), window);
        let old = kept.get(&key).copied();
        let next = match old {
            None => reported,
            Some(old) if old.resets_at.abs_diff(reported.resets_at) <= SAME_WINDOW => Usage {
                percent: old.percent.max(reported.percent),
                resets_at: old.resets_at.max(reported.resets_at),
            },
            Some(old) if reported.resets_at > old.resets_at => reported,
            Some(_) => return false,
        };
        if old == Some(next) {
            return false;
        }
        kept.insert(key, next);
        true
    }

    /// `None` once the reset time has passed.
    pub fn current(&self, profile: &str, window: Window, now: Secs) -> Option<Usage> {
        self.kept.lock().unwrap().get(&(profile.to_string(), window)).copied().filter(|usage| usage.resets_at > now)
    }

    fn view(&self, profile: &str, now: Secs) -> UsageView {
        UsageView { five_hour: self.current(profile, Window::FiveHour, now), week: self.current(profile, Window::Week, now) }
    }
}

/// The windows of one profile as the Account Card shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageView {
    pub five_hour: Option<Usage>,
    pub week: Option<Usage>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageWarning {
    pub window: Window,
    pub percent: u8,
    pub resets_at: Secs,
}

/// The reset time of the last warned window, by `warned_key`.
type Warned = BTreeMap<String, Secs>;

pub struct UsageWarnings {
    file: PathBuf,
    warned: Warned,
}

impl UsageWarnings {
    /// Never fails the start: an unusable file counts as nothing warned.
    pub fn open(data_dir: &Path) -> UsageWarnings {
        let file = data_dir.join(WARNED_FILE);
        let warned = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Warned::new()),
            Err(e) => Err(e.to_string()),
        }
        .unwrap_or_else(|why| {
            crate::diag::warn("usage", &format!("{} is unusable: {why}", file.display()));
            Warned::new()
        });
        UsageWarnings { file, warned }
    }

    /// The windows of `profile` to warn of now; each is remembered before it is returned, also when the file cannot be written.
    pub fn due(&mut self, store: &UsageStore, profile: &str, now: Secs) -> Vec<UsageWarning> {
        let mut due = Vec::new();
        for window in Window::ALL {
            let Some(usage) = store.current(profile, window, now).filter(|usage| usage.percent >= WARN_PERCENT) else { continue };
            let key = warned_key(profile, window);
            if self.warned.get(&key).is_some_and(|&warned| usage.resets_at <= warned.saturating_add(SAME_WINDOW)) {
                continue;
            }
            self.warned.insert(key, usage.resets_at);
            due.push(UsageWarning { window, percent: usage.percent, resets_at: usage.resets_at });
        }
        if !due.is_empty()
            && let Err(e) = self.save()
        {
            crate::diag::warn("usage", &format!("cannot save {}: {e}", self.file.display()));
        }
        due
    }

    fn save(&self) -> io::Result<()> {
        let tmp = self.file.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(&self.warned).map_err(io::Error::other)?)?;
        fs::rename(&tmp, &self.file)
    }
}

/// Mặc định keeps the keys remote used before profiles existed.
fn warned_key(profile: &str, window: Window) -> String {
    if profile == crate::profiles::DEFAULT_PROFILE {
        window.key().to_string()
    } else {
        format!("{profile}/{}", window.key())
    }
}

/// What the window is told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageEvent {
    pub view: UsageView,
    pub warnings: Vec<UsageWarning>,
}

pub trait UsageOut: Send + Sync {
    fn send(&self, event: UsageEvent);
}

/// Where a session's status line reports its profile's limits.
#[derive(Clone)]
pub struct UsageFeed {
    pub board: std::sync::Arc<UsageBoard>,
    pub profile: String,
}

/// The store, the warnings and the window, for the active profile.
pub struct UsageBoard {
    store: UsageStore,
    warnings: Mutex<UsageWarnings>,
    active: Box<dyn Fn() -> String + Send + Sync>,
    out: Box<dyn UsageOut>,
}

impl UsageBoard {
    pub fn new(data_dir: &Path, active: Box<dyn Fn() -> String + Send + Sync>, out: Box<dyn UsageOut>) -> UsageBoard {
        UsageBoard { store: UsageStore::default(), warnings: Mutex::new(UsageWarnings::open(data_dir)), active, out }
    }

    /// A status line of a session on `profile`; the window hears of it only when the active profile's numbers changed.
    pub fn on_status_line(&self, profile: &str, input: &Value, now: Secs) {
        if self.store.on_status_line(profile, input, now) && profile == (self.active)() {
            self.publish(now);
        }
    }

    pub fn view(&self, now: Secs) -> UsageView {
        self.store.view(&(self.active)(), now)
    }

    /// Tells the window the active profile's numbers and the warnings due, as after choosing a profile.
    pub fn publish(&self, now: Secs) {
        // Held while sending, so two reports reach the window in the order they were kept.
        let mut warnings = self.warnings.lock().unwrap();
        let active = (self.active)();
        let due = warnings.due(&self.store, &active, now);
        self.out.send(UsageEvent { view: self.store.view(&active, now), warnings: due });
    }
}

/// A board on `active` that tells no window, for tests that need one.
#[cfg(test)]
pub fn quiet_board(active: &str) -> std::sync::Arc<UsageBoard> {
    struct Nowhere;
    impl UsageOut for Nowhere {
        fn send(&self, _: UsageEvent) {}
    }
    let dir = tempfile::tempdir().unwrap().keep();
    let active = active.to_string();
    std::sync::Arc::new(UsageBoard::new(&dir, Box::new(move || active.clone()), Box::new(Nowhere)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Arc;

    const DEFAULT: &str = "default";
    const THIS_WEEK: Secs = 1_794_470_400;
    const NEXT_WEEK: Secs = 1_795_075_200;
    const NOW: Secs = THIS_WEEK - 3600;

    fn kept(reports: &[(f64, Secs)]) -> Option<Usage> {
        let store = UsageStore::default();
        for &(percent, resets_at) in reports {
            store.report(DEFAULT, Window::Week, UsageReport { percent, resets_at }, NOW);
        }
        store.current(DEFAULT, Window::Week, NOW)
    }

    #[test]
    fn nothing_reported_gives_none() {
        assert_eq!(kept(&[]), None);
    }

    #[test]
    fn an_idle_sessions_old_number_of_the_same_week_does_not_lower_it() {
        assert_eq!(kept(&[(40.0, THIS_WEEK), (25.0, THIS_WEEK)]), Some(Usage { percent: 40, resets_at: THIS_WEEK }));
    }

    #[test]
    fn a_higher_number_of_the_same_week_raises_it() {
        assert_eq!(kept(&[(25.0, THIS_WEEK), (40.0, THIS_WEEK)]), Some(Usage { percent: 40, resets_at: THIS_WEEK }));
    }

    #[test]
    fn a_new_week_replaces_a_higher_number() {
        assert_eq!(kept(&[(90.0, THIS_WEEK), (2.0, NEXT_WEEK)]), Some(Usage { percent: 2, resets_at: NEXT_WEEK }));
    }

    #[test]
    fn last_weeks_late_report_changes_nothing() {
        assert_eq!(kept(&[(2.0, NEXT_WEEK), (90.0, THIS_WEEK)]), Some(Usage { percent: 2, resets_at: NEXT_WEEK }));
    }

    #[test]
    fn a_reset_time_shifted_within_an_hour_is_the_same_week_and_never_lowers_it() {
        assert_eq!(kept(&[(40.0, THIS_WEEK), (25.0, THIS_WEEK + 1)]).map(|u| u.percent), Some(40));
        assert_eq!(kept(&[(40.0, THIS_WEEK), (45.0, THIS_WEEK - 1)]).map(|u| u.percent), Some(45));
        assert_eq!(kept(&[(40.0, THIS_WEEK), (2.0, THIS_WEEK + HOUR + 1)]).map(|u| u.percent), Some(2));
    }

    #[test]
    fn a_reset_time_that_already_passed_changes_nothing() {
        let store = UsageStore::default();
        assert!(!store.report(DEFAULT, Window::Week, UsageReport { percent: 25.0, resets_at: NOW }, NOW));
    }

    #[test]
    fn a_reset_time_with_a_fraction_is_read_as_whole_seconds() {
        let store = UsageStore::default();
        store.on_status_line(DEFAULT, &input(Value::Null, json!({"used_percentage": 25, "resets_at": (THIS_WEEK as f64) + 0.5})), NOW);
        assert_eq!(store.current(DEFAULT, Window::Week, NOW), Some(Usage { percent: 25, resets_at: THIS_WEEK }));
    }

    #[test]
    fn a_percent_is_rounded_to_a_whole_number_from_0_to_100() {
        for (reported, percent) in [(25.4, 25), (25.5, 26), (99.7, 100), (104.0, 100), (-3.0, 0)] {
            assert_eq!(kept(&[(reported, THIS_WEEK)]), Some(Usage { percent, resets_at: THIS_WEEK }), "{reported}");
        }
    }

    #[test]
    fn a_reset_time_that_passed_hides_the_usage() {
        let store = UsageStore::default();
        store.report(DEFAULT, Window::Week, UsageReport { percent: 25.0, resets_at: THIS_WEEK }, NOW);
        assert!(store.current(DEFAULT, Window::Week, THIS_WEEK - 1).is_some());
        assert_eq!(store.current(DEFAULT, Window::Week, THIS_WEEK), None);
    }

    #[test]
    fn a_weekly_reset_time_more_than_eight_days_ahead_is_ignored() {
        let eight_days_ahead = NOW + 8 * DAY;
        assert_eq!(kept(&[(25.0, eight_days_ahead)]), Some(Usage { percent: 25, resets_at: eight_days_ahead }));
        for too_far in [eight_days_ahead + 1, THIS_WEEK * 1000, Secs::MAX] {
            assert_eq!(kept(&[(90.0, too_far)]), None, "{too_far}");
            assert_eq!(kept(&[(90.0, too_far), (25.0, THIS_WEEK)]), Some(Usage { percent: 25, resets_at: THIS_WEEK }), "{too_far}");
        }
    }

    #[test]
    fn a_five_hour_reset_time_more_than_six_hours_ahead_is_ignored() {
        let store = UsageStore::default();
        let six_hours_ahead = NOW + 6 * HOUR;
        store.report(DEFAULT, Window::FiveHour, UsageReport { percent: 90.0, resets_at: six_hours_ahead + 1 }, NOW);
        assert_eq!(store.current(DEFAULT, Window::FiveHour, NOW), None);
        store.report(DEFAULT, Window::FiveHour, UsageReport { percent: 3.0, resets_at: six_hours_ahead }, NOW);
        assert_eq!(store.current(DEFAULT, Window::FiveHour, NOW), Some(Usage { percent: 3, resets_at: six_hours_ahead }));
    }

    fn input(five_hour: Value, seven_day: Value) -> Value {
        json!({"session_id": "s", "context_window": {"used_percentage": 12}, "rate_limits": {"five_hour": five_hour, "seven_day": seven_day}})
    }

    const FIVE_RESET: Secs = NOW + 2 * HOUR;

    #[test]
    fn claude_codes_status_line_input_feeds_both_windows() {
        let store = UsageStore::default();
        let changed = store.on_status_line(
            DEFAULT,
            &input(json!({"used_percentage": 34.4, "resets_at": FIVE_RESET}), json!({"used_percentage": 61, "resets_at": THIS_WEEK})),
            NOW,
        );
        assert!(changed);
        assert_eq!(store.current(DEFAULT, Window::FiveHour, NOW), Some(Usage { percent: 34, resets_at: FIVE_RESET }));
        assert_eq!(store.current(DEFAULT, Window::Week, NOW), Some(Usage { percent: 61, resets_at: THIS_WEEK }));
        assert!(!store.on_status_line(
            DEFAULT,
            &input(json!({"used_percentage": 34.4, "resets_at": FIVE_RESET}), json!({"used_percentage": 61, "resets_at": THIS_WEEK})),
            NOW,
        ));
    }

    #[test]
    fn a_missing_or_unusable_window_changes_nothing() {
        let store = UsageStore::default();
        store.on_status_line(DEFAULT, &input(json!({"used_percentage": 3, "resets_at": FIVE_RESET}), json!({"used_percentage": 25, "resets_at": THIS_WEEK})), NOW);
        for bad in [
            json!({"session_id": "s"}),
            json!({"rate_limits": null}),
            input(Value::Null, json!({"used_percentage": "50", "resets_at": THIS_WEEK})),
            input(json!({"used_percentage": 50}), json!({"resets_at": NEXT_WEEK})),
            input(json!({"used_percentage": 50, "resets_at": -1}), Value::Null),
        ] {
            assert!(!store.on_status_line(DEFAULT, &bad, NOW), "{bad}");
        }
        assert_eq!(store.current(DEFAULT, Window::FiveHour, NOW), Some(Usage { percent: 3, resets_at: FIVE_RESET }));
        assert_eq!(store.current(DEFAULT, Window::Week, NOW), Some(Usage { percent: 25, resets_at: THIS_WEEK }));
    }

    #[test]
    fn two_profiles_keep_their_numbers_apart() {
        let store = UsageStore::default();
        store.report(DEFAULT, Window::Week, UsageReport { percent: 40.0, resets_at: THIS_WEEK }, NOW);
        store.report("p2", Window::Week, UsageReport { percent: 94.0, resets_at: THIS_WEEK }, NOW);
        assert_eq!(store.current(DEFAULT, Window::Week, NOW).map(|u| u.percent), Some(40));
        assert_eq!(store.current("p2", Window::Week, NOW).map(|u| u.percent), Some(94));
        assert_eq!(store.current("p3", Window::Week, NOW), None);
    }

    struct Warn {
        dir: tempfile::TempDir,
        store: UsageStore,
        warnings: UsageWarnings,
    }

    impl Warn {
        fn new() -> Warn {
            let dir = tempfile::tempdir().unwrap();
            let warnings = UsageWarnings::open(dir.path());
            Warn { dir, store: UsageStore::default(), warnings }
        }

        fn report(&mut self, profile: &str, window: Window, percent: f64, resets_at: Secs) -> Vec<UsageWarning> {
            self.store.report(profile, window, UsageReport { percent, resets_at }, NOW);
            self.warnings.due(&self.store, profile, NOW)
        }

        fn restart(&mut self) {
            self.store = UsageStore::default();
            self.warnings = UsageWarnings::open(self.dir.path());
        }
    }

    fn warned(window: Window, percent: u8, resets_at: Secs) -> Vec<UsageWarning> {
        vec![UsageWarning { window, percent, resets_at }]
    }

    #[test]
    fn a_window_is_warned_once_when_it_reaches_80() {
        let mut w = Warn::new();
        assert_eq!(w.report(DEFAULT, Window::FiveHour, 79.4, FIVE_RESET), vec![]);
        assert_eq!(w.report(DEFAULT, Window::FiveHour, 80.0, FIVE_RESET), warned(Window::FiveHour, 80, FIVE_RESET));
        assert_eq!(w.report(DEFAULT, Window::FiveHour, 90.0, FIVE_RESET), vec![]);
    }

    #[test]
    fn a_warned_window_stays_warned_after_a_restart() {
        let mut w = Warn::new();
        w.report(DEFAULT, Window::FiveHour, 80.0, FIVE_RESET);
        w.restart();
        assert_eq!(w.report(DEFAULT, Window::FiveHour, 85.0, FIVE_RESET), vec![]);
    }

    #[test]
    fn a_reset_time_shifted_within_an_hour_is_the_same_window() {
        let mut w = Warn::new();
        w.report(DEFAULT, Window::Week, 80.0, THIS_WEEK);
        assert_eq!(w.report(DEFAULT, Window::Week, 81.0, THIS_WEEK + HOUR), vec![]);
    }

    #[test]
    fn the_next_window_is_warned_again() {
        let mut w = Warn::new();
        w.report(DEFAULT, Window::Week, 80.0, THIS_WEEK);
        assert_eq!(w.report(DEFAULT, Window::Week, 80.0, NEXT_WEEK), warned(Window::Week, 80, NEXT_WEEK));
    }

    #[test]
    fn each_profile_is_warned_on_its_own_and_the_file_keeps_remotes_keys() {
        let mut w = Warn::new();
        w.report(DEFAULT, Window::Week, 80.0, THIS_WEEK);
        assert_eq!(w.report("p2", Window::Week, 80.0, THIS_WEEK), warned(Window::Week, 80, THIS_WEEK));
        let file: Value = serde_json::from_slice(&fs::read(w.dir.path().join(WARNED_FILE)).unwrap()).unwrap();
        assert_eq!(file, json!({"week": THIS_WEEK, "p2/week": THIS_WEEK}));
    }

    #[test]
    fn an_unusable_file_counts_as_nothing_warned() {
        let mut w = Warn::new();
        fs::write(w.dir.path().join(WARNED_FILE), "{not json").unwrap();
        w.restart();
        assert_eq!(w.report(DEFAULT, Window::Week, 80.0, THIS_WEEK), warned(Window::Week, 80, THIS_WEEK));
    }

    #[derive(Default)]
    struct Sent(Mutex<Vec<UsageEvent>>);

    impl UsageOut for Arc<Sent> {
        fn send(&self, event: UsageEvent) {
            self.0.lock().unwrap().push(event);
        }
    }

    struct Board {
        _dir: tempfile::TempDir,
        active: Arc<Mutex<String>>,
        sent: Arc<Sent>,
        board: UsageBoard,
    }

    fn board() -> Board {
        let dir = tempfile::tempdir().unwrap();
        let active = Arc::new(Mutex::new(DEFAULT.to_string()));
        let sent = Arc::new(Sent::default());
        let reading = active.clone();
        let board = UsageBoard::new(dir.path(), Box::new(move || reading.lock().unwrap().clone()), Box::new(sent.clone()));
        Board { _dir: dir, active, sent, board }
    }

    impl Board {
        fn taken(&self) -> Vec<UsageEvent> {
            std::mem::take(&mut *self.sent.0.lock().unwrap())
        }
    }

    fn week_input(percent: f64) -> Value {
        input(Value::Null, json!({"used_percentage": percent, "resets_at": THIS_WEEK}))
    }

    fn week_view(percent: u8) -> UsageView {
        UsageView { five_hour: None, week: Some(Usage { percent, resets_at: THIS_WEEK }) }
    }

    /// The shape `UsageEvent` in `src/api/sessions.ts` reads.
    #[test]
    fn the_window_gets_camel_case_views_and_snake_case_window_names() {
        let event = UsageEvent { view: week_view(82), warnings: warned(Window::Week, 82, THIS_WEEK) };
        assert_eq!(
            serde_json::to_value(event).unwrap(),
            json!({"view": {"fiveHour": null, "week": {"percent": 82, "resetsAt": THIS_WEEK, "warn": true}}, "warnings": [{"window": "week", "percent": 82, "resetsAt": THIS_WEEK}]})
        );
        assert_eq!(serde_json::to_value(week_view(79)).unwrap()["week"]["warn"], json!(false));
    }

    #[test]
    fn a_report_of_the_active_profile_tells_the_window_with_the_warnings_due() {
        let b = board();
        b.board.on_status_line(DEFAULT, &week_input(61.0), NOW);
        assert_eq!(b.taken(), vec![UsageEvent { view: week_view(61), warnings: vec![] }]);
        b.board.on_status_line(DEFAULT, &week_input(61.0), NOW);
        assert_eq!(b.taken(), vec![]);
        b.board.on_status_line(DEFAULT, &week_input(82.0), NOW);
        assert_eq!(b.taken(), vec![UsageEvent { view: week_view(82), warnings: warned(Window::Week, 82, THIS_WEEK) }]);
        assert_eq!(b.board.view(NOW), week_view(82));
    }

    /// Sends the first event slowly, so a second report overtakes it unless sending is in order.
    struct Slow(Arc<Sent>, std::sync::atomic::AtomicBool);

    impl UsageOut for Slow {
        fn send(&self, event: UsageEvent) {
            if !self.1.swap(true, std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
            self.0.send(event);
        }
    }

    #[test]
    fn two_reports_at_once_reach_the_window_in_the_order_they_were_kept() {
        let dir = tempfile::tempdir().unwrap();
        let sent = Arc::new(Sent::default());
        let board = Arc::new(UsageBoard::new(
            dir.path(),
            Box::new(|| DEFAULT.to_string()),
            Box::new(Slow(sent.clone(), Default::default())),
        ));
        let first = board.clone();
        let slow = std::thread::spawn(move || first.on_status_line(DEFAULT, &week_input(61.0), NOW));
        std::thread::sleep(std::time::Duration::from_millis(30));
        board.on_status_line(DEFAULT, &week_input(82.0), NOW);
        slow.join().unwrap();
        let last = sent.0.lock().unwrap().last().cloned().unwrap();
        assert_eq!(last.view, week_view(82));
    }

    #[test]
    fn another_profiles_report_waits_until_it_is_chosen() {
        let b = board();
        b.board.on_status_line("p2", &week_input(85.0), NOW);
        assert_eq!(b.taken(), vec![]);
        assert_eq!(b.board.view(NOW), UsageView { five_hour: None, week: None });
        *b.active.lock().unwrap() = "p2".into();
        b.board.publish(NOW);
        assert_eq!(b.taken(), vec![UsageEvent { view: week_view(85), warnings: warned(Window::Week, 85, THIS_WEEK) }]);
        b.board.publish(NOW);
        assert_eq!(b.taken(), vec![UsageEvent { view: week_view(85), warnings: vec![] }]);
    }
}
