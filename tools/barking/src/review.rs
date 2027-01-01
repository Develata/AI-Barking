//! `barking review`: assemble the cross-model review of an issue (EDITORIAL.md
//! 核验流程 step 5, templates/cards/README.md step 5, docs/workflow/harness.md)
//! and, with `--run`, hand it to the selected reviewer backend (`codex` or
//! `claude`); `--reviewer print-only` only writes the prompt file for any
//! external cross-family read-only session.
//!
//! This module only does the mechanical part: fill the prompt template, pick
//! the images, convert paths for the host and build the command line. Reading the
//! report, judging each finding and recording the verdict in `fact-check.md`
//! stay with the main executor; the reviewer must be independent, so nothing
//! about the expected outcome goes into the prompt.

use std::fmt::Write as _;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Instant;

use crate::card::{self, Job, Kind, Spec};
use crate::config::{AnnotPost, Config};
use crate::offsite;
use crate::repo::Issue;
use crate::timing::{self, Stage};

/// Read at run time from the repository's template directory.
const VISUAL_TEMPLATE: &str = "cards/visual-review.md";
/// Read at run time from the repository's template directory.
const REVERSE_TEMPLATE: &str = "reverse-review.md";
/// Read at run time from the repository's template directory.
const STYLE_TEMPLATE: &str = "style-review.md";
const USAGE: &str = "用法：barking review <期次目录> (--draft | --visual | --reverse | --style) [--full] [--all-images] [--reviewer codex|claude|print-only] [--executor claude|gpt|gemini|deepseek|minimax|其他家族名] [--effort medium|high|xhigh|max] [--run [--brief]]";

/// Default GPT model for `--reviewer codex` (override via `BARKING_CODEX_MODEL`);
/// the reviewer must be a different model family from the main executor
/// (docs/workflow/harness.md).
const DEFAULT_CODEX_MODEL: &str = "gpt-6.2-sol";
/// Default Claude model for `--reviewer claude` (override via `BARKING_CLAUDE_MODEL`).
const DEFAULT_CLAUDE_MODEL: &str = "opus";
const CODEX_EFFORTS: [&str; 4] = ["medium", "high", "xhigh", "max"];
const CLAUDE_EFFORTS: [&str; 3] = ["medium", "high", "max"];
/// `medium` runs are capped at 20 minutes; above that research may run for
/// hours, so there is no cap (`timeout 0`).
const MEDIUM_TIMEOUT_SECS: u32 = 1200;
const DEFAULT_DISTRO: &str = "Debian";
const DEFAULT_WSL_CODEX: &str = "/home/deve/.bun/bin/codex";
/// Native hosts find Codex / Claude on PATH unless overridden.
const DEFAULT_NATIVE_CODEX: &str = "codex";
const DEFAULT_CLAUDE: &str = "claude";
const CLAUDE_REVERSE_TOOLS: &str = "Read,Grep,Glob,WebSearch,WebFetch";
const CLAUDE_VISUAL_TOOLS: &str = "Read,Grep,Glob";
/// Lines of the report echoed after `--run`.
const REPORT_PREVIEW_LINES: usize = 40;
/// EDITORIAL.md sections the visual reviewer needs as its rule book.
pub(crate) const VISUAL_RULE_SECTIONS: [&str; 2] = ["省流卡与批注截图", "速览"];
/// Only text goes into git (AGENTS.md), so every tracked file is a text
/// archive the reverse reviewer may read, except the few binary kinds that
/// predate the rule or slip through; those are listed here, not the text ones.
const BINARY_EXTS: [&str; 18] = [
    "png", "jpg", "jpeg", "gif", "webp", "pdf", "mp4", "webm", "mov", "mp3", "m4a", "wav", "zip",
    "gz", "woff", "woff2", "ttf", "ico",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Visual,
    Reverse,
    /// 读者稿检查: a lay reader with no tools and no issue context.
    Style,
}

impl Mode {
    /// File-name stem of the prompt and report.
    fn name(self) -> &'static str {
        match self {
            Mode::Visual => "visual",
            Mode::Reverse => "reverse",
            Mode::Style => "style",
        }
    }

    /// The heading under which the verdict is recorded in `fact-check.md`.
    fn heading(self) -> &'static str {
        match self {
            Mode::Visual => "视觉复核",
            Mode::Reverse => "反向核验",
            Mode::Style => "读者稿检查",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Reviewer {
    Codex,
    Claude,
    PrintOnly,
}

impl Reviewer {
    fn parse(s: &str) -> Result<Self, String> {
        match s {
            "codex" => Ok(Reviewer::Codex),
            "claude" => Ok(Reviewer::Claude),
            "print-only" => Ok(Reviewer::PrintOnly),
            _ => Err(format!(
                "--reviewer 须为 codex、claude、print-only，得到「{s}」"
            )),
        }
    }
}

/// Model family of the main executor or a reviewer. The reviewer must come
/// from a different family than the executor (docs/workflow/harness.md);
/// `--run` refuses to start a same-family or undeclared review.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Family {
    Claude,
    Gpt,
    Gemini,
    DeepSeek,
    MiniMax,
    /// Any other self-declared family, lower-cased (`qwen`). Neither reviewer
    /// backend belongs to one, so the gate lets it through.
    Other(String),
}

/// Words that name the two reviewer families without being their accepted
/// spelling (`claude-opus`, `gpt-6`). As [`Family::Other`] they would pass the
/// gate against their own family, so they are refused instead.
const REVIEWER_FAMILY_WORDS: [&str; 10] = [
    "claude",
    "anthropic",
    "opus",
    "sonnet",
    "haiku",
    "fable",
    "mythos",
    "gpt",
    "openai",
    "codex",
];
const MAX_FAMILY_NAME: usize = 32;

impl Family {
    /// The one check of an executor value (`--executor`, `BARKING_EXECUTOR`).
    /// Errors never show the value: a mistyped setting can hold anything.
    pub(crate) fn parse(s: &str) -> Result<Self, String> {
        let name = s.trim().to_ascii_lowercase();
        match name.as_str() {
            "claude" | "anthropic" => return Ok(Family::Claude),
            "gpt" | "openai" | "codex" => return Ok(Family::Gpt),
            "gemini" | "google" | "antigravity" => return Ok(Family::Gemini),
            "deepseek" => return Ok(Family::DeepSeek),
            "minimax" => return Ok(Family::MiniMax),
            _ => {}
        }
        // Not a leading `-`: `--executor --run` has lost its value.
        let valid = (1..=MAX_FAMILY_NAME).contains(&name.len())
            && !name.starts_with('-')
            && (name.bytes()).all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'));
        if !valid {
            return Err(format!(
                "须为 claude、gpt、gemini、deepseek、minimax，或其他家族名（至多 {MAX_FAMILY_NAME} 个 ASCII 字母、数字、-、_，不以 - 开头）"
            ));
        }
        // OpenAI's o-series (`o3`, `o4-mini`) has no family word in its name.
        let o_series = name.strip_prefix('o').is_some_and(|rest| {
            let number = rest.split('-').next().unwrap_or("");
            !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit())
        });
        if o_series || REVIEWER_FAMILY_WORDS.iter().any(|w| name.contains(w)) {
            return Err("含 Claude 或 GPT 家族的名称：写家族名 claude 或 gpt，不写型号".into());
        }
        Ok(Family::Other(name))
    }

    pub(crate) fn label(&self) -> &str {
        match self {
            Family::Claude => "Claude",
            Family::Gpt => "GPT",
            Family::Gemini => "Gemini",
            Family::DeepSeek => "DeepSeek",
            Family::MiniMax => "MiniMax",
            Family::Other(name) => name,
        }
    }
}

impl Reviewer {
    fn family(self) -> Option<Family> {
        match self {
            Reviewer::Codex => Some(Family::Gpt),
            Reviewer::Claude => Some(Family::Claude),
            Reviewer::PrintOnly => None,
        }
    }
}

/// The cross-family rule as a gate: `Ok` carries the line to print, `Err`
/// stops the command. Without `--run` nothing is executed, so an undeclared
/// executor is only a warning; with `--run` it must be declared and differ.
fn family_gate(reviewer: Reviewer, executor: Option<Family>, run: bool) -> Result<String, String> {
    let Some(rf) = reviewer.family() else {
        return Ok("-- 交给与主执行方不同模型家族（如 GPT、Claude、Gemini、DeepSeek、MiniMax）、不带本期上下文的只读会话".into());
    };
    match executor {
        Some(ef) if ef == rf => Err(format!(
            "主执行方与复核方同为 {} 家族，不是独立复核：改用 --reviewer {} 或 --reviewer print-only",
            rf.label(),
            if rf == Family::Gpt { "claude" } else { "codex" }
        )),
        Some(ef) => Ok(format!(
            "-- 家族互斥：主执行方 {}（自报），复核方 {}",
            ef.label(),
            rf.label()
        )),
        None if run => Err(
            "--run 须先声明主执行方家族：--executor claude|gpt|gemini|deepseek|minimax|其他家族名，或设环境变量 BARKING_EXECUTOR"
                .into(),
        ),
        None => Ok(format!(
            "warn: 未声明主执行方家族（--executor 或 BARKING_EXECUTOR）；主执行方是 {} 时不要运行这条命令",
            rf.label()
        )),
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Selection {
    One(Mode),
    Draft,
}

#[derive(Debug)]
struct Opts {
    dir: PathBuf,
    selection: Selection,
    reviewer: Reviewer,
    effort: String,
    run: bool,
    brief: bool,
    /// `--executor`; `None` falls back to `BARKING_EXECUTOR` in [`execute`].
    executor: Option<Family>,
    /// For the reverse review: list every tracked text file instead of the focused
    /// set (see [`focus_files`]).
    full: bool,
    /// For the visual review: attach every uploaded image, the text cards too
    /// (what issues before `card::BARK_FIRST_FROM` always do).
    all_images: bool,
}

/// How much of the issue the reverse reviewer is told to read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Scope {
    /// Every tracked text file of the issue (`--full`).
    Full,
    /// The files that carry or back the public text; `rest` more tracked
    /// files exist and may only be grepped. The 1018 second round read all
    /// ~190 archives and ran past the 20-minute `medium` cap with no report.
    Focused { rest: usize },
}

pub fn run(args: &[String]) -> ExitCode {
    let opts = match parse_args(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match execute(&opts) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn parse_args(args: &[String]) -> Result<Opts, String> {
    let (mut visual, mut reverse, mut run, mut full) = (false, false, false, false);
    let (mut style, mut draft, mut brief, mut all_images) = (false, false, false, false);
    let mut executor: Option<Family> = None;
    let mut reviewer = Reviewer::Codex;
    let mut effort: Option<String> = None;
    let mut dir: Option<PathBuf> = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--visual" => visual = true,
            "--reverse" => reverse = true,
            "--style" => style = true,
            "--draft" => draft = true,
            "--brief" => brief = true,
            "--run" => run = true,
            // An empty value counts as not given, here and below.
            "--executor" => {
                let v = it.next().ok_or("--executor 缺少取值")?;
                if let Some(v) = given(v) {
                    executor = Some(Family::parse(v).map_err(|e| format!("--executor {e}"))?);
                }
            }
            s if s.starts_with("--executor=") => {
                if let Some(v) = given(&s["--executor=".len()..]) {
                    executor = Some(Family::parse(v).map_err(|e| format!("--executor {e}"))?);
                }
            }
            "--full" => full = true,
            "--all-images" => all_images = true,
            "--reviewer" => {
                let v = it.next().ok_or("--reviewer 缺少取值")?;
                if let Some(v) = given(v) {
                    reviewer = Reviewer::parse(v)?;
                }
            }
            s if s.starts_with("--reviewer=") => {
                if let Some(v) = given(&s["--reviewer=".len()..]) {
                    reviewer = Reviewer::parse(v)?;
                }
            }
            "--effort" => {
                let v = it.next().ok_or("--effort 缺少取值")?;
                effort = given(v).map(str::to_string).or(effort);
            }
            s if s.starts_with("--effort=") => {
                effort = given(&s["--effort=".len()..])
                    .map(str::to_string)
                    .or(effort);
            }
            s if s.starts_with("--") => return Err(format!("未知选项 {s}")),
            _ => {
                if dir.replace(PathBuf::from(a)).is_some() {
                    return Err("只能给一个期次目录".into());
                }
            }
        }
    }
    let selection = match (visual, reverse, style, draft) {
        (true, false, false, false) => Selection::One(Mode::Visual),
        (false, true, false, false) => Selection::One(Mode::Reverse),
        (false, false, true, false) => Selection::One(Mode::Style),
        (false, false, false, true) => Selection::Draft,
        _ => return Err("须指定且只选 --draft、--visual、--reverse、--style 之一".into()),
    };
    if full && !(reverse || draft) {
        return Err("--full 只用于 --reverse 或 --draft 中的反向核验".into());
    }
    if all_images && !visual {
        return Err("--all-images 只用于 --visual".into());
    }
    if brief && !run {
        return Err("--brief 只用于 --run".into());
    }
    if reviewer == Reviewer::PrintOnly && run {
        return Err("--reviewer print-only 只生成提示词文件，不能与 --run 同用".into());
    }
    let effort = match (reviewer, effort) {
        (Reviewer::Claude, None) => String::from("high"),
        (_, None) => String::from("medium"),
        (Reviewer::Claude, Some(e)) => {
            if !CLAUDE_EFFORTS.contains(&e.as_str()) {
                return Err(format!(
                    "--reviewer claude 的 --effort 须为 {}，得到「{e}」",
                    CLAUDE_EFFORTS.join("、")
                ));
            }
            e
        }
        (_, Some(e)) => {
            if !CODEX_EFFORTS.contains(&e.as_str()) {
                return Err(format!(
                    "--effort 须为 {}，得到「{e}」",
                    CODEX_EFFORTS.join("、")
                ));
            }
            e
        }
    };
    let dir = dir.ok_or("缺少期次目录")?;
    Ok(Opts {
        dir,
        selection,
        reviewer,
        effort,
        run,
        brief: run && (brief || draft),
        executor,
        full,
        all_images,
    })
}

/// One image handed to the visual reviewer.
#[derive(Debug, PartialEq, Eq)]
struct Attachment {
    /// Path relative to the issue directory, `/`-separated.
    file: String,
    label: &'static str,
}

/// What `execute` needs from a mode: the prompt text, the images, the
/// directory Codex works in and anything worth telling the user.
struct Review {
    prompt: String,
    images: Vec<String>,
    /// Codex's `-C` directory: the issue for `--visual`, the repo root for
    /// `--reverse` (it reads EDITORIAL.md and the other issues' conventions).
    cwd: PathBuf,
    search: bool,
    warnings: Vec<String>,
    /// One line for the summary, e.g. `附图 14 张`.
    scope: String,
}

fn given(value: &str) -> Option<&str> {
    Some(value).filter(|v| !v.trim().is_empty())
}

fn execute(opts: &Opts) -> Result<ExitCode, String> {
    // Executor, models, templates and scratch all come from the issue's
    // repository.
    let config = crate::config::for_issue(&opts.dir)?;
    // The family gate runs before anything else is spawned (git ls-files in
    // the reverse plan); print-only runs nothing, so it ignores the executor.
    let gate = if opts.reviewer == Reviewer::PrintOnly {
        family_gate(opts.reviewer, None, false)?
    } else {
        let executor = match &opts.executor {
            Some(f) => Some(f.clone()),
            None => match config.lookup("BARKING_EXECUTOR") {
                Some((v, layer)) => Some(
                    Family::parse(&v)
                        .map_err(|e| format!("BARKING_EXECUTOR（来自{}）{e}", layer.label()))?,
                ),
                None => None,
            },
        };
        family_gate(opts.reviewer, executor, opts.run)?
    };
    let issue = Issue::resolve(&opts.dir)?;
    let execute = |mode, review| execute_review(opts, &config, &issue, mode, review, &gate);
    let plan = |mode| match mode {
        Mode::Visual => plan_visual(&config, &issue, opts.all_images),
        Mode::Reverse => plan_reverse(&config, &issue, opts.full),
        Mode::Style => plan_style(&config, &issue),
    };
    // Keep the style review out of the issue until the reverse reviewer has finished reading.
    let finish = |(code, style): (ExitCode, Option<PathBuf>)| -> Result<ExitCode, String> {
        if let Some(report) = style {
            println!("{}", save_style_report(&issue, &report)?);
        }
        Ok(code)
    };
    // Held until the reviewers are back; only `--run` starts any.
    let clock = |stage| {
        opts.run
            .then(|| timing::start_auto(&issue, stage, "review --run"))
    };
    if let Selection::One(mode) = opts.selection {
        let review = plan(mode)?;
        let _clock = clock(match mode {
            Mode::Visual => Stage::ReviewVisual,
            Mode::Reverse | Mode::Style => Stage::ReviewDraft,
        });
        return execute(mode, review).and_then(finish);
    }
    // Freeze both inputs before starting either reviewer. Visual review depends on final images.
    let style = plan(Mode::Style)?;
    let reverse = plan(Mode::Reverse)?;
    let _clock = clock(Stage::ReviewDraft);
    let (style, reverse) = if opts.run {
        std::thread::scope(|s| {
            let style = s.spawn(|| execute(Mode::Style, style));
            let reverse = execute(Mode::Reverse, reverse);
            (
                style
                    .join()
                    .unwrap_or_else(|_| Err("读者稿复核线程异常退出".into())),
                reverse,
            )
        })
    } else {
        (execute(Mode::Style, style), execute(Mode::Reverse, reverse))
    };
    let mut code = ExitCode::SUCCESS;
    for (mode, result) in [(Mode::Style, style), (Mode::Reverse, reverse)] {
        match result.and_then(finish) {
            Ok(c) if c == ExitCode::SUCCESS => {}
            Ok(_) => code = ExitCode::FAILURE,
            Err(e) => {
                eprintln!("error: {}：{e}", mode.heading());
                code = ExitCode::FAILURE;
            }
        }
    }
    Ok(code)
}

fn execute_review(
    opts: &Opts,
    config: &Config,
    issue: &Issue,
    mode: Mode,
    review: Review,
    gate: &str,
) -> Result<(ExitCode, Option<PathBuf>), String> {
    for img in &review.images {
        if !safe_arg(img) {
            return Err(format!(
                "图片名「{img}」含需要转义的字符，改用字母、数字与 . _ - /"
            ));
        }
    }

    // Prompt and report stay out of the repo (reports are drafts, see
    // fact-check.md "未入库"); a finished report is never overwritten.
    let work = config.scratch("review").join(&issue.mmdd);
    fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", work.display()))?;
    let (prompt_path, report_path) = claim_serial(&work, mode, &review.prompt)?;

    // Shown before any path conversion: when WSL or Codex is unavailable the
    // prompt still goes to the fallback reviewer (templates/cards/README.md
    // step 5).
    for w in &review.warnings {
        println!("warn: {}：{w}", mode.heading());
    }
    if opts.brief {
        println!(
            "{} · {} · 提示词 {}",
            mode.heading(),
            review.scope,
            prompt_path.display()
        );
    } else {
        println!("== {}：{}", mode.heading(), issue.rel());
        println!(
            "提示词：{}（{} 字符）",
            prompt_path.display(),
            review.prompt.chars().count()
        );
        println!("报告：{}", report_path.display());
        println!("{}", review.scope);
    }

    if opts.reviewer == Reviewer::PrintOnly {
        println!("工作目录：{}", review.cwd.display());
        if !review.images.is_empty() {
            println!("待看图片（相对工作目录）：");
            for img in &review.images {
                println!("  - {img}");
            }
        }
        println!("-- 仅生成提示词（--reviewer print-only）：输出原样保存至上述报告路径");
        println!("{gate}");
        println!("{}", verdict_hint(issue, mode));
        return Ok((ExitCode::SUCCESS, None));
    }

    let secs = timeout_secs(&opts.effort);
    let invocation = match opts.reviewer {
        Reviewer::Codex => {
            let model = model_name(config, "BARKING_CODEX_MODEL", DEFAULT_CODEX_MODEL)?;
            let (host, binary, timeout_bin) = if cfg!(windows) {
                let distro = config
                    .get("BARKING_WSL_DISTRO")
                    .unwrap_or_else(|| DEFAULT_DISTRO.into());
                let codex = config
                    .get("BARKING_WSL_CODEX")
                    .unwrap_or_else(|| DEFAULT_WSL_CODEX.into());
                if !codex.starts_with('/') {
                    return Err(format!(
                        "BARKING_WSL_CODEX 应为 WSL 内的绝对路径，现在是「{codex}」（Git Bash 会改写以 / 开头的变量值，设置时加 MSYS_NO_PATHCONV=1）"
                    ));
                }
                (Host::Wsl { distro }, codex, Some("timeout".to_string()))
            } else {
                let codex = config
                    .get("BARKING_CODEX")
                    .unwrap_or_else(|| DEFAULT_NATIVE_CODEX.into());
                (Host::Native, codex, find_timeout())
            };
            Invocation {
                cwd: host.path(&review.cwd)?,
                report: host.path(&report_path)?,
                prompt: host.path(&prompt_path)?,
                host,
                binary,
                timeout_bin,
                effort: opts.effort.clone(),
                secs,
                backend: Backend::Codex {
                    model,
                    images: review.images.clone(),
                    search: review.search,
                },
            }
        }
        Reviewer::Claude => {
            let model = model_name(config, "BARKING_CLAUDE_MODEL", DEFAULT_CLAUDE_MODEL)?;
            let binary = config
                .get("BARKING_CLAUDE")
                .unwrap_or_else(|| DEFAULT_CLAUDE.into());
            let host = Host::Native;
            let tools = match mode {
                Mode::Reverse => CLAUDE_REVERSE_TOOLS,
                Mode::Visual => CLAUDE_VISUAL_TOOLS,
                Mode::Style => "",
            };
            Invocation {
                cwd: host.path(&review.cwd)?,
                report: host.path(&report_path)?,
                prompt: host.path(&prompt_path)?,
                host,
                binary,
                timeout_bin: find_timeout(),
                effort: opts.effort.clone(),
                secs,
                backend: Backend::Claude { model, tools },
            }
        }
        Reviewer::PrintOnly => unreachable!(),
    };

    if invocation.secs > 0 && invocation.timeout_bin.is_none() {
        println!(
            "warn: 未找到 timeout / gtimeout（macOS 可运行 brew install coreutils 安装）；本次命令不限时"
        );
    }
    println!(
        "复核方 {}，模型 {}，effort {}，{}",
        invocation.backend.label(),
        invocation.backend.model(),
        opts.effort,
        match (invocation.secs, &invocation.timeout_bin) {
            (0, _) => "不限时".to_string(),
            (_, None) => "不限时（未装 timeout/gtimeout）".to_string(),
            (s, Some(t)) => format!("限时 {s} 秒（{t}）"),
        }
    );
    if !opts.brief {
        println!("命令（可直接粘到 {} 运行）：", invocation.host.shell());
        println!("{}", invocation.display());
        println!("{}", verdict_hint(issue, mode));
    }
    println!("{gate}");

    if !opts.run {
        return Ok((ExitCode::SUCCESS, None));
    }
    let code = run_and_report(&invocation, &report_path, opts.brief)?;
    let style = (mode == Mode::Style && code == ExitCode::SUCCESS).then_some(report_path);
    Ok((code, style))
}

/// Where the main executor records its verdict on the report.
fn verdict_hint(issue: &Issue, mode: Mode) -> String {
    match mode {
        Mode::Style => format!(
            "-- 报告存为 {}/sources/style-review.md（--run 成功时自动复制），末尾补“采纳”一节：逐条写采纳与否及理由；改口径类意见先回原文核对统计量、分母与限定语",
            issue.rel()
        ),
        _ => format!(
            "-- 逐条核实报告意见后，结论记入 {}/sources/fact-check.md 的“{}”节",
            issue.rel(),
            mode.heading()
        ),
    }
}

/// Copy a finished 读者稿检查 report into the issue, never over an existing
/// one (a second round is saved by hand under its own heading).
fn save_style_report(issue: &Issue, report: &Path) -> Result<String, String> {
    let target = issue.sources().join("style-review.md");
    let text = fs::read_to_string(report).map_err(|e| format!("{}: {e}", report.display()))?;
    let body = format!(
        "# {} 期读者稿检查\n\n{}\n\n## 采纳\n\n",
        issue.mmdd,
        text.trim()
    );
    write_new(&target, &body).map(|written| {
        if written {
            format!("-- 已写入 {}，请补“采纳”一节", target.display())
        } else {
            format!(
                "-- {} 已存在，未覆盖；新报告在 {}",
                target.display(),
                report.display()
            )
        }
    })
}

/// Create `path` with `body` only if it does not exist yet (atomic with
/// respect to a concurrent writer); `Ok(false)` when it already existed.
fn write_new(path: &Path, body: &str) -> Result<bool, String> {
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut f) => {
            f.write_all(body.as_bytes())
                .map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// In brief mode the parent sees a receipt; the backend transcript and the
/// unabridged report remain separately available on disk.
fn run_and_report(inv: &Invocation, report: &Path, brief: bool) -> Result<ExitCode, String> {
    let who = inv.backend.label();
    if !brief {
        println!("-- 开始运行（同步等待；{who} 通常需要数分钟）");
    }
    let started = Instant::now();
    let program = inv.host.program();
    let mut cmd = Command::new(program);
    if matches!(inv.host, Host::Wsl { .. }) {
        cmd.env("MSYS_NO_PATHCONV", "1");
    }
    if brief {
        let trace = report.with_extension("log");
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let log = options
            .open(&trace)
            .map_err(|e| format!("{}: {e}", trace.display()))?;
        let stderr = log
            .try_clone()
            .map_err(|e| format!("{}: {e}", trace.display()))?;
        cmd.stdout(log).stderr(stderr);
        println!("运行日志：{}", trace.display());
    }
    let status = cmd
        .args(inv.argv())
        .stdin(Stdio::null())
        .status()
        .map_err(|e| format!("无法运行 {program}：{e}"))?;
    let code = status.code().unwrap_or(-1);
    println!(
        "-- 退出码 {code}{}，用时 {}，报告 {}",
        if code == 124 { "（超时）" } else { "" },
        format_elapsed(started.elapsed().as_secs()),
        report.display(),
    );

    let text = fs::read(report)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    if text.trim().is_empty() {
        println!("报告不存在或为空：{who} 不可用或未完成，没有做成独立复核");
        return Ok(ExitCode::FAILURE);
    }
    if brief {
        println!("报告 {} 字节，请打开全文逐条核实。", text.len());
    } else {
        let total = text.lines().count();
        for line in text.lines().take(REPORT_PREVIEW_LINES) {
            println!("{line}");
        }
        if total > REPORT_PREVIEW_LINES {
            println!("…（共 {total} 行，其余见报告文件）");
        }
    }
    Ok(if code == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn format_elapsed(secs: u64) -> String {
    if secs >= 60 {
        format!("{} 分 {} 秒", secs / 60, secs % 60)
    } else {
        format!("{secs} 秒")
    }
}

fn timeout_secs(effort: &str) -> u32 {
    if effort == "medium" {
        MEDIUM_TIMEOUT_SECS
    } else {
        0
    }
}

// ---- prompts ----------------------------------------------------------

fn plan_visual(config: &Config, issue: &Issue, all_images: bool) -> Result<Review, String> {
    let images = issue.images();
    let mut spec = card::load_spec(&images)?.ok_or_else(|| {
        format!(
            "{} 不存在，没有可复核的卡片",
            images.join(card::SPEC_FILE).display()
        )
    })?;
    if all_images {
        spec.layout.slim_review = false;
    }
    let left_out = if spec.layout.slim_review {
        let n = (spec.items().iter())
            .filter(|(_, j)| is_text_card(j))
            .count();
        format!("；{n} 张文字卡未附，只核 images/cards.toml 里的文字（--all-images 全部附上）")
    } else {
        String::new()
    };
    let (attachments, warnings) = attachments(&spec, |rel| issue.dir.join(rel).is_file());
    if attachments.is_empty() {
        return Err(format!(
            "{} 下一张要复核的图都不存在（图片不入库：先从 OpenList 取回，或在有图片的工作树里运行）",
            images.display()
        ));
    }
    let mut warnings = warnings;
    if !warnings.is_empty() && issue.sources().join(offsite::MANIFEST).is_file() {
        warnings.push("缺的图片若登记在 sources/offsite.tsv，可从 OpenList 同一路径取回".into());
    }
    let editorial = read_lf(&issue.root.join("EDITORIAL.md"))?;
    let prompt = visual_prompt(config, &issue.rel(), &attachments, &editorial)?;
    Ok(Review {
        prompt,
        scope: format!("附图：{} 张{left_out}", attachments.len()),
        images: attachments.into_iter().map(|a| a.file).collect(),
        cwd: issue.dir.clone(),
        search: false,
        warnings,
    })
}

fn plan_reverse(config: &Config, issue: &Issue, full: bool) -> Result<Review, String> {
    let files = text_files(issue)?;
    if files.is_empty() {
        return Err(format!("{} 下没有可审的文本文件", issue.dir.display()));
    }
    let mut warnings = Vec::new();
    for required in [
        format!("doc_{}_publish.txt", issue.mmdd),
        "sources/fact-check.md".to_string(),
    ] {
        if !files.contains(&required) {
            warnings.push(format!("{required} 不存在，复核者会找不到它"));
        }
    }
    let (listed, scope) = if full {
        (files.clone(), Scope::Full)
    } else {
        // A missing fact list was warned about above; the focused set then
        // holds only the core files.
        let fact_check = read_lf(&issue.dir.join("sources/fact-check.md")).unwrap_or_default();
        let focus = focus_files(&files, &issue.mmdd, &fact_check);
        let rest = files.len() - focus.len();
        (focus, Scope::Focused { rest })
    };
    let prompt = reverse_prompt(config, &issue.rel(), &issue.mmdd, &listed, scope)?;
    let scope_line = match scope {
        Scope::Full => format!(
            "审查范围：全部 {} 个文本文件（--full），不带图片",
            listed.len()
        ),
        Scope::Focused { rest } => format!(
            "审查范围：重点 {} 个文本文件（正文、卡片、清单、README 及清单点名的存档），另 {rest} 个只按需 grep；不带图片；--full 改为全量",
            listed.len()
        ),
    };
    Ok(Review {
        prompt,
        scope: scope_line,
        images: Vec::new(),
        cwd: issue.root.clone(),
        search: true,
        warnings,
    })
}

fn plan_style(config: &Config, issue: &Issue) -> Result<Review, String> {
    let publish = read_lf(&issue.publish_txt())?;
    let titles_path = issue.sources().join("titles.md");
    let titles = title_candidates(&read_lf(&titles_path)?);
    if titles.is_empty() {
        return Err(format!(
            "{} 里找不到标题候选表（`| 序号 | 候选标题 | … |`）",
            titles_path.display()
        ));
    }
    let prompt = style_prompt(config, &titles, &publish)?;
    // An empty working directory: the lay reader gets no repo and no tools.
    let cwd = config
        .scratch("review")
        .join(&issue.mmdd)
        .join("style-empty");
    fs::create_dir_all(&cwd).map_err(|e| format!("{}: {e}", cwd.display()))?;
    Ok(Review {
        prompt,
        scope: format!(
            "标题候选 {} 个，正文 {} 字符，不带工具与仓库",
            titles.len(),
            publish.chars().count()
        ),
        images: Vec::new(),
        cwd,
        search: false,
        warnings: Vec::new(),
    })
}

/// Candidate titles from the `sources/titles.md` table: rows whose first
/// cell is a number; the second cell is the title (bold marks dropped).
fn title_candidates(md: &str) -> Vec<String> {
    md.lines()
        .filter_map(|l| {
            let cells: Vec<&str> = l
                .trim()
                .strip_prefix('|')?
                .split('|')
                .map(str::trim)
                .collect();
            let (n, t) = (cells.first()?, cells.get(1)?);
            (!n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && !t.is_empty())
                .then(|| t.replace("**", ""))
        })
        .collect()
}

/// The lay-reader prompt: template body (between the `---` lines) with the
/// titles and the publish text minus its title line.
fn style_prompt(config: &Config, titles: &[String], publish: &str) -> Result<String, String> {
    let body = template_body(&config.template(STYLE_TEMPLATE)?)?;
    let body = body
        .strip_suffix("---")
        .unwrap_or(&body)
        .trim_end()
        .to_string();
    for p in ["{标题候选}", "{正文}"] {
        if !body.contains(p) {
            return Err(format!("读者稿检查模板缺少占位符 {p}"));
        }
    }
    check_filled(&body.replace("{标题候选}", "").replace("{正文}", ""))?;
    let text = publish.split_once('\n').map_or("", |(_, rest)| rest).trim();
    // One pass over the template: inserted text is never searched again.
    let titles = titles.join("\n");
    let mut out = String::new();
    let mut rest = body.as_str();
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        if let Some(t) = tail.strip_prefix("{标题候选}") {
            out.push_str(&titles);
            rest = t;
        } else if let Some(t) = tail.strip_prefix("{正文}") {
            out.push_str(text);
            rest = t;
        } else {
            out.push('{');
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    Ok(format!("{out}\n"))
}

/// The part of a template after its first `---` line; above it is the
/// human-facing note on how the template is used.
fn template_body(template: &str) -> Result<String, String> {
    let text = template.replace("\r\n", "\n");
    let mut lines = text.split_inclusive('\n');
    let mut found = false;
    for l in lines.by_ref() {
        if l.trim_end() == "---" {
            found = true;
            break;
        }
    }
    if !found {
        return Err("提示词模板里找不到 --- 分隔线".into());
    }
    Ok(lines.collect::<String>().trim().to_string())
}

/// Placeholders the templates may use; a leftover after filling means the
/// template grew a placeholder this code does not know.
const PLACEHOLDERS: [&str; 5] = [
    "{期次目录}",
    "{附图清单",
    "{MMDD}",
    "{文件清单}",
    "{范围说明}",
];

fn check_filled(body: &str) -> Result<(), String> {
    if let Some(p) = PLACEHOLDERS.iter().find(|p| body.contains(*p)) {
        return Err(format!("提示词里还剩占位符 {p}"));
    }
    // The templates use braces for placeholders only, so any brace left after
    // filling is a placeholder this code does not know.
    match body.find('{') {
        Some(i) => Err(format!(
            "提示词里还剩占位符 {}…",
            body[i..].chars().take(12).collect::<String>()
        )),
        None => Ok(()),
    }
}

/// Fill `{期次目录}` and the whole `{附图清单…}` placeholder (its text after
/// the name is an example the template shows to humans), then append the
/// EDITORIAL.md sections the reviewer judges by.
fn visual_prompt(
    config: &Config,
    issue_rel: &str,
    attachments: &[Attachment],
    editorial: &str,
) -> Result<String, String> {
    let body = template_body(&config.template(VISUAL_TEMPLATE)?)?.replace("{期次目录}", issue_rel);
    let start = body
        .find("{附图清单")
        .ok_or("视觉复核模板缺少 {附图清单…} 占位符")?;
    let end = body[start..]
        .find('}')
        .map(|i| start + i + 1)
        .ok_or("视觉复核模板的 {附图清单…} 缺少右花括号")?;
    let body = format!(
        "{}{}{}",
        &body[..start],
        attachment_list(attachments),
        &body[end..]
    );
    check_filled(&body)?;

    let mut out = body;
    out.push_str("\n\n---\n\n以下是 EDITORIAL.md 中与卡片有关的两节原文（规则依据）：\n");
    for title in &config.review().visual_sections {
        let sec = section(editorial, title)
            .ok_or_else(|| format!("EDITORIAL.md 里找不到“## {title}”一节"))?;
        let _ = write!(out, "\n{sec}\n");
    }
    Ok(out)
}

fn reverse_prompt(
    config: &Config,
    issue_rel: &str,
    mmdd: &str,
    files: &[String],
    scope: Scope,
) -> Result<String, String> {
    let list: String = files.iter().map(|f| format!("- {f}\n")).collect();
    let body = template_body(&config.template(REVERSE_TEMPLATE)?)?
        .replace("{范围说明}", &scope_note(issue_rel, scope))
        .replace("{期次目录}", issue_rel)
        .replace("{MMDD}", mmdd)
        .replace("{文件清单}", list.trim_end());
    check_filled(&body)?;
    Ok(format!("{body}\n"))
}

/// The paragraph that introduces the file list in the reverse prompt. The
/// focused one overrides the template's broader "审查对象" list on purpose.
fn scope_note(issue_rel: &str, scope: Scope) -> String {
    match scope {
        Scope::Full => {
            format!("本期入库的文本文件（路径相对 `{issue_rel}`），全部在审查范围内：")
        }
        Scope::Focused { rest } => format!(
            "审查范围（本段优先于上文“审查对象”）：只读下列文件——发布正文、`images/cards.toml`、`sources/fact-check.md`、两份 README，以及事实清单各行“一手来源”列点名的 `sources/` 存档。核对引文时在点名的文件里 grep 原句定点查找，不要通读；某行没有点名存档，或点名存档里找不到原句时，再在 `sources/` 下 grep 该原句，仍找不到就按“要核的”第 2 条记为问题。`sources/` 下另有 {rest} 个入库文本文件（取证记录 `evidence*.md`、旧期次的 `capture-log*.md` 与其他存档）未列出，只在上述情形下 grep。来不及核的行写进报告的“未覆盖”。\n\n下列路径相对 `{issue_rel}`："
        ),
    }
}

/// Files the focused reverse review reads: the published text, the card
/// text, the fact list, the two READMEs, and every `sources/` file whose
/// name the fact list mentions. Order follows `files`.
fn focus_files(files: &[String], mmdd: &str, fact_check: &str) -> Vec<String> {
    let core = [
        format!("doc_{mmdd}_publish.txt"),
        "images/cards.toml".to_string(),
        "images/README.md".to_string(),
        "sources/README.md".to_string(),
        "sources/fact-check.md".to_string(),
    ];
    files
        .iter()
        .filter(|f| {
            core.contains(f)
                || f.strip_prefix("sources/")
                    .is_some_and(|rest| names_file(fact_check, rest))
        })
        .cloned()
        .collect()
}

/// Whether `text` mentions the file `name` as a whole token: the characters
/// around it cannot extend a file name (`a.txt` does not match `ba.txt` or
/// `a.txt.bak`, but does match `a.txt。`, `sources/a.txt` and a
/// sentence-final `a.txt.`).
fn names_file(text: &str, name: &str) -> bool {
    if name.is_empty() {
        return false;
    }
    let name_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    text.match_indices(name).any(|(i, _)| {
        let extends_before = text[..i].chars().next_back().is_some_and(name_char);
        let mut after = text[i + name.len()..].chars();
        let extends_after = match after.next() {
            // A dot only extends the name when more name follows it.
            Some('.') => after.next().is_some_and(|c| c.is_ascii_alphanumeric()),
            Some(c) => name_char(c),
            None => false,
        };
        !extends_before && !extends_after
    })
}

fn attachment_list(attachments: &[Attachment]) -> String {
    attachments
        .iter()
        .map(|a| format!("{}（{}）", a.file, a.label))
        .collect::<Vec<_>>()
        .join("；")
}

/// The `## <title>` section of a markdown document, heading included, up to
/// the next `## ` heading. A heading may carry a date note after the title
/// (`## 速览（2026-10-04 起）`).
pub(crate) fn section(doc: &str, title: &str) -> Option<String> {
    // CRLF would leave a stray `\r` on every line; `lines()` strips it.
    let mut out: Vec<&str> = Vec::new();
    let mut inside = false;
    for line in doc.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            if inside {
                break;
            }
            let name = h.split('（').next().unwrap_or(h).trim();
            if name == title {
                inside = true;
            }
        }
        if inside {
            out.push(line);
        }
    }
    (!out.is_empty()).then(|| out.join("\n").trim_end().to_string())
}

fn read_lf(path: &Path) -> Result<String, String> {
    fs::read_to_string(path)
        .map(|t| t.replace("\r\n", "\n"))
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// Images the visual reviewer should see, in review order. 1029 on: the
/// contents of `images/publish/` in upload order, each annotated screenshot
/// followed by its `images/<name>-raw.png` base. Before: 省流卡, 速览图, each
/// main post's 事件卡 then 吠点卡, covers, then each annotated screenshot
/// followed by its `-raw` base (the reviewer compares the two to confirm no
/// source pixel was altered).
/// `exists` answers for issue-relative paths. Missing images are reported,
/// not silently dropped: a review that skipped one is not a full review.
fn attachments(spec: &Spec, exists: impl Fn(&str) -> bool) -> (Vec<Attachment>, Vec<String>) {
    if spec.publish {
        return publish_attachments(spec, exists);
    }
    let outputs = spec.outputs();
    let (mut out, mut warns) = (Vec::new(), Vec::new());
    // Attaches `images/<name>` if it exists; says whether it did.
    let mut add = |name: &str, label: &'static str| {
        let file = format!("images/{name}");
        let found = exists(&file);
        if found {
            out.push(Attachment { file, label });
        }
        found
    };
    let missing = |name: &str| format!("images/{name} 不存在，未附（复核不完整）");
    if outputs.iter().any(|o| o == card::TLDR_OUT) && !add(card::TLDR_OUT, "省流卡") {
        warns.push(missing(card::TLDR_OUT));
    }
    if outputs.iter().any(|o| o == card::ROUNDUP_OUT) && !add(card::ROUNDUP_OUT, "速览聚合图")
    {
        warns.push(missing(card::ROUNDUP_OUT));
    }
    // Per main post: 事件卡 first, then 吠点卡, as they are uploaded.
    let (mut events, mut barks) = (
        spec.event_outputs().into_iter(),
        spec.bark_outputs().into_iter(),
    );
    loop {
        let (e, b) = (events.next(), barks.next());
        if e.is_none() && b.is_none() {
            break;
        }
        for (name, label) in [(e, "事件卡"), (b, "吠点卡")] {
            if let Some(name) = name
                && !add(&name, label)
            {
                warns.push(missing(&name));
            }
        }
    }
    // A 速览专帖 renders its covers (so they are required); a main post's
    // covers are generated images that exist only once picked.
    let template_covers = spec.kind == Kind::Roundup;
    let (cover, wide) = if template_covers {
        ("模板封面", "模板封面（宽）")
    } else {
        ("封面", "宽封面")
    };
    let covers = [(card::COVER_OUT, cover), (card::COVER_WIDE_OUT, wide)];
    let covers = if spec.layout.cover == crate::config::Cover::None {
        &covers[..0]
    } else if spec.single_cover {
        &covers[..1]
    } else {
        &covers[..]
    };
    for &(name, label) in covers {
        if !add(name, label) && template_covers {
            warns.push(missing(name));
        }
    }
    for a in &spec.annot {
        if !add(&a.out, "批注图") {
            warns.push(missing(&a.out));
            continue;
        }
        let raw = format!("{}-raw.png", a.out.strip_suffix(".png").unwrap_or(&a.out));
        if !add(&raw, "该批注图的原始底图") {
            warns.push(format!(
                "images/{raw} 不存在：复核者无法核对 {} 有没有改动原文像素",
                a.out
            ));
        }
    }
    (out, warns)
}

/// The 1029-on version of [`attachments`]: `images/publish/` in upload order.
/// A 速览专帖 renders its covers (so they are required); a main post's covers
/// are generated images that exist only once picked. With `slim_review` the
/// text cards are left out, present or not: `barking card` draws them from
/// cards.toml and refuses an overflow, `barking lint` compares that text with
/// the publish text, and the reviewer reads cards.toml itself.
fn publish_attachments(
    spec: &Spec,
    exists: impl Fn(&str) -> bool,
) -> (Vec<Attachment>, Vec<String>) {
    let (mut out, mut warns) = (Vec::new(), Vec::new());
    // One page per news item: the labels such a repository's template uses.
    let (roundup, annot) = match spec.layout.annot_post {
        AnnotPost::Roundup => ("速览", "新闻页"),
        AnnotPost::Main => ("速览聚合图", "批注图"),
    };
    for (name, job) in spec.items() {
        if spec.layout.slim_review && is_text_card(&job) {
            continue;
        }
        let file = format!("images/{name}");
        let (label, required) = match job {
            Job::Picked if name.ends_with(card::COVER_WIDE_OUT) => ("宽封面", false),
            // 1218 on the cover is much of what this review looks at.
            Job::Picked => ("封面", spec.layout.slim_review),
            Job::Cover((w, _)) if w > 1500 => ("模板封面（宽）", true),
            Job::Cover(_) => ("模板封面", true),
            Job::Tldr => ("省流卡", true),
            Job::Roundup => (roundup, true),
            Job::Event(_) => ("事件卡", true),
            Job::Bark(_) => ("吠点卡", true),
            Job::Annot(_) => (annot, true),
        };
        if !exists(&file) {
            if required {
                warns.push(format!("{file} 不存在，未附（复核不完整）"));
            }
            continue;
        }
        out.push(Attachment { file, label });
        if let Job::Annot(a) = job
            && let Some(raw) = spec.raw_file(a)
        {
            let raw_file = format!("images/{raw}");
            if exists(&raw_file) {
                out.push(Attachment {
                    file: raw_file,
                    label: "该批注图的原始底图",
                });
            } else {
                warns.push(format!(
                    "{raw_file} 不存在：复核者无法核对 {name} 有没有改动原文像素"
                ));
            }
        }
    }
    (out, warns)
}

/// A card drawn from cards.toml alone, with no picture in it.
fn is_text_card(job: &Job) -> bool {
    matches!(job, Job::Tldr | Job::Roundup | Job::Event(_) | Job::Bark(_))
}

/// Tracked and not-yet-committed text files of the issue, relative to its
/// directory. Review happens before the commit, so untracked files count;
/// gitignored images, PDFs and page archives do not (they are offsite).
fn text_files(issue: &Issue) -> Result<Vec<String>, String> {
    let prefix = format!("{}/", issue.rel());
    let mut files: Vec<String> = offsite::git_ls_files(
        &issue.root,
        &["--cached", "--others", "--exclude-standard"],
        &prefix,
    )?
    .into_iter()
    .filter_map(|p| p.strip_prefix(&prefix).map(str::to_string))
    .filter(|rel| is_text_file(rel) && issue.dir.join(rel).is_file())
    .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

fn is_text_file(rel: &str) -> bool {
    Path::new(rel)
        .extension()
        .and_then(|e| e.to_str())
        .is_none_or(|e| !BINARY_EXTS.contains(&e.to_ascii_lowercase().as_str()))
}

// ---- prompt and report files ------------------------------------------

/// Upper bound on serials tried, so a directory that refuses every create
/// in some unforeseen way ends in an error rather than a spin.
const MAX_SERIAL: u32 = 10_000;

/// Write `prompt` to the prompt file of the smallest serial `n >= 1` whose
/// prompt and report both do not exist yet, and return `(prompt, report)`
/// paths of that serial. The report is the output of a run that may take an
/// hour, so it is never overwritten; a prompt claims its serial too, because
/// its run may still be in flight and about to write that report.
///
/// The prompt is created with `create_new`, which fails if the file exists:
/// two runs started together cannot both take the same serial, the loser
/// moves on to the next one.
fn claim_serial(dir: &Path, mode: Mode, prompt: &str) -> Result<(PathBuf, PathBuf), String> {
    for n in 1..=MAX_SERIAL {
        let (p, r) = artifact_names(mode, n);
        let (p, r) = (dir.join(p), dir.join(r));
        if r.exists() || r.with_extension("log").exists() {
            continue;
        }
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&p) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", p.display())),
        };
        file.write_all(prompt.as_bytes())
            .map_err(|e| format!("{}: {e}", p.display()))?;
        return Ok((p, r));
    }
    Err(format!(
        "{} 下 {} 的编号 1..={MAX_SERIAL} 都已占用，先清理旧的提示词与报告",
        dir.display(),
        mode.name()
    ))
}

/// `(prompt, report)` file names; serial 1 carries no suffix.
fn artifact_names(mode: Mode, serial: u32) -> (String, String) {
    let m = mode.name();
    if serial <= 1 {
        (format!("{m}-prompt.md"), format!("{m}-report.md"))
    } else {
        (
            format!("{m}-prompt-{serial}.md"),
            format!("{m}-report-{serial}.md"),
        )
    }
}

// ---- Reviewer command -------------------------------------------------

/// Where the reviewer runs. On Windows, Codex goes through WSL since its
/// Windows-native sandbox is unreliable (docs/workflow/harness.md); Linux,
/// macOS, and Claude CLI run directly via `bash`.
enum Host {
    Wsl { distro: String },
    Native,
}

impl Host {
    fn program(&self) -> &'static str {
        match self {
            Host::Wsl { .. } => "wsl",
            Host::Native => "bash",
        }
    }

    /// The shell the printed line is meant for.
    fn shell(&self) -> &'static str {
        match self {
            Host::Wsl { .. } => "Git Bash",
            Host::Native => "bash",
        }
    }

    /// `path` as the reviewer will see it: a WSL path, or the absolute local path.
    fn path(&self, path: &Path) -> Result<String, String> {
        match self {
            Host::Wsl { distro } => wslpath(distro, path),
            Host::Native => std::path::absolute(path)
                .map_err(|e| format!("{}: {e}", path.display()))?
                .to_str()
                .map(str::to_string)
                .ok_or_else(|| format!("{}: 路径不是 UTF-8", path.display())),
        }
    }
}

/// Reviewer backend specifics; both share the same positional argument slots
/// (`$0`..`$5`) so paths with spaces or quotes never enter the script string.
enum Backend {
    Codex {
        model: String,
        /// Relative to `cwd`.
        images: Vec<String>,
        /// Web search for external facts; a top-level `codex` flag.
        search: bool,
    },
    Claude {
        model: String,
        tools: &'static str,
    },
}

impl Backend {
    fn label(&self) -> &'static str {
        match self {
            Backend::Codex { .. } => "Codex",
            Backend::Claude { .. } => "Claude",
        }
    }

    fn model(&self) -> &str {
        match self {
            Backend::Codex { model, .. } | Backend::Claude { model, .. } => model,
        }
    }
}

/// Everything the `bash -c` line needs; paths are already in the host's form.
/// They travel as positional arguments (`$0`…`$5`), never spliced into the
/// script, so spaces and quotes in them cannot break the command.
struct Invocation {
    host: Host,
    binary: String,
    /// `timeout` on Linux/WSL or `gtimeout` on macOS (Homebrew coreutils);
    /// `None` when neither is installed natively.
    timeout_bin: Option<String>,
    cwd: String,
    report: String,
    prompt: String,
    effort: String,
    secs: u32,
    backend: Backend,
}

impl Invocation {
    /// The bash script. When `timeout_bin` is present, `exec <bin> "$5"` wraps
    /// the CLI (`0` means no limit); when absent (e.g. macOS without
    /// coreutils), the CLI runs directly without a timeout wrapper.
    fn script(&self) -> String {
        let mut s = match &self.timeout_bin {
            Some(t) => format!(r#"cd "$1" && exec {t} "$5" "$0" "#),
            None => String::from(r#"cd "$1" && exec "$0" "#),
        };
        match &self.backend {
            Backend::Codex {
                model,
                images,
                search,
            } => {
                if *search {
                    s.push_str("--search ");
                }
                let _ = write!(
                    s,
                    r#"exec -m {model} -c "model_reasoning_effort=\"$4\"" -s read-only --skip-git-repo-check --ephemeral -C "$1" -o "$2" "#
                );
                for img in images {
                    let _ = write!(s, "--image={img} ");
                }
                s.push_str(r#"- < "$3""#);
            }
            Backend::Claude { model, tools } => {
                let _ = write!(
                    s,
                    r#"-p --model {model} --effort "$4" --tools "{tools}" --allowedTools "{tools}" --strict-mcp-config --no-session-persistence < "$3" > "$2""#
                );
            }
        }
        s
    }

    /// Arguments after `Host::program`.
    fn argv(&self) -> Vec<String> {
        let mut argv: Vec<String> = match &self.host {
            Host::Wsl { distro } => ["-d", distro, "-e", "bash", "-lc"]
                .map(str::to_string)
                .to_vec(),
            Host::Native => vec!["-c".to_string()],
        };
        argv.extend([
            self.script(),
            self.binary.clone(),
            self.cwd.clone(),
            self.report.clone(),
            self.prompt.clone(),
            self.effort.clone(),
            self.secs.to_string(),
        ]);
        argv
    }

    /// The same command as one line for the host's shell. On Windows
    /// `MSYS_NO_PATHCONV` keeps Git Bash from rewriting the `/mnt/…`
    /// arguments.
    fn display(&self) -> String {
        let args: Vec<String> = self.argv().iter().map(|a| sh_quote(a)).collect();
        let lead = match self.host {
            Host::Wsl { .. } => "MSYS_NO_PATHCONV=1 wsl",
            Host::Native => "bash",
        };
        format!("{lead} {}", args.join(" "))
    }
}

/// Find a GNU-compatible timeout command on `PATH` (`timeout`, or `gtimeout`
/// installed via Homebrew coreutils on macOS).
fn find_timeout() -> Option<String> {
    let path = std::env::var_os("PATH")?;
    let dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
    find_in_dirs(&dirs, &["timeout", "gtimeout"])
}

fn find_in_dirs(dirs: &[PathBuf], names: &[&str]) -> Option<String> {
    for &name in names {
        for dir in dirs {
            let candidate = dir.join(name);
            if is_executable_file(&candidate) {
                return Some(name.to_string());
            }
            if cfg!(windows) {
                let exe = dir.join(format!("{name}.exe"));
                if exe.is_file() {
                    return Some(name.to_string());
                }
            }
        }
    }
    None
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

/// Characters that need no quoting in a POSIX shell word.
fn plain_word(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_./:@%+=,-".contains(&b))
}

/// A model name from the machine layers. A rejected one is named by key and
/// layer only.
fn model_name(config: &Config, key: &str, default: &str) -> Result<String, String> {
    match config.lookup(key) {
        None => Ok(default.into()),
        Some((model, _)) if safe_arg(&model) => Ok(model),
        Some((_, layer)) => Err(format!("{key}（来自{}）含非法字符", layer.label())),
    }
}

/// Argument that may sit unquoted inside the generated script.
fn safe_arg(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._/-".contains(&b))
}

fn sh_quote(s: &str) -> String {
    if plain_word(s) {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', r"'\''"))
    }
}

/// `wsl -d <distro> -e wslpath -a <path>`. The Windows form (`E:\…`) must be
/// passed: Git Bash forms (`/e/…`, `/mnt/…`) do not convert.
fn wslpath(distro: &str, path: &Path) -> Result<String, String> {
    let win = path
        .to_str()
        .ok_or_else(|| format!("{}: 路径不是 UTF-8", path.display()))?;
    let win = win.trim_start_matches(r"\\?\");
    let out = Command::new("wsl")
        .env("MSYS_NO_PATHCONV", "1")
        .args(["-d", distro, "-e", "wslpath", "-a", win])
        .output()
        .map_err(|e| format!("无法运行 wsl：{e}"))?;
    let text = |b: &[u8]| {
        String::from_utf8_lossy(b)
            .replace('\0', "")
            .trim()
            .to_string()
    };
    let linux = text(&out.stdout);
    if !out.status.success() || linux.is_empty() {
        return Err(format!(
            "wslpath 转换 {win} 失败（发行版 {distro}，可用环境变量 BARKING_WSL_DISTRO 指定）：{}",
            text(&out.stderr)
        ));
    }
    Ok(linux)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(toml_text: &str) -> Spec {
        toml::from_str(toml_text).unwrap()
    }

    fn main_spec() -> Spec {
        spec(
            r#"
date = "10月9日"
[[tldr]]
tag = "A"
fact = "a"
[[roundup]]
tag = "A"
main = true
text = "a"
[[event]]
tag = "A"
paras = ["e"]
[[bark]]
tag = "A"
points = ["b"]
[[annot]]
out = "41-x.png"
title = "t"
source = "s"
[[annot.note]]
quote = "q"
gloss = "g"
[[annot]]
out = "42-y.png"
title = "t"
source = "s"
[[annot.note]]
quote = "q"
gloss = "g"
"#,
        )
    }

    fn present(files: &[&str]) -> impl Fn(&str) -> bool {
        let set: Vec<String> = files.iter().map(|s| s.to_string()).collect();
        move |rel| set.iter().any(|f| f == rel)
    }

    fn files(att: &[Attachment]) -> Vec<&str> {
        att.iter().map(|a| a.file.as_str()).collect()
    }

    #[test]
    fn a_rejected_model_or_executor_is_not_echoed() {
        let root = std::env::temp_dir().join(format!("barking-model-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(
            root.join("barking.toml"),
            "[machine]\nBARKING_CODEX_MODEL = \"sk secret\"\n",
        )
        .unwrap();
        let config = crate::config::for_dir(&root).unwrap();
        // A real setting in the process environment outranks `[machine]`, so
        // the rejected file value is only reached without one.
        if std::env::var_os("BARKING_CODEX_MODEL").is_none_or(|v| v.is_empty()) {
            let err = model_name(&config, "BARKING_CODEX_MODEL", "d").unwrap_err();
            assert!(!err.contains("secret"), "{err}");
            assert!(err.starts_with("BARKING_CODEX_MODEL（来自"), "{err}");
        }
        assert!(!Family::parse("sk/secret").unwrap_err().contains("secret"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn args_need_exactly_one_mode_and_one_directory() {
        let a = |v: &[&str]| parse_args(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let ok = a(&["docs/2610/1009", "--visual"]).unwrap();
        assert_eq!(ok.selection, Selection::One(Mode::Visual));
        assert_eq!(ok.effort, "medium");
        assert!(!ok.run);
        let ok = a(&["--reverse", "d", "--effort", "max", "--run"]).unwrap();
        assert_eq!(
            (ok.selection, ok.effort.as_str(), ok.run),
            (Selection::One(Mode::Reverse), "max", true)
        );
        assert_eq!(
            a(&["d", "--visual", "--effort=high"]).unwrap().effort,
            "high"
        );
        assert!(a(&["d"]).is_err());
        assert!(a(&["d", "--visual", "--reverse"]).is_err());
        assert!(a(&["--visual"]).is_err());
        assert!(a(&["d", "e", "--visual"]).is_err());
        assert!(a(&["d", "--visual", "--effort", "low"]).is_err());
        assert!(a(&["d", "--visual", "--effort"]).is_err());
        assert!(a(&["d", "--visual", "--frobnicate"]).is_err());
        assert!(a(&["d", "--reverse", "--full"]).unwrap().full);
        assert!(!a(&["d", "--reverse"]).unwrap().full);
        assert!(a(&["d", "--visual", "--full"]).is_err());

        // --reviewer defaults to codex, accepts claude and print-only.
        assert_eq!(a(&["d", "--reverse"]).unwrap().reviewer, Reviewer::Codex);
        let cl = a(&["d", "--reverse", "--reviewer", "claude"]).unwrap();
        assert_eq!(
            (cl.reviewer, cl.effort.as_str()),
            (Reviewer::Claude, "high")
        );
        let cl_eq = a(&["d", "--visual", "--reviewer=claude", "--effort=medium"]).unwrap();
        assert_eq!(
            (cl_eq.reviewer, cl_eq.effort.as_str()),
            (Reviewer::Claude, "medium")
        );
        assert!(
            a(&[
                "d",
                "--reverse",
                "--reviewer",
                "claude",
                "--effort",
                "xhigh"
            ])
            .is_err()
        );
        let po = a(&["d", "--reverse", "--reviewer", "print-only"]).unwrap();
        assert_eq!(po.reviewer, Reviewer::PrintOnly);
        assert!(a(&["d", "--reverse", "--reviewer", "print-only", "--run"]).is_err());
        assert!(a(&["d", "--reverse", "--reviewer", "gemini"]).is_err());
        assert!(a(&["d", "--reverse", "--reviewer"]).is_err());

        // --style is a third mode; --executor names the executor family.
        assert_eq!(
            a(&["d", "--style"]).unwrap().selection,
            Selection::One(Mode::Style)
        );
        let draft = a(&["d", "--draft", "--full", "--run"]).unwrap();
        assert_eq!(draft.selection, Selection::Draft);
        assert!(draft.brief && draft.full);
        assert!(a(&["d", "--draft", "--style"]).is_err());
        assert!(a(&["d", "--style", "--brief"]).is_err());
        assert!(a(&["d", "--visual", "--run", "--brief"]).unwrap().brief);
        assert!(a(&["d", "--style", "--reverse"]).is_err());
        assert_eq!(
            a(&["d", "--style", "--executor", "Claude"])
                .unwrap()
                .executor,
            Some(Family::Claude)
        );
        assert_eq!(
            a(&["d", "--reverse", "--executor=openai"])
                .unwrap()
                .executor,
            Some(Family::Gpt)
        );
        assert_eq!(
            a(&["d", "--reverse", "--executor", "MiniMax"])
                .unwrap()
                .executor,
            Some(Family::MiniMax)
        );
        assert!(a(&["d", "--reverse", "--executor", "通义"]).is_err());
        // An empty value is not given: the environment or `.env` then decides.
        // A forgotten value must not turn the next option into a family.
        assert!(a(&["d", "--reverse", "--executor", "--brief", "--run"]).is_err());
        for empty in [
            &["d", "--reverse", "--executor="][..],
            &["d", "--reverse", "--executor", " "],
            &["d", "--reverse", "--effort=", "--reviewer="],
        ] {
            assert!(a(empty).unwrap().executor.is_none(), "{empty:?}");
        }
    }

    #[test]
    fn family_names_are_normalized_or_refused() {
        assert_eq!(Family::parse(" MiniMax "), Ok(Family::MiniMax));
        assert_eq!(Family::parse("minimax").unwrap().label(), "MiniMax");
        let qwen = Family::parse(" Qwen ").unwrap();
        assert_eq!(qwen, Family::Other("qwen".into()));
        assert_eq!(qwen.label(), "qwen");
        assert!(Family::parse(&"a".repeat(32)).is_ok());
        assert!(Family::parse("o7lab").is_ok());
        for bad in [
            "",
            "  ",
            "通义",
            "qwen 3",
            "qwen/3",
            "a.b",
            "--run",
            "-x",
            &"a".repeat(33),
        ] {
            assert!(Family::parse(bad).is_err(), "{bad:?}");
        }
        // A model name of a reviewer's own family must not pass as foreign.
        for alias in [
            "claude-opus",
            "opus",
            "gpt-6",
            "ChatGPT",
            "openai_codex",
            "Fable",
            "mythos-5",
            "o3",
            "o4-mini",
        ] {
            assert!(Family::parse(alias).is_err(), "{alias}");
        }
    }

    #[test]
    fn family_gate_blocks_same_family_and_undeclared_runs() {
        use Family::*;
        // Same family is refused even when only printing: the printed command
        // would be the same-family run.
        assert!(family_gate(Reviewer::Codex, Some(Gpt), false).is_err());
        assert!(family_gate(Reviewer::Claude, Some(Claude), true).is_err());
        assert!(family_gate(Reviewer::Codex, Some(Claude), true).is_ok());
        assert!(family_gate(Reviewer::Claude, Some(DeepSeek), true).is_ok());
        for reviewer in [Reviewer::Codex, Reviewer::Claude] {
            for other in [MiniMax, Other("qwen".into())] {
                assert!(family_gate(reviewer, Some(other), true).is_ok());
            }
        }
        assert!(family_gate(Reviewer::Codex, None, true).is_err());
        assert!(
            family_gate(Reviewer::Codex, None, false)
                .unwrap()
                .starts_with("warn")
        );
        assert!(family_gate(Reviewer::PrintOnly, Some(Gpt), false).is_ok());
    }

    #[test]
    fn style_prompt_has_titles_and_body_only() {
        let md = "# x\n\n| # | 候选标题 | 字数 |\n|---|---|---|\n| 1 | **甲标题** | 3 |\n| 2 | 乙标题 | 3 |\n";
        let t = title_candidates(md);
        assert_eq!(t, ["甲标题", "乙标题"]);
        let p = style_prompt(
            &crate::config::current().unwrap(),
            &t,
            "标题行\n正文第一段\n正文第二段\n",
        )
        .unwrap();
        assert!(p.contains("=== 标题候选 ===\n甲标题\n乙标题"));
        assert!(p.contains("正文第一段\n正文第二段"));
        assert!(!p.contains("标题行"));
        assert!(!p.contains("{正文}") && !p.trim_end().ends_with("---"));
        assert!(!p.contains("codex exec"));
        // Inserted text is not substituted again.
        let q = style_prompt(
            &crate::config::current().unwrap(),
            &["含{正文}的标题".to_string()],
            "t\nbody\n",
        )
        .unwrap();
        assert!(q.contains("含{正文}的标题") && q.matches("body").count() == 1);
    }

    #[test]
    fn write_new_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("barking-write-new-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("x.md");
        assert!(write_new(&p, "first").unwrap());
        assert!(!write_new(&p, "second").unwrap());
        assert_eq!(fs::read_to_string(&p).unwrap(), "first");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn focused_scope_keeps_core_and_cited_files() {
        let files: Vec<String> = [
            "doc_1018_publish.txt",
            "images/README.md",
            "images/cards.toml",
            "sources/README.md",
            "sources/a-pbf.txt",
            "sources/a-pbf.txt.bak",
            "sources/b-aa.txt",
            "sources/c-pdf.txt",
            "sources/capture-log-a.md",
            "sources/evidence-a.md",
            "sources/fact-check.md",
            "sources/xa-pbf.txt",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let fc = "| 事实 | L1 | ✅ | 公告（`a-pbf.txt`；`../images/01`） | 见 sources/b-aa.txt。另见 c-pdf.txt.\n";
        assert_eq!(
            focus_files(&files, "1018", fc),
            [
                "doc_1018_publish.txt",
                "images/README.md",
                "images/cards.toml",
                "sources/README.md",
                "sources/a-pbf.txt",
                "sources/b-aa.txt",
                "sources/c-pdf.txt",
                "sources/fact-check.md",
            ]
        );
        assert!(names_file("x a.txt。", "a.txt"));
        assert!(names_file("sources/a.txt", "a.txt"));
        assert!(!names_file("ba.txt", "a.txt"));
        assert!(!names_file("a.txt.bak", "a.txt"));
        assert!(!names_file("a.txts", "a.txt"));
        assert!(!names_file("anything", ""));
    }

    #[test]
    fn focused_prompt_says_what_to_skip() {
        let files = vec![
            "doc_1018_publish.txt".to_string(),
            "sources/fact-check.md".to_string(),
        ];
        let p = reverse_prompt(
            &crate::config::current().unwrap(),
            "docs/2610/1018",
            "1018",
            &files,
            Scope::Focused { rest: 7 },
        )
        .unwrap();
        assert!(p.contains("本段优先于上文“审查对象”"));
        assert!(p.contains("另有 7 个入库文本文件"));
        assert!(p.contains(
            "下列路径相对 `docs/2610/1018`：\n\n- doc_1018_publish.txt\n- sources/fact-check.md\n"
        ));
        assert!(!p.contains("全部在审查范围内"));
        assert!(!p.contains('{'), "{p}");
        let full = reverse_prompt(
            &crate::config::current().unwrap(),
            "docs/2610/1018",
            "1018",
            &files,
            Scope::Full,
        )
        .unwrap();
        assert!(full.contains(
            "本期入库的文本文件（路径相对 `docs/2610/1018`），全部在审查范围内：\n\n- doc_1018_publish.txt"
        ));
    }

    #[test]
    fn timeout_only_for_medium() {
        assert_eq!(timeout_secs("medium"), 1200);
        for e in ["high", "xhigh", "max"] {
            assert_eq!(timeout_secs(e), 0);
        }
    }

    #[test]
    fn template_body_starts_after_the_rule() {
        let body = template_body("# 标题\n说明\n\n---\n\n正文一\n正文二\n").unwrap();
        assert_eq!(body, "正文一\n正文二");
        assert!(template_body("没有分隔线").is_err());
        // The real templates split too, and keep their placeholders.
        assert!(
            template_body(
                &crate::config::current()
                    .unwrap()
                    .template(VISUAL_TEMPLATE)
                    .unwrap()
            )
            .unwrap()
            .contains("{期次目录}")
        );
        assert!(
            template_body(
                &crate::config::current()
                    .unwrap()
                    .template(REVERSE_TEMPLATE)
                    .unwrap()
            )
            .unwrap()
            .contains("{文件清单}")
        );
    }

    #[test]
    fn attachments_follow_review_order_with_raw_bases() {
        let all = [
            "images/00-tldr.png",
            "images/00-roundup.png",
            "images/00-event-1.png",
            "images/00-bark-1.png",
            "images/00-cover.png",
            "images/00-cover-wide.png",
            "images/41-x.png",
            "images/41-x-raw.png",
            "images/42-y.png",
            "images/42-y-raw.png",
        ];
        let (att, warns) = attachments(&main_spec(), present(&all));
        assert_eq!(files(&att), all);
        assert!(warns.is_empty(), "{warns:?}");
        assert_eq!(att[0].label, "省流卡");
        assert_eq!(att[1].label, "速览聚合图");
        assert_eq!(att[2].label, "事件卡");
        assert_eq!(att[3].label, "吠点卡");
        assert_eq!(att[4].label, "封面");
        assert_eq!(att[6].label, "批注图");
        assert_eq!(att[7].label, "该批注图的原始底图");
    }

    #[test]
    fn attachments_report_missing_images_but_skip_absent_covers() {
        // No covers (not required for a main post); the 事件卡, 吠点卡, 42's image
        // and 41's base are missing.
        let have = [
            "images/00-tldr.png",
            "images/00-roundup.png",
            "images/41-x.png",
        ];
        let (att, warns) = attachments(&main_spec(), present(&have));
        assert_eq!(files(&att), have);
        assert_eq!(warns.len(), 4, "{warns:?}");
        assert!(warns[0].contains("00-event-1.png"));
        assert!(warns[1].contains("00-bark-1.png"));
        assert!(warns[2].contains("41-x-raw.png"));
        assert!(warns[3].contains("42-y.png"));
        // Nothing is invented for an empty directory.
        let (att, warns) = attachments(&main_spec(), present(&[]));
        assert!(att.is_empty());
        assert_eq!(warns.len(), 6); // tldr, roundup, 事件卡, 吠点卡, two annotated images
    }

    /// `main_spec` in the 1029-on layout: the screenshots take `out` without
    /// number and `post`.
    fn publish_spec() -> Spec {
        let mut s = main_spec();
        s.publish = true;
        s.annot[0].out = "x".into();
        s.annot[1].out = "y".into();
        s.annot[0].post = Some(1);
        s.annot[1].post = Some(1);
        s
    }

    #[test]
    fn publish_attachments_follow_the_upload_order() {
        let s = publish_spec();
        // (Too few 速览 entries for a real issue; the screenshots are fine.)
        assert!(
            (s.structure_errors().iter()).all(|e| e.contains("速览共")),
            "{:?}",
            s.structure_errors()
        );
        let all = [
            "images/publish/00-cover.png",
            "images/publish/00-cover-wide.png",
            "images/publish/01-tldr.png",
            "images/publish/02-roundup.png",
            "images/publish/03-event-1.png",
            "images/publish/04-bark-1.png",
            "images/publish/05-x.png",
            "images/x-raw.png",
            "images/publish/06-y.png",
            "images/y-raw.png",
        ];
        let (att, warns) = attachments(&s, present(&all));
        assert!(warns.is_empty(), "{warns:?}");
        assert_eq!(files(&att), all);
        let labels: Vec<&str> = att.iter().map(|a| a.label).collect();
        assert_eq!(
            labels,
            [
                "封面",
                "宽封面",
                "省流卡",
                "速览聚合图",
                "事件卡",
                "吠点卡",
                "批注图",
                "该批注图的原始底图",
                "批注图",
                "该批注图的原始底图"
            ]
        );

        // Missing: not-yet-picked covers are fine; a card, a screenshot and a
        // base are reported, and a screenshot's base follows only its own.
        let have = [
            "images/publish/01-tldr.png",
            "images/publish/02-roundup.png",
            "images/publish/05-x.png",
            "images/publish/06-y.png",
            "images/y-raw.png",
        ];
        let (att, warns) = attachments(&s, present(&have));
        assert_eq!(files(&att), have);
        assert_eq!(warns.len(), 3, "{warns:?}");
        assert!(warns[0].contains("03-event-1.png"));
        assert!(warns[1].contains("04-bark-1.png"));
        assert!(warns[2].contains("x-raw.png") && warns[2].contains("05-x.png"));
        let (att, warns) = attachments(&s, present(&[]));
        assert!(att.is_empty());
        assert_eq!(warns.len(), 6);
    }

    #[test]
    fn slim_review_attaches_only_covers_and_screenshots() {
        // 1218 on: no 省流卡; 吠点卡, 事件卡, screenshots, then 速览聚合图.
        let mut s = publish_spec();
        s.tldr.clear();
        s.single_cover = true;
        s.layout = std::mem::take(&mut s.layout).dated(Some(card::BARK_FIRST_FROM));
        let uploaded = [
            "images/publish/00-cover.png",
            "images/publish/01-bark-1.png",
            "images/publish/02-event-1.png",
            "images/publish/03-x.png",
            "images/x-raw.png",
            "images/publish/04-y.png",
            "images/y-raw.png",
            "images/publish/05-roundup.png",
        ];
        let (att, warns) = attachments(&s, present(&uploaded));
        assert!(warns.is_empty(), "{warns:?}");
        assert_eq!(
            files(&att),
            [
                "images/publish/00-cover.png",
                "images/publish/03-x.png",
                "images/x-raw.png",
                "images/publish/04-y.png",
                "images/y-raw.png",
            ]
        );
        // A missing screenshot is still reported; a missing text card is
        // `barking lint`'s to report, since it was not going to be attached.
        let (_, warns) = attachments(&s, present(&uploaded[..1]));
        assert_eq!(warns.len(), 2, "{warns:?}");
        assert!(warns[0].contains("03-x.png") && warns[1].contains("04-y.png"));
        // So is a missing cover.
        let (_, warns) = attachments(&s, present(&uploaded[1..]));
        assert_eq!(warns.len(), 1, "{warns:?}");
        assert!(warns[0].contains("00-cover.png"));

        // `--all-images`: the whole upload set again.
        s.layout.slim_review = false;
        let (att, warns) = attachments(&s, present(&uploaded));
        assert!(warns.is_empty());
        assert_eq!(files(&att), uploaded);

        // A 速览专帖 keeps its template cover only.
        let mut solo = spec("kind = \"roundup\"\n[[roundup]]\ntag = \"A\"\ntext = \"a\"\n");
        solo.publish = true;
        solo.single_cover = true;
        solo.layout = std::mem::take(&mut solo.layout).dated(Some(card::BARK_FIRST_FROM));
        let both = [
            "images/publish/00-cover.png",
            "images/publish/01-roundup.png",
        ];
        let (att, warns) = attachments(&solo, present(&both));
        assert!(warns.is_empty());
        assert_eq!(files(&att), both[..1]);
    }

    #[test]
    fn all_images_belongs_to_the_visual_review() {
        let parse = |a: &[&str]| parse_args(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert!(
            parse(&["d", "--visual", "--all-images"])
                .unwrap()
                .all_images
        );
        assert!(!parse(&["d", "--visual"]).unwrap().all_images);
        assert!(parse(&["d", "--draft", "--all-images"]).is_err());
    }

    #[test]
    fn roundup_issue_requires_its_template_covers() {
        let s = spec(
            r#"
kind = "roundup"
date = "d"
[[roundup]]
tag = "A"
text = "a"
"#,
        );
        let (att, warns) = attachments(&s, present(&["images/00-roundup.png"]));
        assert_eq!(files(&att), ["images/00-roundup.png"]);
        assert_eq!(warns.len(), 2, "{warns:?}"); // both covers missing
        let all = [
            "images/00-cover.png",
            "images/00-cover-wide.png",
            "images/00-roundup.png",
        ];
        let (att, warns) = attachments(&s, present(&all));
        assert!(warns.is_empty());
        assert_eq!(att[1].label, "模板封面");
        assert_eq!(att[2].label, "模板封面（宽）");
        assert_eq!(att[0].label, "速览聚合图");
    }

    #[test]
    fn attachment_list_pairs_file_and_label() {
        let att = vec![
            Attachment {
                file: "images/00-tldr.png".into(),
                label: "省流卡",
            },
            Attachment {
                file: "images/41-x-raw.png".into(),
                label: "该批注图的原始底图",
            },
        ];
        assert_eq!(
            attachment_list(&att),
            "images/00-tldr.png（省流卡）；images/41-x-raw.png（该批注图的原始底图）"
        );
    }

    const EDITORIAL: &str = "# T\n\n## 封面\n封面规则\n\n## 省流卡与批注截图（2026-10-02 起）\n卡规则一\n\n- 条目\n\n## 速览（2026-10-04 起）\n速览规则\n\n## 事实分级\n分级\n";

    #[test]
    fn section_is_cut_at_the_next_heading() {
        assert_eq!(
            section(EDITORIAL, "速览").unwrap(),
            "## 速览（2026-10-04 起）\n速览规则"
        );
        assert_eq!(
            section(EDITORIAL, "省流卡与批注截图").unwrap(),
            "## 省流卡与批注截图（2026-10-02 起）\n卡规则一\n\n- 条目"
        );
        assert!(section(EDITORIAL, "不存在").is_none());
        // A title is matched whole, not as a prefix.
        assert!(section("## 速览专帖\nx\n", "速览").is_none());
    }

    #[test]
    fn visual_prompt_fills_every_placeholder() {
        let att = vec![
            Attachment {
                file: "images/00-tldr.png".into(),
                label: "省流卡",
            },
            Attachment {
                file: "images/41-x.png".into(),
                label: "批注图",
            },
        ];
        let p = visual_prompt(
            &crate::config::current().unwrap(),
            "docs/2610/1009",
            &att,
            EDITORIAL,
        )
        .unwrap();
        assert!(p.contains("`docs/2610/1009`"), "{p}");
        assert!(p.contains("images/00-tldr.png（省流卡）；images/41-x.png（批注图）"));
        // The human-facing example inside the placeholder is gone.
        assert!(!p.contains("images/01-x-raw.png"));
        for ph in PLACEHOLDERS {
            assert!(!p.contains(ph), "{ph} left in prompt");
        }
        // Rule sections are appended verbatim, in order.
        let at = |s: &str| p.find(s).unwrap();
        assert!(at("## 省流卡与批注截图") < at("## 速览"));
        assert!(p.contains("卡规则一"));
        assert!(!p.contains("事实分级"));
        // The reviewer's checklist survived the cut.
        assert!(p.contains("逐张") && p.contains("高亮"));
        // A document without the sections is an error, not a silent omission.
        assert!(
            visual_prompt(
                &crate::config::current().unwrap(),
                "docs/2610/1009",
                &att,
                "# T\n"
            )
            .is_err()
        );
    }

    #[test]
    fn reverse_prompt_fills_every_placeholder() {
        let files = vec![
            "doc_1009_publish.txt".to_string(),
            "images/cards.toml".to_string(),
            "sources/fact-check.md".to_string(),
        ];
        let p = reverse_prompt(
            &crate::config::current().unwrap(),
            "docs/2610/1009",
            "1009",
            &files,
            Scope::Full,
        )
        .unwrap();
        for ph in PLACEHOLDERS {
            assert!(!p.contains(ph), "{ph} left in prompt");
        }
        assert!(p.contains("`doc_1009_publish.txt`"));
        assert!(p.contains("本期目录是 `docs/2610/1009`"));
        assert!(
            p.contains("- doc_1009_publish.txt\n- images/cards.toml\n- sources/fact-check.md\n")
        );
        // The charter opens the prompt, word for word.
        assert!(p.starts_with("You are an independent adversarial reviewer. Assume the artifact is wrong until proven otherwise."));
        assert!(p.contains("PASS / no blocker"));
        assert!(p.ends_with('\n') && !p.ends_with("\n\n"));
        // No generic `{Xxx}` placeholder is left either.
        assert!(!p.contains('{'), "{p}");
        assert!(check_filled("好 {新占位符} 坏").is_err());
    }

    fn invocation(images: &[&str], search: bool, effort: &str) -> Invocation {
        Invocation {
            host: Host::Wsl {
                distro: "Debian".into(),
            },
            binary: "/home/deve/.bun/bin/codex".into(),
            timeout_bin: Some("timeout".into()),
            cwd: "/mnt/e/gitclone/AI-Barking/docs/2610/1009".into(),
            report: "/mnt/c/Users/QQ/AppData/Local/Temp/barking-review/1009/visual-report.md"
                .into(),
            prompt: "/mnt/c/Users/QQ/AppData/Local/Temp/barking-review/1009/visual-prompt.md"
                .into(),
            effort: effort.into(),
            secs: timeout_secs(effort),
            backend: Backend::Codex {
                model: DEFAULT_CODEX_MODEL.into(),
                images: images.iter().map(|s| s.to_string()).collect(),
                search,
            },
        }
    }

    #[test]
    fn visual_command_has_one_image_flag_per_file_and_no_search() {
        let inv = invocation(
            &["images/00-tldr.png", "images/41-x-raw.png"],
            false,
            "medium",
        );
        assert_eq!(
            inv.script(),
            r#"cd "$1" && exec timeout "$5" "$0" exec -m gpt-6.2-sol -c "model_reasoning_effort=\"$4\"" -s read-only --skip-git-repo-check --ephemeral -C "$1" -o "$2" --image=images/00-tldr.png --image=images/41-x-raw.png - < "$3""#
        );
        let argv = inv.argv();
        assert_eq!(&argv[..5], ["-d", "Debian", "-e", "bash", "-lc"]);
        assert_eq!(argv[5], inv.script());
        assert_eq!(argv[6], "/home/deve/.bun/bin/codex");
        assert_eq!(argv[7], "/mnt/e/gitclone/AI-Barking/docs/2610/1009");
        assert_eq!(&argv[10..], ["medium", "1200"]);
        assert_eq!(argv.len(), 12);
    }

    #[test]
    fn reverse_command_searches_and_attaches_nothing() {
        let inv = invocation(&[], true, "max");
        let script = inv.script();
        assert!(
            script.contains(r#""$0" --search exec -m gpt-6.2-sol"#),
            "{script}"
        );
        assert!(!script.contains("--image"));
        assert!(script.ends_with(r#"-o "$2" - < "$3""#), "{script}");
        assert_eq!(inv.argv().last().unwrap(), "0");
    }

    #[test]
    fn display_line_quotes_only_what_needs_it() {
        let inv = invocation(&["images/00-tldr.png"], false, "high");
        let line = inv.display();
        assert!(
            line.starts_with("MSYS_NO_PATHCONV=1 wsl -d Debian -e bash -lc '"),
            "{line}"
        );
        assert!(line.ends_with(
            "/home/deve/.bun/bin/codex /mnt/e/gitclone/AI-Barking/docs/2610/1009 /mnt/c/Users/QQ/AppData/Local/Temp/barking-review/1009/visual-report.md /mnt/c/Users/QQ/AppData/Local/Temp/barking-review/1009/visual-prompt.md high 0"
        ), "{line}");
        assert_eq!(sh_quote("a b"), "'a b'");
        assert_eq!(sh_quote("it's"), r"'it'\''s'");
        assert_eq!(sh_quote(""), "''");
        assert_eq!(sh_quote("/mnt/c/a-b_c.md"), "/mnt/c/a-b_c.md");
        // Paths with spaces travel as quoted positional arguments.
        let mut inv = invocation(&[], false, "medium");
        inv.cwd = "/mnt/e/my repo".into();
        assert!(inv.display().contains("'/mnt/e/my repo'"));
    }

    #[test]
    fn native_host_runs_the_same_script_without_wsl() {
        let mut inv = invocation(&["images/00-tldr.png"], false, "medium");
        let script = inv.script();
        inv.host = Host::Native;
        inv.binary = "codex".into();
        inv.cwd = "/home/u/AI-Barking/docs/2610/1009".into();
        assert_eq!(inv.host.program(), "bash");
        let argv = inv.argv();
        assert_eq!(argv[0], "-c");
        assert_eq!(argv[1], script);
        assert_eq!(&argv[2..4], ["codex", "/home/u/AI-Barking/docs/2610/1009"]);
        assert_eq!(&argv[6..], ["medium", "1200"]);
        assert_eq!(argv.len(), 8);
        let line = inv.display();
        assert!(line.starts_with("bash -c 'cd "), "{line}");
        assert!(!line.contains("wsl") && !line.contains("MSYS"), "{line}");
    }

    #[test]
    fn claude_backend_and_gtimeout_variants() {
        let claude_rev = Invocation {
            host: Host::Native,
            binary: "claude".into(),
            timeout_bin: Some("gtimeout".into()),
            cwd: "/Users/u/AI-Barking".into(),
            report: "/tmp/r.md".into(),
            prompt: "/tmp/p.md".into(),
            effort: "high".into(),
            secs: 0,
            backend: Backend::Claude {
                model: DEFAULT_CLAUDE_MODEL.into(),
                tools: CLAUDE_REVERSE_TOOLS,
            },
        };
        assert_eq!(
            claude_rev.script(),
            r#"cd "$1" && exec gtimeout "$5" "$0" -p --model opus --effort "$4" --tools "Read,Grep,Glob,WebSearch,WebFetch" --allowedTools "Read,Grep,Glob,WebSearch,WebFetch" --strict-mcp-config --no-session-persistence < "$3" > "$2""#
        );

        let claude_vis_no_timeout = Invocation {
            host: Host::Native,
            binary: "claude".into(),
            timeout_bin: None,
            cwd: "/Users/u/AI-Barking/docs/2610/1009".into(),
            report: "/tmp/r.md".into(),
            prompt: "/tmp/p.md".into(),
            effort: "high".into(),
            secs: 0,
            backend: Backend::Claude {
                model: DEFAULT_CLAUDE_MODEL.into(),
                tools: CLAUDE_VISUAL_TOOLS,
            },
        };
        assert_eq!(
            claude_vis_no_timeout.script(),
            r#"cd "$1" && exec "$0" -p --model opus --effort "$4" --tools "Read,Grep,Glob" --allowedTools "Read,Grep,Glob" --strict-mcp-config --no-session-persistence < "$3" > "$2""#
        );
    }

    #[test]
    fn find_in_dirs_prefers_timeout_then_gtimeout() {
        let dir = std::env::temp_dir()
            .join("barking-timeout-test")
            .join(std::process::id().to_string());
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let make_exec = |name: &str| {
            let p = dir.join(name);
            fs::write(&p, "#!/bin/sh\n").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = fs::metadata(&p).unwrap().permissions();
                perms.set_mode(0o755);
                fs::set_permissions(&p, perms).unwrap();
            }
        };
        assert_eq!(
            find_in_dirs(std::slice::from_ref(&dir), &["timeout", "gtimeout"]),
            None
        );
        make_exec("gtimeout");
        assert_eq!(
            find_in_dirs(std::slice::from_ref(&dir), &["timeout", "gtimeout"]).as_deref(),
            Some("gtimeout")
        );
        make_exec("timeout");
        assert_eq!(
            find_in_dirs(std::slice::from_ref(&dir), &["timeout", "gtimeout"]).as_deref(),
            Some("timeout")
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn unsafe_image_names_are_detected() {
        assert!(safe_arg("images/41-x-raw.png"));
        assert!(!safe_arg("images/a b.png"));
        assert!(!safe_arg("images/a\"b.png"));
        assert!(!safe_arg("images/$x.png"));
        assert!(!safe_arg("images/批注.png"));
        assert!(!safe_arg(""));
    }

    #[test]
    fn reports_are_never_overwritten() {
        assert_eq!(
            artifact_names(Mode::Visual, 1),
            (
                "visual-prompt.md".to_string(),
                "visual-report.md".to_string()
            )
        );
        assert_eq!(
            artifact_names(Mode::Reverse, 3),
            (
                "reverse-prompt-3.md".to_string(),
                "reverse-report-3.md".to_string()
            )
        );
        let dir = std::env::temp_dir()
            .join("barking-review-test")
            .join(std::process::id().to_string());
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let claim = |mode, text| {
            let (p, r) = claim_serial(&dir, mode, text).unwrap();
            let name = |x: &Path| x.file_name().unwrap().to_str().unwrap().to_string();
            (name(&p), name(&r))
        };
        assert_eq!(
            claim(Mode::Visual, "p1"),
            ("visual-prompt.md".into(), "visual-report.md".into())
        );
        assert_eq!(
            fs::read_to_string(dir.join("visual-prompt.md")).unwrap(),
            "p1"
        );
        // A prompt claims its serial (its run may still be writing the
        // report): the next claim moves on and leaves the first prompt alone.
        assert_eq!(
            claim(Mode::Visual, "p2"),
            ("visual-prompt-2.md".into(), "visual-report-2.md".into())
        );
        assert_eq!(
            fs::read_to_string(dir.join("visual-prompt.md")).unwrap(),
            "p1"
        );
        // So does a report on its own.
        fs::write(dir.join("visual-report-3.md"), "r").unwrap();
        assert_eq!(
            claim(Mode::Visual, "p4"),
            ("visual-prompt-4.md".into(), "visual-report-4.md".into())
        );
        assert_eq!(
            fs::read_to_string(dir.join("visual-report-3.md")).unwrap(),
            "r"
        );
        assert_eq!(
            claim(Mode::Reverse, "q"),
            ("reverse-prompt.md".into(), "reverse-report.md".into())
        );
        // Concurrent claims never share a serial.
        let racers: Vec<_> = (0..8)
            .map(|i| {
                let dir = dir.clone();
                std::thread::spawn(move || {
                    claim_serial(&dir, Mode::Reverse, &format!("r{i}"))
                        .unwrap()
                        .0
                })
            })
            .collect();
        let mut got: Vec<PathBuf> = racers.into_iter().map(|t| t.join().unwrap()).collect();
        got.sort();
        got.dedup();
        assert_eq!(got.len(), 8);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_text_archives_are_listed() {
        for ok in [
            "doc_1009_publish.txt",
            "images/cards.toml",
            "sources/a-hn-1.json",
            "sources/x.JSONL",
            "sources/offsite.tsv",
            "sources/a-shot.py",
            "sources/d-d1-tao-feed.xml",
            "sources/c-techradar.headers",
            "sources/LICENSE",
        ] {
            assert!(is_text_file(ok), "{ok}");
        }
        for no in [
            "images/00-tldr.png",
            "sources/a.pdf",
            "sources/a.WEBP",
            "sources/a.mp4",
        ] {
            assert!(!is_text_file(no), "{no}");
        }
    }

    #[test]
    fn elapsed_reads_naturally() {
        assert_eq!(format_elapsed(45), "45 秒");
        assert_eq!(format_elapsed(125), "2 分 5 秒");
    }
}
