//! How much of the Claude and Codex plans is used up, read from the files
//! their own programs keep on this PC. Nothing is sent anywhere and no sign-in
//! is read: the Claude app writes `plan-usage-history.json`, and Codex notes
//! its limits in each session's log.

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::events::{AppEvent, EventSender};

/// How often the files are looked at.
const EVERY: Duration = Duration::from_secs(30);
/// A reading older than this is shown faded.
const STALE_AFTER: i64 = 3600;
/// How much of a Codex log is read, from its end: they grow to many MB.
const TAIL: u64 = 512 * 1024;
/// How many of the latest logs are looked in.
const LOGS: usize = 8;
/// How many days with sessions back a log still being written may be.
const DAYS: usize = 14;
const CLAUDE_FILE: &str = "plan-usage-history.json";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limit {
    /// 0 to 1.
    pub used: f32,
    /// Seconds since 1970, when the count starts over.
    pub resets_at: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Usage {
    pub five_hours: Option<Limit>,
    pub week: Option<Limit>,
    /// When it was noted, in seconds since 1970.
    pub at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Service {
    Claude,
    Codex,
}

impl Service {
    pub const ALL: [Service; 2] = [Service::Claude, Service::Codex];
}

/// Claude's and Codex', in the order of `Service::ALL`.
pub type Board = [Option<Usage>; 2];

impl Limit {
    /// Nothing is used any more once the count has started over.
    pub fn used_at(&self, now: i64) -> f32 {
        match self.resets_at {
            Some(at) if now >= at => 0.0,
            _ => self.used,
        }
    }
}

impl Usage {
    pub fn stale(&self, now: i64) -> bool {
        now - self.at > STALE_AFTER
    }
}

/// Seconds since 1970.
pub fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

fn percent(value: &Value) -> Option<Limit> {
    value.as_f64().map(|p| Limit { used: (p as f32 / 100.0).clamp(0.0, 1.0), resets_at: None })
}

/// The newest sample of the Claude app's usage history:
/// `{"samples": [{"t": <ms>, "u": {"fh": <percent>, "sd": <percent>}}]}`.
pub fn claude_from(text: &str) -> Option<Usage> {
    let root: Value = serde_json::from_str(text).ok()?;
    let samples = root.get("samples")?.as_array()?;
    let read = samples.iter().filter_map(|sample| {
        let at = sample.get("t")?.as_i64()? / 1000;
        let used = sample.get("u")?;
        let usage = Usage { five_hours: used.get("fh").and_then(percent), week: used.get("sd").and_then(percent), at };
        (usage.five_hours.is_some() || usage.week.is_some()).then_some(usage)
    });
    read.max_by_key(|usage| usage.at)
}

/// The last limits a Codex session log notes.
pub fn codex_from(text: &str) -> Option<Usage> {
    text.lines().rev().filter(|line| line.contains("\"rate_limits\"")).find_map(codex_line)
}

fn codex_line(line: &str) -> Option<Usage> {
    let root: Value = serde_json::from_str(line).ok()?;
    let limits = root.get("payload")?.get("rate_limits")?;
    let noted = chrono::DateTime::parse_from_rfc3339(root.get("timestamp")?.as_str()?).ok()?;
    let mut usage = Usage { at: noted.timestamp(), ..Usage::default() };
    for window in ["primary", "secondary"].iter().filter_map(|name| limits.get(name)) {
        let Some(mut limit) = window.get("used_percent").and_then(percent) else { continue };
        limit.resets_at = window.get("resets_at").and_then(Value::as_i64);
        // Told apart by how long they are, whichever comes first.
        match window.get("window_minutes").and_then(Value::as_i64) {
            Some(300) => usage.five_hours = Some(limit),
            Some(10080) => usage.week = Some(limit),
            _ => {}
        }
    }
    (usage.five_hours.is_some() || usage.week.is_some()).then_some(usage)
}

fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).ok()?.modified().ok()
}

/// What is in `dir`, last by name first: years, months and days count up.
fn entries(dir: &Path) -> Vec<PathBuf> {
    let Ok(read) = fs::read_dir(dir) else { return Vec::new() };
    let mut all: Vec<PathBuf> = read.filter_map(|e| e.ok().map(|e| e.path())).collect();
    all.sort_unstable_by(|a, b| b.cmp(a));
    all
}

/// The Codex logs (`YYYY/MM/DD/*.jsonl`) that may hold the latest limits,
/// last written first.
fn codex_logs(sessions: &Path) -> Vec<PathBuf> {
    let days = entries(sessions).into_iter().flat_map(|y| entries(&y)).flat_map(|m| entries(&m));
    let mut logs: Vec<(SystemTime, PathBuf)> = days
        .take(DAYS)
        .flat_map(|d| entries(&d))
        .filter(|f| f.extension().is_some_and(|x| x == "jsonl"))
        .filter_map(|f| Some((modified(&f)?, f)))
        .collect();
    logs.sort_unstable_by(|a, b| b.cmp(a));
    logs.truncate(LOGS);
    logs.into_iter().map(|(_, f)| f).collect()
}

/// The end of a file. Its first line may be cut in half.
fn tail(path: &Path) -> Option<String> {
    let mut file = fs::File::open(path).ok()?;
    let len = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(len.saturating_sub(TAIL))).ok()?;
    let mut bytes = Vec::new();
    file.take(TAIL).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// The last written of `files` that reads.
fn claude_usage(files: &[PathBuf]) -> Option<Usage> {
    let mut found: Vec<(SystemTime, &PathBuf)> = files.iter().filter_map(|f| Some((modified(f)?, f))).collect();
    found.sort_unstable_by(|a, b| b.cmp(a));
    found.into_iter().find_map(|(_, f)| claude_from(&fs::read_to_string(f).ok()?))
}

/// The limits noted last, in any of `logs`.
fn codex_usage(logs: &[PathBuf]) -> Option<Usage> {
    logs.iter().filter_map(|f| codex_from(&tail(f)?)).max_by_key(|usage| usage.at)
}

pub fn read_from(claude: &[PathBuf], codex: &Path) -> Board {
    [claude_usage(claude), codex_usage(&codex_logs(codex))]
}

/// What changes when there is something new to read.
type Seen = Vec<(PathBuf, Option<SystemTime>, u64)>;

/// Reads again when a file has changed since `seen`; None when none has.
fn look(seen: &mut Option<Seen>, claude: &[PathBuf], sessions: &Path) -> Option<Board> {
    let logs = codex_logs(sessions);
    let now: Seen = claude
        .iter()
        .chain(&logs)
        .map(|f| (f.clone(), modified(f), fs::metadata(f).map_or(0, |m| m.len())))
        .collect();
    if seen.as_ref() == Some(&now) {
        return None;
    }
    *seen = Some(now);
    Some([claude_usage(claude), codex_usage(&logs)])
}

/// Where the Claude app may keep its usage history, installed either way.
fn claude_files() -> Vec<PathBuf> {
    let folder = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let mut files = Vec::new();
    if let Some(roaming) = folder("APPDATA") {
        files.push(roaming.join("Claude").join(CLAUDE_FILE));
    }
    if let Some(local) = folder("LOCALAPPDATA") {
        files.extend(entries(&local.join("Claude-Data")).into_iter().map(|d| d.join(CLAUDE_FILE)));
        let packages = entries(&local.join("Packages")).into_iter().filter(|d| {
            let name = d.file_name().unwrap_or_default().to_string_lossy();
            name.starts_with("Claude_") || name.starts_with("AnthropicPBC.Claude")
        });
        files.extend(packages.map(|d| d.join("LocalCache").join("Roaming").join("Claude").join(CLAUDE_FILE)));
    }
    files
}

fn codex_sessions() -> PathBuf {
    let home = std::env::var_os("CODEX_HOME").map(PathBuf::from);
    let home = home.or_else(|| std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join(".codex")));
    home.unwrap_or_default().join("sessions")
}

static BOARD: Mutex<Board> = Mutex::new([None, None]);

/// Made-up numbers for the README's pictures, noted now.
#[cfg(test)]
pub fn made_up_for_pictures() -> Board {
    let limit = |used| Some(Limit { used, resets_at: None });
    let at = now();
    let board = [
        Some(Usage { five_hours: limit(0.32), week: limit(0.18), at }),
        Some(Usage { five_hours: limit(0.12), week: limit(0.07), at }),
    ];
    *BOARD.lock().unwrap_or_else(PoisonError::into_inner) = board;
    board
}

/// What was last read.
pub fn current() -> Board {
    *BOARD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Keeps `current` up to date, and tells the app when it changes.
pub fn start(tx: EventSender) {
    crate::net::spawn("usage", move || {
        let mut seen = None;
        loop {
            if let Some(board) = look(&mut seen, &claude_files(), &codex_sessions())
                && board != current()
            {
                *BOARD.lock().unwrap_or_else(PoisonError::into_inner) = board;
                tx.send(AppEvent::AiUsage);
            }
            std::thread::sleep(EVERY);
        }
    });
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{Duration, SystemTime};

    use super::*;

    const CLAUDE: &str = r#"{"version":2,"samples":[{"t":2000000,"org":"o","u":{"fh":30,"sd":40}},{"t":1000000,"org":"o","u":{"fh":10,"sd":20}}]}"#;

    fn used(limit: Option<Limit>) -> Option<f32> {
        limit.map(|l| l.used)
    }

    /// A line of a Codex log: (window in minutes, percent) twice.
    fn line(timestamp: &str, first: (i64, f64), second: (i64, f64)) -> String {
        let window = |(minutes, percent): (i64, f64)| format!(r#"{{"used_percent":{percent},"window_minutes":{minutes},"resets_at":1767625200}}"#);
        format!(
            r#"{{"timestamp":"{timestamp}","type":"event_msg","payload":{{"type":"token_count","rate_limits":{{"primary":{},"secondary":{}}}}}}}"#,
            window(first),
            window(second)
        )
    }

    /// A folder of its own, gone when the test is.
    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> Temp {
            let dir = std::env::temp_dir().join(format!("sec-island-usage-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Temp(dir)
        }

        /// Writes `file` under the folder, as changed `ago` seconds ago.
        fn put(&self, file: &str, text: &str, ago: u64) -> PathBuf {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, text).unwrap();
            let f = fs::File::options().write(true).open(&path).unwrap();
            f.set_modified(SystemTime::now() - Duration::from_secs(ago)).unwrap();
            path
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn claude_takes_the_newest_sample() {
        let u = claude_from(CLAUDE).unwrap();
        assert_eq!((used(u.five_hours), used(u.week), u.at), (Some(0.3), Some(0.4), 2000));
    }

    #[test]
    fn claude_rejects_other_shapes() {
        assert!(claude_from(CLAUDE).is_some());
        for text in ["", "not json", "{}", r#"{"samples":[]}"#, r#"{"samples":[{"t":1,"u":{}}]}"#] {
            assert_eq!(claude_from(text), None, "{text}");
        }
    }

    #[test]
    fn codex_takes_the_last_limits_by_window() {
        let old = line("2026-01-05T10:00:00.000Z", (300, 10.0), (10080, 20.0));
        let new = line("2026-01-05T11:00:00.000Z", (10080, 40.0), (300, 30.0));
        let u = codex_from(&format!("{old}\n{new}\n")).unwrap();
        assert_eq!((used(u.five_hours), used(u.week), u.at), (Some(0.3), Some(0.4), 1_767_610_800));
        assert_eq!(u.five_hours.and_then(|l| l.resets_at), Some(1_767_625_200));
    }

    #[test]
    fn codex_skips_null_and_broken_lines() {
        let good = line("2026-01-05T11:00:00.000Z", (300, 30.0), (10080, 40.0));
        let null = r#"{"timestamp":"2026-01-05T12:00:00Z","payload":{"rate_limits":null}}"#;
        let half = r#"{"timestamp":"2026-01-05T12:01:00Z","payload":{"rate_limits":{"prima"#;
        let text = format!("ate_limits\":1}}\n{good}\n{null}\n{half}");
        assert_eq!(codex_from(&text).map(|u| u.at), Some(1_767_610_800));
        assert_eq!(codex_from("nothing here"), None);
    }

    #[test]
    fn a_limit_is_zero_after_its_reset() {
        let limit = Limit { used: 0.5, resets_at: Some(100) };
        assert_eq!((limit.used_at(99), limit.used_at(100)), (0.5, 0.0));
        assert_eq!(Limit { used: 0.5, resets_at: None }.used_at(10_000), 0.5);
    }

    #[test]
    fn usage_is_stale_after_an_hour() {
        let usage = Usage { at: 1000, ..Usage::default() };
        assert!(!usage.stale(1000 + 3600));
        assert!(usage.stale(1000 + 3601));
    }

    #[test]
    fn percent_is_kept_in_range() {
        let u = claude_from(r#"{"samples":[{"t":1000,"u":{"fh":250,"sd":-4}}]}"#).unwrap();
        assert_eq!((used(u.five_hours), used(u.week)), (Some(1.0), Some(0.0)));
    }

    #[test]
    fn the_newest_claude_file_wins() {
        let t = Temp::new("claude");
        let old = t.put("a/plan-usage-history.json", r#"{"samples":[{"t":1000,"u":{"fh":1}}]}"#, 500);
        let new = t.put("b/plan-usage-history.json", CLAUDE, 5);
        let board = read_from(&[old, t.0.join("no-such-file"), new], &t.0.join("no-such-folder"));
        assert_eq!(board[0].map(|u| u.at), Some(2000));
        assert_eq!(board[1], None);
    }

    #[test]
    fn codex_reads_the_tail_of_the_latest_session() {
        let t = Temp::new("codex");
        t.put("2026/01/04/old.jsonl", &line("2026-01-04T10:00:00Z", (300, 90.0), (10080, 90.0)), 9000);
        let filler = "{\"type\":\"other\"}\n".repeat(40_000);
        let new = line("2026-01-05T11:00:00Z", (300, 30.0), (10080, 40.0));
        t.put("2026/01/05/new.jsonl", &format!("{filler}{new}\n"), 5);
        // One with no limits in it yet, newer still.
        t.put("2026/01/05/newest.jsonl", "{\"type\":\"session_meta\"}\n", 1);
        let board = read_from(&[], &t.0);
        assert_eq!(board[1].and_then(|u| used(u.five_hours)), Some(0.3));
    }

    #[test]
    fn a_look_reads_only_when_a_file_changed() {
        let t = Temp::new("look");
        let file = t.put("plan-usage-history.json", CLAUDE, 60);
        let (files, sessions) = ([file], t.0.join("sessions"));
        let mut seen = None;
        assert_eq!(look(&mut seen, &files, &sessions).and_then(|b| b[0]).map(|u| u.at), Some(2000));
        assert_eq!(look(&mut seen, &files, &sessions), None);
        t.put("plan-usage-history.json", r#"{"samples":[{"t":3000000,"u":{"fh":50}}]}"#, 5);
        assert_eq!(look(&mut seen, &files, &sessions).and_then(|b| b[0]).map(|u| u.at), Some(3000));
        t.put("sessions/2026/01/05/a.jsonl", &line("2026-01-05T11:00:00Z", (300, 30.0), (10080, 40.0)), 1);
        assert!(look(&mut seen, &files, &sessions).is_some_and(|b| b[1].is_some()));
    }

    #[test]
    fn missing_files_give_nothing() {
        let t = Temp::new("none");
        assert_eq!(read_from(&[t.0.join("x.json")], &t.0.join("sessions")), [None, None]);
    }
}
