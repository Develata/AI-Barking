//! `barking timing`: how long each stage of an issue took, against the limits
//! of `[timing]` (docs/workflow/harness.md §6).
//!
//! Events are appended to `$TMPDIR/<name>-timing/<MMDD>.tsv`, outside the
//! repository: run times are operating data, and a file under `docs/` would
//! be committed by the very `ship --go` that writes it ([`Log::open`] refuses
//! a `$TMPDIR` inside the repository). Each line is
//! `time<TAB>stage<TAB>event<TAB>note`, the time local with its UTC offset, so
//! a log written across hosts or a clock change still subtracts correctly.
//! The note starts with a tag, `[<YYMM>/<MMDD>]` or `[<YYMM>/<MMDD> <run>]`:
//! the file name has no year, and each automatic run has its own clock.
//!
//! Stages overlap by design (drafting starts while evidence is still coming
//! in), so each has its own clock and the issue's active time is the union of
//! them, not the sum. Over-limit stages are marked, never blocked.
//!
//! `handoff` ([`open_auto`]), `review --run` and `ship --go` ([`start_auto`])
//! tick by themselves; `lint`, `status`, `timing show` and the `ship` rehearsal
//! only read. A failed tick is a warning: timing must not stop an issue.

use std::collections::BTreeMap;
use std::fs::{self, TryLockError};
use std::io::{self, ErrorKind, Read as _, Write as _};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::config::{Config, TimingRules};
use crate::repo::{self, Issue};

const USAGE: &str = "\
用法：
  barking timing <期次目录> start|end|pause|resume <阶段> [--note 文本]
  barking timing <期次目录> show
  barking timing --limits
    阶段：plan（选题与派工）、evidence（取证）、draft（起草）、review_draft（首轮复核含返修）、visual_build（成图）、review_visual（视觉复核含修图）、ship（收尾）
    阶段可以重叠；等人或隔夜用 pause / resume 扣除。记录在系统临时目录，不入库；上限由 barking.toml 的 [timing] 定，超时只提示不阻断";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Stage {
    Plan,
    Evidence,
    Draft,
    ReviewDraft,
    VisualBuild,
    ReviewVisual,
    Ship,
}

impl Stage {
    const ALL: [Stage; 7] = [
        Stage::Plan,
        Stage::Evidence,
        Stage::Draft,
        Stage::ReviewDraft,
        Stage::VisualBuild,
        Stage::ReviewVisual,
        Stage::Ship,
    ];

    fn name(self) -> &'static str {
        match self {
            Stage::Plan => "plan",
            Stage::Evidence => "evidence",
            Stage::Draft => "draft",
            Stage::ReviewDraft => "review_draft",
            Stage::VisualBuild => "visual_build",
            Stage::ReviewVisual => "review_visual",
            Stage::Ship => "ship",
        }
    }

    fn parse(s: &str) -> Option<Stage> {
        Stage::ALL.into_iter().find(|x| x.name() == s)
    }

    fn limit(self, r: &TimingRules) -> u32 {
        match self {
            Stage::Plan => r.plan,
            Stage::Evidence => r.evidence,
            Stage::Draft => r.draft,
            Stage::ReviewDraft => r.review_draft,
            Stage::VisualBuild => r.visual_build,
            Stage::ReviewVisual => r.review_visual,
            Stage::Ship => r.ship,
        }
    }

    /// What to say about `active` seconds; empty while within the limit.
    fn verdict(self, active: i64, r: &TimingRules) -> String {
        let over = |minutes: u32| active > i64::from(minutes) * 60;
        if self == Stage::Evidence && over(r.evidence_cap) {
            format!("超时：已过 {} 分钟硬截断，收已交部分", r.evidence_cap)
        } else if self == Stage::Evidence && over(r.evidence_warn) {
            format!("超时：已过 {} 分钟，催交", r.evidence_warn)
        } else if over(self.limit(r)) {
            "超时".into()
        } else {
            String::new()
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Start,
    End,
    Pause,
    Resume,
}

impl Kind {
    const ALL: [Kind; 4] = [Kind::Start, Kind::End, Kind::Pause, Kind::Resume];

    fn parse(s: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.name() == s)
    }

    fn name(self) -> &'static str {
        match self {
            Kind::Start => "start",
            Kind::End => "end",
            Kind::Pause => "pause",
            Kind::Resume => "resume",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Event {
    at: i64,
    stage: Stage,
    kind: Kind,
    /// The automatic run this belongs to; empty for the stage's manual clock.
    run: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum State {
    #[default]
    Idle,
    Running,
    Paused,
}

/// The only legal moves. The command line refuses the others; a log that
/// holds one anyway (two processes at once) has it skipped.
fn step(state: State, kind: Kind) -> Result<State, &'static str> {
    match (state, kind) {
        (State::Idle, Kind::Start) => Ok(State::Running),
        (State::Running | State::Paused, Kind::End) => Ok(State::Idle),
        (State::Running, Kind::Pause) => Ok(State::Paused),
        (State::Paused, Kind::Resume) => Ok(State::Running),
        (_, Kind::Start) => Err("已在计时"),
        (State::Idle, _) => Err("还没有 start"),
        (State::Paused, Kind::Pause) => Err("已经暂停"),
        (State::Running, Kind::Resume) => Err("没有暂停"),
    }
}

/// One clock of a stage. It may be started again after its end (rework); the
/// intervals add up.
#[derive(Default, Debug)]
struct Clock {
    state: State,
    /// Closed active intervals.
    active: Vec<(i64, i64)>,
    /// Start of the running interval (meaningful while `Running`).
    since: i64,
    first: Option<i64>,
    last: i64,
}

impl Clock {
    /// An illegal move changes nothing. A host clock set back counts as no
    /// time passed, which keeps the active time within the span.
    fn apply(&mut self, at: i64, kind: Kind) -> Result<(), &'static str> {
        let next = step(self.state, kind)?;
        let at = match self.first {
            Some(_) => at.max(self.last),
            None => at,
        };
        if self.state == State::Running {
            self.active.push((self.since, at));
        }
        if next == State::Running {
            self.since = at;
        }
        self.first.get_or_insert(at);
        self.last = at;
        self.state = next;
        Ok(())
    }

    /// Active intervals up to `now`.
    fn intervals(&self, now: i64) -> Vec<(i64, i64)> {
        let mut all = self.active.clone();
        if self.state == State::Running {
            all.push((self.since, now.max(self.since)));
        }
        all
    }

    /// First start to last event, or to `now` while the stage is open.
    fn span(&self, now: i64) -> Option<(i64, i64)> {
        let end = if self.state == State::Idle {
            self.last
        } else {
            now.max(self.last)
        };
        self.first.map(|f| (f, end.max(f)))
    }
}

/// A stage's clocks by run. The executor's own is `""`; each automatic run
/// has another, so two reviews at once, or a stage ended and restarted by
/// hand under a running one, never close each other's interval.
#[derive(Default, Debug)]
struct Track(BTreeMap<String, Clock>);

impl Track {
    fn apply(&mut self, e: &Event) -> Result<(), &'static str> {
        if !e.run.is_empty() || e.kind == Kind::Start {
            let clock = self.0.entry(e.run.clone()).or_default();
            return clock.apply(e.at, e.kind);
        }
        // By hand the whole stage pauses, resumes or ends: running reviews
        // and clocks left by killed ones too.
        let mut moved = false;
        for clock in self.0.values_mut() {
            moved |= clock.apply(e.at, e.kind).is_ok();
        }
        if moved {
            Ok(())
        } else {
            step(self.state(), e.kind).map(|_| ())
        }
    }

    fn state(&self) -> State {
        let any = |s: State| self.0.values().any(|c| c.state == s);
        if any(State::Running) {
            State::Running
        } else if any(State::Paused) {
            State::Paused
        } else {
            State::Idle
        }
    }

    fn intervals(&self, now: i64) -> Vec<(i64, i64)> {
        self.0.values().flat_map(|c| c.intervals(now)).collect()
    }

    fn span(&self, now: i64) -> Option<(i64, i64)> {
        (self.0.values().filter_map(|c| c.span(now)))
            .reduce(|(a, b), (from, to)| (a.min(from), b.max(to)))
    }
}

/// Length of the union of `intervals`: overlapping work counts once.
fn union_secs(mut intervals: Vec<(i64, i64)>) -> i64 {
    intervals.sort_unstable();
    let (mut total, mut covered) = (0, i64::MIN);
    for (from, to) in intervals {
        let from = from.max(covered);
        if to > from {
            total += to - from;
            covered = to;
        }
    }
    total
}

/// Every stage's clocks in [`Stage::ALL`] order, and how many events were
/// skipped as illegal moves.
fn replay(events: &[Event]) -> ([Track; 7], usize) {
    let mut tracks: [Track; 7] = Default::default();
    let skipped = (events.iter())
        .filter(|e| tracks[e.stage as usize].apply(e).is_err())
        .count();
    (tracks, skipped)
}

// --- the log -----------------------------------------------------------------

/// The log of one issue: a file shared by every year's issue of that date.
#[derive(Clone, Debug)]
struct Log {
    path: PathBuf,
    /// `<YYMM>/<MMDD>`.
    issue: String,
}

/// What the tag at the head of a note says, or `None` without one.
fn parse_tag(note: &str) -> Option<(&str, &str)> {
    let (tag, _) = note.strip_prefix('[')?.split_once(']')?;
    let (issue, run) = tag.split_once(' ').unwrap_or((tag, ""));
    let (yymm, mmdd) = issue.split_once('/')?;
    (crate::is_four_digits(yymm) && crate::is_four_digits(mmdd)).then_some((issue, run))
}

/// Whether `path`, which need not exist yet, is surely outside `root`. Links
/// are followed in the part that exists; a `..` after it cannot be judged.
fn outside(path: &Path, root: &Path) -> bool {
    let (Ok(path), Ok(root)) = (std::path::absolute(path), fs::canonicalize(root)) else {
        return false;
    };
    for dir in path.ancestors() {
        if let (Ok(real), Ok(rest)) = (fs::canonicalize(dir), path.strip_prefix(dir)) {
            let plain = (rest.components()).all(|c| matches!(c, Component::Normal(_)));
            return plain && !real.starts_with(root);
        }
    }
    false
}

impl Log {
    /// Creates nothing. An error when the log could reach a commit.
    fn open(config: &Config, issue: &Issue) -> Result<Log, String> {
        issue.date()?;
        let path = (config.scratch("timing")).join(format!("{}.tsv", issue.mmdd));
        if !outside(&path, &issue.root) {
            return Err(format!(
                "系统临时目录不在仓库外（{}），计时记录可能被提交：把 TMPDIR 指到仓库外的绝对路径",
                path.display()
            ));
        }
        Ok(Log {
            path,
            issue: format!("{}/{}", issue.yymm, issue.mmdd),
        })
    }

    fn fail(&self, e: impl std::fmt::Display) -> String {
        format!("计时记录 {}：{e}", self.path.display())
    }

    /// Whether the log exists. Anything but a plain file is refused: opening
    /// a FIFO would hang, and a link can lead back into the repository.
    fn exists(&self) -> Result<bool, String> {
        match fs::symlink_metadata(&self.path) {
            Ok(m) if m.is_file() => Ok(true),
            Ok(_) => Err(self.fail("不是普通文件")),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(self.fail(e)),
        }
    }

    /// This issue's events. A line that does not say whose it is belongs to
    /// nobody: taken as this year's, it could keep a stage open for a year.
    fn parse(&self, text: &str) -> Result<Vec<Event>, String> {
        let mut events = Vec::new();
        for (i, line) in text.lines().enumerate() {
            // Whose line it is comes first: a damaged one of another issue, or
            // one torn before its tag, must not stop this issue's clocks.
            let mut cells = line.splitn(4, '\t');
            let mut cell = || cells.next().unwrap_or("");
            let (at, stage, kind, note) = (cell(), cell(), cell(), cell());
            let Some((_, run)) = parse_tag(note).filter(|(issue, _)| *issue == self.issue) else {
                continue;
            };
            let (Some(at), Some(stage), Some(kind)) = (
                repo::parse_stamp(at),
                Stage::parse(stage),
                Kind::parse(kind),
            ) else {
                return Err(self.fail(format!("第 {} 行无法识别", i + 1)));
            };
            events.push(Event {
                at,
                stage,
                kind,
                run: run.to_string(),
            });
        }
        Ok(events)
    }

    /// A log that does not exist yet has no events; nothing is created.
    fn read(&self) -> Result<Vec<Event>, String> {
        if !self.exists()? {
            return Ok(Vec::new());
        }
        let bytes = fs::read(&self.path).map_err(|e| self.fail(e))?;
        self.parse(&String::from_utf8_lossy(&bytes))
    }

    /// Records an event at the current time. `Some(why)` when the log as it
    /// stands does not allow it: nothing was written.
    fn record(
        &self,
        stage: Stage,
        kind: Kind,
        run: &str,
        note: &str,
    ) -> Result<Option<&'static str>, String> {
        let now = now();
        // Asked before the lock: `date` is a process of its own.
        let offset = crate::handoff::local_offset_min().unwrap_or(480);
        self.exists()?;
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(|e| self.fail(e))?;
        }
        let mut file = fs::OpenOptions::new()
            .read(true)
            .append(true)
            .create(true)
            .open(&self.path)
            .map_err(|e| self.fail(e))?;
        // Held until `file` closes, so the move is checked against the log it
        // is appended to.
        lock(&file).map_err(|e| self.fail(e))?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).map_err(|e| self.fail(e))?;
        let text = String::from_utf8_lossy(&bytes);
        let event = Event {
            at: now,
            stage,
            kind,
            run: run.to_string(),
        };
        let (mut tracks, _) = replay(&self.parse(&text)?);
        if let Err(why) = tracks[stage as usize].apply(&event) {
            return Ok(Some(why));
        }
        // A last line that lost its newline is closed first.
        let newline = if text.is_empty() || text.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        let tag = format!("{} {run}", self.issue);
        let note = format!("[{}] {note}", tag.trim_end()).replace(['\t', '\r', '\n'], " ");
        let line = format!(
            "{newline}{}\t{}\t{}\t{}\n",
            repo::iso_stamp(now, offset),
            stage.name(),
            kind.name(),
            note.trim_end()
        );
        file.write_all(line.as_bytes()).map_err(|e| self.fail(e))?;
        Ok(None)
    }
}

/// Waits two seconds at most: a stuck process must not hold up an issue.
fn lock(file: &fs::File) -> Result<(), String> {
    for _ in 0..40 {
        match file.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(50)),
            Err(TryLockError::Error(e)) => return Err(e.to_string()),
        }
    }
    Err("另一进程占着这份记录".into())
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

// --- automatic ticks -----------------------------------------------------------

/// A run's own clock, ended when this is dropped, so every exit path of a
/// command (an early `?` included) closes its interval. A command that is
/// killed leaves it open; `status` then shows the stage as 进行中.
pub(crate) struct Auto {
    started: Option<(Log, Stage, String)>,
}

/// Starts a clock in `stage` for a command that does real work in it.
pub(crate) fn start_auto(issue: &Issue, stage: Stage, note: &str) -> Auto {
    match warn(issue_log(issue)) {
        Some(log) => Auto::start(log, stage, note),
        None => Auto { started: None },
    }
}

fn issue_log(issue: &Issue) -> Result<Log, String> {
    let config = crate::config::for_dir(&issue.root)?;
    Log::open(&config, issue)
}

impl Auto {
    fn start(log: Log, stage: Stage, note: &str) -> Auto {
        static RUNS: AtomicU32 = AtomicU32::new(0);
        let n = RUNS.fetch_add(1, Ordering::Relaxed);
        Auto::start_as(log, stage, format!("run-{}-{n}", std::process::id()), note)
    }

    fn start_as(log: Log, stage: Stage, run: String, note: &str) -> Auto {
        // Refused when a killed process had the same id: its clock is going
        // and is not this run's to end.
        let result = match log.record(stage, Kind::Start, &run, note) {
            Ok(Some(why)) => Err(format!("阶段 {} 的 {run} {why}", stage.name())),
            other => other,
        };
        let started = warn(result).is_some();
        Auto {
            started: started.then_some((log, stage, run)),
        }
    }
}

impl Drop for Auto {
    fn drop(&mut self) {
        if let Some((log, stage, run)) = self.started.take() {
            // Refused when the stage was ended by hand meanwhile: that stands.
            warn(log.record(stage, Kind::End, &run, ""));
        }
    }
}

/// Starts the stage's manual clock unless it is going: its end comes with a
/// later command ([`end_auto`]) or by hand.
pub(crate) fn open_auto(issue: &Issue, stage: Stage, note: &str) {
    warn(issue_log(issue).and_then(|log| log.record(stage, Kind::Start, "", note)));
}

/// Ends `stage` if it is open, whoever started it.
pub(crate) fn end_auto(issue: &Issue, stage: Stage) {
    warn(issue_log(issue).and_then(|log| log.record(stage, Kind::End, "", "自动")));
}

/// Written without `eprintln!`, which panics on a closed stderr: a lost
/// warning must not change how the command ends.
fn warn<T>(result: Result<T, String>) -> Option<T> {
    result
        .map_err(|e| writeln!(io::stderr(), "warn: 未能自动计时：{e}"))
        .ok()
}

// --- reports -------------------------------------------------------------------

fn minutes(secs: i64) -> String {
    format!("{:.1}", secs as f64 / 60.0)
}

/// The stage table, or one line when nothing was recorded. Stages without
/// events are named, not listed.
fn table(events: &[Event], rules: &TimingRules, now: i64) -> String {
    let (tracks, skipped) = replay(events);
    let skipped = match skipped {
        0 => String::new(),
        n => format!("  跳过 {n} 条前后不接的事件\n"),
    };
    if tracks.iter().all(|t| t.span(now).is_none()) {
        return format!("计时：没有记录（整期上限 {} 分钟）\n{skipped}", rules.total);
    }
    let mut out = String::from("计时（分钟：活跃 / 墙钟 / 上限）\n");
    let mut row = |name: &str, active: i64, wall: i64, limit: u32, tail: &str| {
        let pad = " ".repeat(13usize.saturating_sub(crate::status::cols(name)));
        let line = format!(
            "  {name}{pad} {:>6} / {:>6} / {limit:>2}  {tail}",
            minutes(active),
            minutes(wall)
        );
        out.push_str(line.trim_end());
        out.push('\n');
    };
    let mut all: Vec<(i64, i64)> = Vec::new();
    let mut span: Option<(i64, i64)> = None;
    let mut idle = Vec::new();
    for (stage, track) in Stage::ALL.into_iter().zip(&tracks) {
        let Some((from, to)) = track.span(now) else {
            idle.push(stage.name());
            continue;
        };
        let intervals = track.intervals(now);
        let active = union_secs(intervals.clone());
        let open = match track.state() {
            State::Idle => "",
            State::Running => "进行中",
            State::Paused => "已暂停",
        };
        let verdict = stage.verdict(active, rules);
        let tail = [open, verdict.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("；");
        row(stage.name(), active, to - from, stage.limit(rules), &tail);
        all.extend(intervals);
        span = Some(span.map_or((from, to), |(a, b)| (a.min(from), b.max(to))));
    }
    let active = union_secs(all);
    let wall = span.map_or(0, |(a, b)| b - a);
    let tail = if active > i64::from(rules.total) * 60 {
        "超时，终审回报说明原因"
    } else {
        "未超"
    };
    row(
        "整期",
        active,
        wall,
        rules.total,
        &format!("{tail}（重叠只算一次）"),
    );
    if !idle.is_empty() {
        out.push_str(&format!("  未记录：{}\n", idle.join("、")));
    }
    out.push_str(&skipped);
    out
}

/// `sources/` at a glance: what reviewers and later sessions pay to read.
fn volume(sources: &Path) -> String {
    let (mut md, mut bytes, mut files) = (0usize, 0u64, 0usize);
    let mut dirs = vec![sources.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            // `DirEntry::metadata` does not follow links.
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                dirs.push(entry.path());
                continue;
            }
            files += 1;
            if entry.path().extension().is_some_and(|e| e == "md") {
                md += 1;
                bytes += meta.len();
            }
        }
    }
    format!(
        "体量：sources/ 下 {md} 个 .md 共 {:.1} KB，文件总数 {files}\n",
        bytes as f64 / 1024.0
    )
}

/// The timing table and the size line, for `status` and `ship`. Reads only;
/// an unreadable log is said, not raised.
pub(crate) fn report(config: &Config, issue: &Issue) -> String {
    let timing = match Log::open(config, issue).and_then(|log| log.read()) {
        Ok(events) => table(&events, config.timing(), now()),
        Err(e) => format!("计时：{e}\n"),
    };
    format!("{timing}{}", volume(&issue.sources()))
}

fn limits_text(r: &TimingRules) -> String {
    let mut out = format!("整期活跃上限 {} 分钟（阶段重叠只算一次）\n", r.total);
    for stage in Stage::ALL {
        out.push_str(&format!("  {:<13} {:>2}", stage.name(), stage.limit(r)));
        if stage == Stage::Evidence {
            out.push_str(&format!(
                "（{} 催交，{} 硬截断）",
                r.evidence_warn, r.evidence_cap
            ));
        }
        out.push('\n');
    }
    out
}

// --- command line ---------------------------------------------------------------

#[derive(Debug, PartialEq)]
enum Cmd {
    Limits,
    Show(PathBuf),
    Record {
        dir: PathBuf,
        kind: Kind,
        stage: Stage,
        note: String,
    },
}

fn parse_args(args: &[String]) -> Result<Cmd, String> {
    let mut pos: Vec<&str> = Vec::new();
    let (mut note, mut limits) = (None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--limits" => limits = true,
            "--note" => note = Some(it.next().ok_or("--note 缺少取值")?.clone()),
            f if f.starts_with("--") => return Err(format!("未知选项 {f}")),
            p => pos.push(p),
        }
    }
    match (pos.as_slice(), limits) {
        ([], true) if note.is_none() => Ok(Cmd::Limits),
        ([dir, "show"], false) if note.is_none() => Ok(Cmd::Show(dir.into())),
        ([dir, event, stage], false) => Ok(Cmd::Record {
            dir: dir.into(),
            kind: Kind::parse(event).ok_or_else(|| format!("未知事件「{event}」"))?,
            stage: Stage::parse(stage).ok_or_else(|| format!("未知阶段「{stage}」"))?,
            note: note.unwrap_or_default(),
        }),
        _ => Err("参数不对".into()),
    }
}

/// Whether these arguments only read (see `main`).
pub(crate) fn is_read_only(args: &[String]) -> bool {
    matches!(parse_args(args), Ok(Cmd::Limits | Cmd::Show(_)))
}

pub fn run(args: &[String]) -> ExitCode {
    let cmd = match parse_args(args) {
        Ok(c) => c,
        Err(e) => {
            let _ = writeln!(io::stderr(), "error: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    // As in `warn`: a closed pipe does not change the exit code.
    match execute(cmd) {
        Ok(text) => {
            let _ = io::stdout().write_all(text.as_bytes());
            ExitCode::SUCCESS
        }
        Err(e) => {
            let _ = writeln!(io::stderr(), "error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn execute(cmd: Cmd) -> Result<String, String> {
    match cmd {
        Cmd::Limits => Ok(limits_text(crate::config::current()?.timing())),
        Cmd::Show(dir) => {
            let issue = crate::handoff::plan_issue(&dir)?;
            let config = crate::config::for_dir(&issue.root)?;
            let log = Log::open(&config, &issue)?;
            Ok(format!(
                "{}记录：{}\n",
                table(&log.read()?, config.timing(), now()),
                log.path.display()
            ))
        }
        // The plan stage starts before `handoff` makes the directory.
        Cmd::Record {
            dir,
            kind,
            stage,
            note,
        } => {
            let issue = crate::handoff::plan_issue(&dir)?;
            let config = crate::config::for_dir(&issue.root)?;
            if let Some(why) = Log::open(&config, &issue)?.record(stage, kind, "", &note)? {
                return Err(format!("阶段 {} {why}，不能 {}", stage.name(), kind.name()));
            }
            Ok(format!("{} {} {}\n", issue.mmdd, stage.name(), kind.name()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Events from `(minute, stage, kind)` rows.
    fn events(rows: &[(i64, &str, &str)]) -> Vec<Event> {
        rows.iter()
            .map(|(m, s, k)| Event {
                at: m * 60,
                stage: Stage::parse(s).unwrap(),
                kind: Kind::parse(k).unwrap(),
                run: String::new(),
            })
            .collect()
    }

    fn active(rows: &[(i64, &str, &str)], stage: Stage, now: i64) -> i64 {
        let (tracks, _) = replay(&events(rows));
        union_secs(tracks[stage as usize].intervals(now * 60)) / 60
    }

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("barking-timing-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn stage_order_matches_its_index() {
        for (i, s) in Stage::ALL.into_iter().enumerate() {
            assert_eq!(s as usize, i);
            assert_eq!(Stage::parse(s.name()), Some(s));
        }
    }

    #[test]
    fn pauses_are_taken_out_and_reruns_add_up() {
        let rows = [
            (0, "draft", "start"),
            (4, "draft", "pause"),
            (600, "draft", "resume"),
            (602, "draft", "end"),
            (610, "draft", "start"),
            (611, "draft", "end"),
        ];
        assert_eq!(active(&rows, Stage::Draft, 9999), 7);
        let (tracks, _) = replay(&events(&rows));
        assert_eq!(
            tracks[Stage::Draft as usize].span(9999 * 60),
            Some((0, 611 * 60))
        );
        // Ended while paused: the pause stays out.
        let paused = [
            (0, "ship", "start"),
            (2, "ship", "pause"),
            (90, "ship", "end"),
        ];
        assert_eq!(active(&paused, Stage::Ship, 9999), 2);
        // Never ended: it runs until now.
        assert_eq!(active(&[(0, "plan", "start")], Stage::Plan, 5), 5);
    }

    #[test]
    fn overlapping_stages_count_once_in_the_total() {
        let rows = [
            (0, "evidence", "start"),
            (5, "draft", "start"),
            (8, "evidence", "end"),
            (11, "draft", "end"),
            (20, "ship", "start"),
            (22, "ship", "end"),
        ];
        let text = table(&events(&rows), &TimingRules::default(), 9999 * 60);
        // 11 + 2 minutes active, 22 minutes wall.
        assert!(text.contains("13.0 /   22.0 / 30  未超"), "{text}");
        assert!(!text.contains("超时"), "{text}");
        assert!(text.contains("未记录：plan、review_draft"), "{text}");
    }

    #[test]
    fn over_limit_stages_and_issue_are_marked() {
        let r = TimingRules::default();
        let verdict = |s: Stage, m: i64| s.verdict(m * 60, &r);
        assert_eq!(verdict(Stage::Draft, 6), "");
        assert_eq!(verdict(Stage::Draft, 7), "超时");
        assert_eq!(verdict(Stage::Evidence, 8), "");
        assert_eq!(verdict(Stage::Evidence, 9), "超时");
        assert!(verdict(Stage::Evidence, 16).contains("催交"));
        assert!(verdict(Stage::Evidence, 21).contains("硬截断"));
        // Whole issue: 30 active minutes pass, 31 do not; a pause does not count.
        let issue = |end: i64| {
            let rows = [
                (0, "evidence", "start"),
                (20, "evidence", "end"),
                (20, "draft", "start"),
                (21, "draft", "pause"),
                (100, "draft", "resume"),
                (end, "draft", "end"),
            ];
            table(&events(&rows), &r, 9999 * 60)
        };
        assert!(issue(109).contains("30.0 /  109.0 / 30  未超"));
        assert!(issue(110).contains("31.0 /  110.0 / 30  超时"));
    }

    #[test]
    fn illegal_moves_are_refused_and_skipped() {
        assert!(step(State::Idle, Kind::End).is_err());
        assert!(step(State::Running, Kind::Start).is_err());
        assert!(step(State::Paused, Kind::Start).is_err());
        assert!(step(State::Running, Kind::Resume).is_err());
        let (tracks, skipped) = replay(&events(&[
            (0, "plan", "start"),
            (1, "plan", "start"),
            (2, "plan", "resume"),
            (3, "plan", "end"),
            (4, "plan", "end"),
        ]));
        assert_eq!(skipped, 3);
        assert_eq!(tracks[0].intervals(9999), [(0, 180)]);
        let lone = table(&events(&[(0, "plan", "end")]), &TimingRules::default(), 0);
        assert!(
            lone.contains("没有记录") && lone.contains("跳过 1 条"),
            "{lone}"
        );
    }

    fn log_at(path: PathBuf, issue: &str) -> Log {
        Log {
            path,
            issue: issue.into(),
        }
    }

    #[test]
    fn a_clock_set_back_keeps_active_within_wall() {
        let rows = [
            (600, "draft", "start"),
            (605, "draft", "pause"),
            (590, "draft", "resume"),
            (610, "draft", "end"),
        ];
        assert_eq!(active(&rows, Stage::Draft, 9999), 10);
        let (tracks, _) = replay(&events(&rows));
        assert_eq!(tracks[2].span(0), Some((600 * 60, 610 * 60)));
    }

    #[test]
    fn log_survives_a_new_session_and_keeps_one_line_per_event() {
        let dir = temp("log");
        let log = log_at(dir.join("sub/0102.tsv"), "2701/0102");
        assert!(log.read().unwrap().is_empty());
        assert!(!dir.exists(), "reading must not create anything");
        let start = || log.record(Stage::Plan, Kind::Start, "", "a\tb\nc");
        assert_eq!(start(), Ok(None));
        assert_eq!(start(), Ok(Some("已在计时")));
        let text = || fs::read_to_string(&log.path).unwrap();
        assert!(text().ends_with("\tplan\tstart\t[2701/0102] a b c\n"));
        // Across hosts the offset is part of the stamp; a last line without
        // its newline must not swallow the next event.
        let hand = format!(
            "{}2027-01-02T00:10:00+08:00\tdraft\tstart\t[2701/0102]\n\
             2027-01-01T11:15:00-05:00\tdraft\tend\t[2701/0102] x",
            text()
        );
        fs::write(&log.path, hand).unwrap();
        assert_eq!(log.record(Stage::Plan, Kind::End, "", ""), Ok(None));
        assert_eq!(text().lines().count(), 4);
        let (tracks, skipped) = replay(&log.read().unwrap());
        assert_eq!((tracks[0].state(), skipped), (State::Idle, 0));
        assert_eq!(union_secs(tracks[2].intervals(0)), 5 * 60);
        // Another year's issue of the same date has its own clocks.
        let other = log_at(log.path.clone(), "2601/0102");
        other.record(Stage::Ship, Kind::Start, "", "").unwrap();
        assert!(other.read().unwrap().iter().all(|e| e.stage != Stage::Plan));
        assert!(log.read().unwrap().iter().all(|e| e.stage != Stage::Ship));
        fs::write(&log.path, "yesterday\tdraft\tstart\t[2701/0102]").unwrap();
        assert!(log.read().unwrap_err().contains("第 1 行"));
        fs::remove_dir_all(&dir).unwrap();
        // Lines that name no issue or another one are left alone.
        fs::create_dir_all(log.path.parent().unwrap()).unwrap();
        let strange = b"2026-01-02T08:00:00+08:00\tdraft\tstart\told\n\
            x\ty\tz\t[2601/0102]\textra \xff\n2026-01-02T08:00:00+08:00\tdraft\n";
        fs::write(&log.path, strange).unwrap();
        assert!(log.read().unwrap().is_empty());
        assert_eq!(log.record(Stage::Draft, Kind::Start, "", ""), Ok(None));
        fs::remove_dir_all(&dir).unwrap();
        // A directory, FIFO or link in its place is refused, not opened.
        fs::create_dir_all(&log.path).unwrap();
        assert!(log.read().unwrap_err().contains("不是普通文件"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_log_inside_the_repository_is_never_outside() {
        let dir = temp("outside");
        let root = dir.join("repo");
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::create_dir(dir.join("else")).unwrap();
        let ok = |p: PathBuf| outside(&p, &root);
        assert!(ok(dir.join("else/new/0102.tsv")) && ok(dir.join("new/0102.tsv")));
        assert!(ok(root.join("../else/0102.tsv")));
        assert!(!ok(root.join("docs/0102.tsv")) && !ok(root.join("new/a/0102.tsv")));
        assert!(!ok(dir.join("new/../repo/docs/0102.tsv")));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(root.join("docs"), dir.join("link")).unwrap();
            assert!(!ok(dir.join("link/new/0102.tsv")));
        }
        // Relative and not there yet: judged from the current directory.
        let here = std::env::current_dir().unwrap();
        assert!(!outside(Path::new("no-such-dir/0102.tsv"), &here));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn by_hand_pause_and_resume_reach_automatic_runs() {
        let run = |m: i64, kind: Kind, run: &str| Event {
            at: m * 60,
            stage: Stage::Draft,
            kind,
            run: run.into(),
        };
        // Only automatic clocks, then one beside the manual clock.
        for first in ["run-2", ""] {
            let (tracks, skipped) = replay(&[
                run(0, Kind::Start, "run-1"),
                run(1, Kind::Start, first),
                run(3, Kind::Pause, ""),
                run(500, Kind::Resume, ""),
                run(501, Kind::End, "run-1"),
                run(504, Kind::End, first),
            ]);
            assert_eq!(skipped, 0, "{first}");
            assert_eq!(union_secs(tracks[2].intervals(9999 * 60)), 7 * 60);
            assert_eq!(tracks[2].state(), State::Idle);
        }
        let (_, skipped) = replay(&[
            run(0, Kind::Start, "run-1"),
            run(1, Kind::Resume, ""),
            run(2, Kind::Pause, ""),
            run(3, Kind::Pause, ""),
        ]);
        assert_eq!(skipped, 2);
    }

    #[test]
    fn parallel_writers_see_each_other() {
        let dir = temp("race");
        let log = log_at(dir.join("0102.tsv"), "2701/0102");
        let started = std::thread::scope(|s| {
            let all: Vec<_> = (0..8)
                .map(|_| s.spawn(|| log.record(Stage::Draft, Kind::Start, "", "")))
                .collect();
            (all.into_iter())
                .map(|t| t.join().unwrap().unwrap())
                .filter(Option::is_none)
                .count()
        });
        assert_eq!(started, 1);
        assert_eq!(replay(&log.read().unwrap()).1, 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn auto_ticks_close_only_what_they_opened() {
        let dir = temp("auto");
        let log = log_at(dir.join("0102.tsv"), "2701/0102");
        let stage = Stage::ReviewDraft;
        let state = || replay(&log.read().unwrap()).0[stage as usize].state();
        let hand = |kind| assert_eq!(log.record(stage, kind, "", ""), Ok(None));
        let run = || Auto::start(log.clone(), stage, "x");
        drop(run());
        assert_eq!(state(), State::Idle);
        // Two runs at once: the stage lasts until the later one is back.
        let (first, second) = (run(), run());
        drop(first);
        assert_eq!(state(), State::Running);
        drop(second);
        assert_eq!(state(), State::Idle);
        // Ended and started again by hand under a run: the new one goes on.
        let under = run();
        hand(Kind::End);
        assert_eq!(state(), State::Idle);
        hand(Kind::Start);
        drop(under);
        assert_eq!(state(), State::Running);
        hand(Kind::End);
        assert_eq!(replay(&log.read().unwrap()).1, 0);
        // A run refused its start does not end the clock it ran into.
        let twin = || Auto::start_as(log.clone(), stage, "run-1-0".into(), "");
        let owner = twin();
        let n = log.read().unwrap().len();
        drop(twin());
        assert_eq!((log.read().unwrap().len(), state()), (n, State::Running));
        drop(owner);
        assert_eq!(state(), State::Idle);
        fs::remove_dir_all(&dir).unwrap();
        // An unwritable log only warns.
        fs::write(&dir, "a file").unwrap();
        drop(run());
        fs::remove_file(&dir).unwrap();
    }

    #[test]
    fn args_and_read_only_commands() {
        let p = |v: &[&str]| parse_args(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let ro = |v: &[&str]| is_read_only(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(p(&["--limits"]), Ok(Cmd::Limits));
        assert_eq!(p(&["d", "show"]), Ok(Cmd::Show("d".into())));
        assert_eq!(
            p(&["d", "pause", "draft", "--note", "等终审"]),
            Ok(Cmd::Record {
                dir: "d".into(),
                kind: Kind::Pause,
                stage: Stage::Draft,
                note: "等终审".into(),
            })
        );
        for bad in [
            &[][..],
            &["d"],
            &["d", "start"],
            &["d", "stop", "draft"],
            &["d", "start", "lunch"],
            &["d", "start", "draft", "--note"],
            &["d", "show", "--limits"],
            &["d", "show", "--nope"],
        ] {
            assert!(p(bad).is_err(), "{bad:?}");
        }
        assert!(ro(&["--limits"]) && ro(&["d", "show"]));
        assert!(!ro(&["d", "start", "draft"]));
    }

    #[test]
    fn volume_counts_markdown_and_all_files() {
        let dir = temp("volume");
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::write(dir.join("a.md"), vec![b'x'; 1024]).unwrap();
        fs::write(dir.join("sub/b.md"), vec![b'x'; 512]).unwrap();
        fs::write(dir.join("a.txt"), "x").unwrap();
        let line = volume(&dir);
        assert!(line.contains("2 个 .md 共 1.5 KB，文件总数 3"), "{line}");
        fs::remove_dir_all(&dir).unwrap();
    }
}
