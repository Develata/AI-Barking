//! `barking publish-check` and `barking stage`: the mechanical half of
//! docs/workflow/publish.md (steps 1-2, then splitting the commit into the
//! three batches of publish.md "提交约定").
//!
//! Neither command commits or pushes, and neither writes the table rows of
//! Issue index / daily-scan.md: those are only *checked* here, line by line
//! inside their section. Writing them is `scan-rows`'s job.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use sha2::{Digest, Sha256};

use crate::card::{self, Job, Kind};
use crate::config::{self, PublishRules, PublishStep};
use crate::lint::{self, Level};
use crate::offsite;
use crate::offsite::{is_secret_name, missing_offsite};
use crate::repo::{self, Issue, human_size};

const CHECK_USAGE: &str = "用法：barking publish-check <期次目录>";
const STAGE_USAGE: &str = "用法：barking stage <期次目录> [--batch 1|2|3] [--add]";

/// Largest file that may be committed without asking (AGENTS.md, publish.md):
/// history cannot be undone with `.gitignore`.
const SIZE_LIMIT: u64 = 1_048_576;
/// The marker `scan-rows` leaves in a 已发过 row until Claude writes the
/// summary; pushing it would pollute the scheduled scan's prompt.
const PLACEHOLDER: &str = "待填";
/// Files that must stay git-ignored: credentials and browser session state.
const MUST_IGNORE: [&str; 5] = [
    ".env",
    "cookies.txt",
    "cookies.json",
    "storage-state.json",
    ".playwright-cli/",
];
/// Windows caps a command line near 32 767 characters; stay well below it.
const MAX_ARG_LEN: usize = 24_000;
/// Hits printed per check before the rest is summarised.
const MAX_LISTED: usize = 30;

// ---------------------------------------------------------------- publish-check

/// Outcome of one `publish-check` step: lines to show and whether it passed.
struct Step {
    ok: bool,
    notes: Vec<String>,
}

impl Step {
    fn pass(notes: Vec<String>) -> Step {
        Step { ok: true, notes }
    }

    fn fail(notes: Vec<String>) -> Step {
        Step { ok: false, notes }
    }

    /// Pass or fail by whether `notes` already holds problems.
    fn by(problems: bool, notes: Vec<String>) -> Step {
        Step {
            ok: !problems,
            notes,
        }
    }
}

pub fn run_check(args: &[String]) -> ExitCode {
    let [dir] = args else {
        eprintln!("{CHECK_USAGE}");
        return ExitCode::from(2);
    };
    if dir.starts_with("--") {
        eprintln!("{CHECK_USAGE}");
        return ExitCode::from(2);
    }
    let issue = match Issue::resolve(Path::new(dir)) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    check(&issue, true)
}

type StepFn = fn(&Issue) -> Step;

fn step(id: PublishStep) -> (&'static str, StepFn) {
    match id {
        PublishStep::Lint => ("lint", step_lint),
        PublishStep::Markers => ("发布后标记", step_markers),
        PublishStep::Oxipng => ("oxipng 压缩", step_oxipng),
        PublishStep::Offsite => ("offsite 清单", step_offsite),
        PublishStep::Size => ("大文件", step_size),
        PublishStep::Identity => ("身份", step_identity),
        PublishStep::Secrets => ("凭据与会话状态", step_secrets),
        PublishStep::Outputs => ("成品与交接文件", step_outputs),
    }
}

/// The steps of `[publish] steps` run in order and stop at the first failure:
/// later steps (the manifest, the size and identity scans) are only meaningful
/// on files that earlier steps have already settled.
/// With `write` false (the `ship` rehearsal) nothing is written: the steps
/// that change files only report, and the identity cache is not saved.
pub(crate) fn check(issue: &Issue, write: bool) -> ExitCode {
    let config = match config::for_dir(&issue.root) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    if let Err(e) = policy_committed(&issue.root) {
        eprintln!("error: {e}");
        return ExitCode::FAILURE;
    }
    let steps = &config.publish().steps;
    let total = steps.len();
    for (i, &id) in steps.iter().enumerate() {
        let (name, run) = step(id);
        let step = match id {
            PublishStep::Oxipng if !write => oxipng_step(issue, false),
            PublishStep::Offsite if !write => offsite_step(issue, false),
            PublishStep::Identity if !write => identity_step(issue, false),
            _ => run(issue),
        };
        println!(
            "[{}/{total}] {name} … {}",
            i + 1,
            if step.ok { "ok" } else { "失败" }
        );
        for n in &step.notes {
            println!("  {n}");
        }
        if !step.ok {
            println!(
                "publish-check 在第 {} 步（{name}）失败，已停止；修好后重跑。",
                i + 1
            );
            return ExitCode::FAILURE;
        }
    }
    println!("publish-check：{total}/{total} 通过。");
    // The three-batch hand-over belongs to AI-Barking's step list.
    if *steps == PublishRules::default().steps {
        let rel = issue.rel();
        println!(
            "下一步：barking stage {rel}（按 --batch 1、2、3 --add 依序暂存，再由主执行方提交）"
        );
    }
    ExitCode::SUCCESS
}

/// A hand-over is judged by the rules git holds: a `barking.toml` that is
/// untracked, edited or deleted could switch gates off for this run alone.
pub(crate) fn policy_committed(root: &Path) -> Result<(), String> {
    const FILE: &str = "barking.toml";
    // No index refresh on disk: the `ship` rehearsal calls this.
    let args = ["--no-optional-locks", "status", "--porcelain", "--", FILE];
    let changed = !repo::git(root, &args)?.trim().is_empty();
    let untracked =
        root.join(FILE).is_file() && offsite::git_ls_files(root, &["--cached"], FILE)?.is_empty();
    if changed || untracked {
        return Err(format!(
            "{FILE} 未提交（未跟踪、有改动或被删除）：发布规则以提交过的版本为准，先提交它"
        ));
    }
    Ok(())
}

/// The gates `ship` relies on before it commits and pushes; those a
/// repository's step list lacks.
pub(crate) fn missing_ship_gates(rules: &PublishRules) -> Vec<&'static str> {
    use PublishStep as S;
    [
        S::Lint,
        S::Markers,
        S::Offsite,
        S::Size,
        S::Identity,
        S::Secrets,
    ]
    .into_iter()
    .filter(|g| !rules.steps.contains(g))
    .map(|g| step(g).0)
    .collect()
}

fn step_outputs(issue: &Issue) -> Step {
    match check_outputs(issue) {
        Ok(n) => Step::pass(vec![format!(
            "{n} 张卡、底图与交接文件通过机械检查；仍需人工核验、视觉复核与定稿"
        )]),
        Err(e) => Step::fail(vec![e]),
    }
}

/// Returns the number of cards.
fn check_outputs(issue: &Issue) -> Result<usize, String> {
    issue.date()?;
    let images = issue.images();
    let spec = card::load_spec(&images)?.ok_or("缺少 images/cards.toml")?;
    card::check_issue(&issue.dir)?;
    let title = issue.title()?;
    let max = config::for_dir(&issue.root)?.lint().title_max;
    if title.chars().count() > max {
        return Err(format!(
            "正文标题 {} 字，超过上限 {max} 字：{title}",
            title.chars().count()
        ));
    }
    let facts = issue.sources().join("fact-check.md");
    if fs::read_to_string(&facts)
        .map_err(|e| format!("{}：{e}", facts.display()))?
        .trim()
        .is_empty()
    {
        return Err("sources/fact-check.md 为空".into());
    }
    for item in &spec.annot {
        let name = spec.raw_file(item).ok_or("底图名称无效")?;
        let path = images.join(name);
        card::png_size(&path).map_err(|e| format!("{}：{e}", path.display()))?;
    }
    // Every delivered image, a hand-picked cover included.
    let items = spec.items();
    for (name, job) in &items {
        let path = images.join(name);
        let size = card::png_size(&path).map_err(|e| format!("{}：{e}", path.display()))?;
        check_size(name, job, size).map_err(|e| format!("{}：{e}", path.display()))?;
    }
    let expected: Vec<&String> = items.iter().map(|(name, _)| name).collect();
    for path in top_level_pngs(&images.join(card::PUBLISH_DIR))? {
        let file = path.file_name().unwrap_or_default().to_string_lossy();
        let name = format!("{}/{file}", card::PUBLISH_DIR);
        if !expected.contains(&&name) {
            return Err(format!("成图目录有不属于本期配置的图片：{name}"));
        }
    }
    Ok(expected.len())
}

/// What size a delivered image must have. A picked cover comes from an image
/// model at its own resolution: the tall one must be 3:4, the wide one of the
/// older issues has no fixed shape.
fn check_size(name: &str, job: &Job, (w, h): (u32, u32)) -> Result<(), String> {
    let want = match job {
        Job::Picked if card::leaf_name(name) == card::COVER_WIDE_OUT => return Ok(()),
        Job::Picked if u64::from(w) * 4 == u64::from(h) * 3 => return Ok(()),
        Job::Picked => return Err(format!("封面应为 3:4，实际 {w}×{h}")),
        Job::Cover(size) => *size,
        _ => (1080, 1440),
    };
    if (w, h) != want {
        return Err(format!("尺寸应为 {}×{}", want.0, want.1));
    }
    Ok(())
}

/// Strip the repository root from the paths lint prints.
fn relativize(root: &Path, text: String) -> String {
    let prefix = format!("{}{}", root.display(), std::path::MAIN_SEPARATOR);
    text.replace(&prefix, "")
}

fn step_lint(issue: &Issue) -> Step {
    let findings = lint::lint_issue(&issue.dir);
    let (mut errors, mut warns) = (0usize, 0usize);
    let mut notes = Vec::new();
    for f in &findings {
        match f.level {
            Level::Error => errors += 1,
            Level::Warn => warns += 1,
            Level::Info => {}
        }
        notes.push(relativize(&issue.root, f.to_string()));
    }
    notes.push(format!("{errors} 个错误，{warns} 个警告"));
    Step::by(errors > 0, notes)
}

/// Lines of the section opened by the `## ` line `heading`, up to the next
/// `## ` line; each is trimmed. `None` if the heading is absent.
fn section<'a>(text: &'a str, heading: &str) -> Option<Vec<&'a str>> {
    let mut lines = text.lines();
    lines.find(|l| l.trim_end() == heading)?;
    Some(
        lines
            .take_while(|l| !l.starts_with("## "))
            .map(str::trim)
            .collect(),
    )
}

/// What publish.md step 1 says must be in the issue index and daily-scan.md once
/// the issue is out. `entries` are the `(tag, text)` of the non-main
/// `[[roundup]]` items of cards.toml. Empty result = all rows present.
fn marker_problems(
    readme: &str,
    scan: &str,
    issue: &Issue,
    kind: Kind,
    entries: &[(&str, &str)],
) -> Vec<String> {
    let mmdd = &issue.mmdd;
    let mut out = Vec::new();

    let row = format!("| 20{} / {mmdd} |", &issue.yymm[..2]);
    let catalog = issue.catalog();
    let link = format!("({}/doc_{mmdd}_publish.txt)", issue.catalog_issue_dir());
    match section(readme, "## 内容目录") {
        None => out.push(format!("{catalog} 缺少“## 内容目录”一节")),
        Some(lines) => match lines.iter().find(|l| l.starts_with(&row)) {
            None => out.push(format!("{catalog} 内容目录没有 `{row}` 行")),
            Some(l) if !l.contains(&link) => out.push(format!(
                "{catalog} 内容目录的 `{row}` 行没有链接到本期正文 {link}"
            )),
            Some(_) => {}
        },
    }

    // A 速览专帖 has no main post, hence no 已发过 row; a stray placeholder
    // is still wrong wherever it is.
    match section(scan, "## 已发过") {
        None => out.push("daily-scan.md 缺少“## 已发过”一节".to_string()),
        Some(lines) => {
            let row = format!("| {mmdd} |");
            if kind == Kind::Main && !lines.iter().any(|l| l.starts_with(&row)) {
                out.push(format!("daily-scan.md“已发过”没有 `{row}` 行"));
            }
            // Whichever issue left it, a placeholder pushed to origin poisons
            // the scheduled scan; `stage --batch 1` refuses on the same text.
            for l in lines.iter().filter(|l| l.contains(PLACEHOLDER)) {
                let head: String = l.chars().take(24).collect();
                out.push(format!(
                    "daily-scan.md“已发过”仍含“{PLACEHOLDER}”占位：`{head}…`，须按最终发布版填写"
                ));
            }
        }
    }

    if !entries.is_empty() {
        match section(scan, "## 近 3 天速览已收") {
            None => out.push("daily-scan.md 缺少“## 近 3 天速览已收”一节".to_string()),
            Some(lines) => {
                for (tag, text) in entries {
                    let want = format!("| {mmdd} | {tag} | {text} |");
                    if !lines.contains(&want.as_str()) {
                        out.push(format!("daily-scan.md“近 3 天速览已收”缺少 `{want}`"));
                    }
                }
            }
        }
    }
    out
}

fn step_markers(issue: &Issue) -> Step {
    match read_markers(issue) {
        Ok(problems) if problems.is_empty() => Step::pass(vec![
            "期次索引、daily-scan 已发过与近 3 天速览已收均已就位".to_string(),
        ]),
        Ok(mut problems) => {
            problems.push(format!(
                "先运行 barking scan-rows {}（交付终审时运行，提交后即推送）；“已发过”的占位须主执行方按最终发布版填写",
                issue.rel()
            ));
            Step::fail(problems)
        }
        Err(e) => Step::fail(vec![e]),
    }
}

pub(crate) fn read_markers(issue: &Issue) -> Result<Vec<String>, String> {
    let read = |name: &str| {
        let path = issue.root.join(name);
        fs::read_to_string(&path)
            .map(|t| t.replace("\r\n", "\n"))
            .map_err(|e| format!("{}: {e}", path.display()))
    };
    let (readme, scan) = (read(issue.catalog())?, read("daily-scan.md")?);
    let spec = card::load_spec(&issue.images())?;
    let kind = spec.as_ref().map_or(Kind::Main, |s| s.kind);
    let entries: Vec<(&str, &str)> = spec
        .iter()
        .flat_map(|s| s.other_entries())
        .map(|r| (r.tag.as_str(), r.text.as_str()))
        .collect();
    Ok(marker_problems(&readme, &scan, issue, kind, &entries))
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// A PNG recorded in offsite.tsv with the same hash is already registered
/// (and may be uploaded): recompressing it would invalidate the record.
fn already_registered(manifest: &[(String, u64, String)], rel: &str, sha: &str) -> bool {
    manifest.iter().any(|(p, _, s)| p == rel && s == sha)
}

/// Split `items` into runs whose joined length stays under `limit`, so one
/// command line never grows past the OS limit. Every run has at least one item.
fn chunk_by_len<T: AsRef<OsStr>>(items: &[T], limit: usize) -> Vec<&[T]> {
    let mut out = Vec::new();
    let (mut start, mut len) = (0usize, 0usize);
    for (i, item) in items.iter().enumerate() {
        let add = item.as_ref().len() + 3;
        if i > start && len + add > limit {
            out.push(&items[start..i]);
            start = i;
            len = 0;
        }
        len += add;
    }
    if start < items.len() {
        out.push(&items[start..]);
    }
    out
}

/// `*.png` directly in `dir`, sorted; sub-directories are not entered.
fn top_level_pngs(images: &Path) -> Result<Vec<PathBuf>, String> {
    let rd = match fs::read_dir(images) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", images.display())),
    };
    let mut out: Vec<PathBuf> = rd
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(OsStr::to_str)
                    .is_some_and(|x| x.eq_ignore_ascii_case("png"))
        })
        .collect();
    out.sort();
    Ok(out)
}

fn step_oxipng(issue: &Issue) -> Step {
    oxipng_step(issue, true)
}

fn oxipng_step(issue: &Issue, write: bool) -> Step {
    match compress_pngs(issue, write) {
        Ok(step) => step,
        Err(e) => Step::fail(vec![e]),
    }
}

fn compress_pngs(issue: &Issue, write: bool) -> Result<Step, String> {
    // `images/` and, from 1029, the upload set `images/publish/`.
    let mut pngs = top_level_pngs(&issue.images())?;
    pngs.extend(top_level_pngs(&issue.images().join(card::PUBLISH_DIR))?);
    if pngs.is_empty() {
        return Ok(Step::pass(vec!["images/ 下没有 PNG，跳过".to_string()]));
    }
    let manifest_path = issue.sources().join(offsite::MANIFEST);
    // A missing manifest means nothing is registered yet; any other error
    // must not be mistaken for that, or registered (maybe uploaded) files
    // would be recompressed and the committed hashes stop matching OpenList.
    let manifest = match offsite::read_manifest(&manifest_path) {
        Ok(rows) => rows,
        Err(e) => return Ok(Step::fail(vec![e])),
    };

    let (mut todo, mut skipped, mut before) = (Vec::new(), 0usize, 0u64);
    for p in &pngs {
        let bytes = fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let name = p.file_name().and_then(OsStr::to_str).unwrap_or("");
        let in_publish =
            p.parent().and_then(Path::file_name) == Some(OsStr::new(card::PUBLISH_DIR));
        let rel = if in_publish {
            format!("images/{}/{name}", card::PUBLISH_DIR)
        } else {
            format!("images/{name}")
        };
        if already_registered(&manifest, &rel, &sha256_hex(&bytes)) {
            skipped += 1;
        } else {
            before += bytes.len() as u64;
            todo.push(p.clone());
        }
    }
    let mut notes = Vec::new();
    if skipped > 0 {
        notes.push(format!(
            "{skipped} 个 PNG 已登记在 {}，跳过（压缩会让清单失效）",
            offsite::MANIFEST
        ));
    }
    if todo.is_empty() {
        notes.push("没有需要压缩的 PNG".to_string());
        return Ok(Step::pass(notes));
    }

    if !write {
        if Command::new("oxipng").arg("--version").output().is_err() {
            notes.push("找不到 oxipng".to_string());
            return Ok(Step::fail(notes));
        }
        notes.push(format!(
            "预演：{} 个 PNG（{}）将压缩（未改动）",
            todo.len(),
            human_size(before)
        ));
        return Ok(Step::pass(notes));
    }

    println!(
        "oxipng -o 4 --strip safe：压缩 {} 个 PNG（{}）…",
        todo.len(),
        human_size(before)
    );
    for chunk in chunk_by_len(&todo, MAX_ARG_LEN) {
        let out = match Command::new("oxipng")
            .args(["-o", "4", "--strip", "safe"])
            .args(chunk)
            .output()
        {
            Ok(o) => o,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let install = if cfg!(windows) {
                    "scoop install oxipng"
                } else if cfg!(target_os = "macos") {
                    "cargo binstall oxipng（或 brew install oxipng）"
                } else {
                    "cargo binstall oxipng"
                };
                notes.push(format!("找不到 oxipng：{install}"));
                return Ok(Step::fail(notes));
            }
            Err(e) => return Err(format!("无法运行 oxipng：{e}")),
        };
        if !out.status.success() {
            notes.push(format!(
                "oxipng 失败（{}）：{}",
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            ));
            return Ok(Step::fail(notes));
        }
    }
    let after: u64 = todo
        .iter()
        .map(|p| fs::metadata(p).map_or(0, |m| m.len()))
        .sum();
    notes.push(format!(
        "压缩 {} 个 PNG：{before} -> {after} 字节（{} -> {}）",
        todo.len(),
        human_size(before),
        human_size(after)
    ));
    Ok(Step::pass(notes))
}

fn step_offsite(issue: &Issue) -> Step {
    offsite_step(issue, true)
}

fn offsite_step(issue: &Issue, write: bool) -> Step {
    // Checked before the manifest is written: a cookies.json under sources/
    // would otherwise get its size and hash committed before step 7 objects.
    let entries = match offsite::ignored_files(&issue.root, &issue.yymm, &issue.mmdd) {
        Ok(entries) => entries,
        Err(e) => return Step::fail(vec![e]),
    };
    if let Err(e) = offsite::check_names(&entries) {
        return Step::fail(vec![e]);
    }
    // `offsite::process` rewrites the manifest from the files present here.
    // In a clone without images, or with some originals not yet fetched back,
    // that would silently drop their size and hash: the archive's only proof.
    let old = match offsite::read_manifest(&issue.sources().join(offsite::MANIFEST)) {
        Ok(rows) => rows,
        Err(e) => return Step::fail(vec![e]),
    };
    let present: BTreeSet<&str> = entries.iter().map(|e| e.rel.as_str()).collect();
    let missing = missing_offsite(&old, &present);
    if !missing.is_empty() {
        let mut notes = vec![format!(
            "{}/sources/{} 已登记、但本地不在不入库原件里的 {} 个文件（重写清单会删掉它们的大小与 SHA-256，未写入）：",
            issue.rel(),
            offsite::MANIFEST,
            missing.len()
        )];
        notes.extend(missing.iter().take(MAX_LISTED).map(|p| {
            if issue.dir.join(p).is_file() {
                format!("{p}（本地存在，但不再匹配不入库规则）")
            } else {
                format!("{p}（本地不存在）")
            }
        }));
        let rest = missing.len().saturating_sub(MAX_LISTED);
        if rest > 0 {
            notes.push(format!("…另有 {rest} 个"));
        }
        notes.push(
            "先从 OpenList 取回这些原件再重跑；确属应删除的，确认后手动从清单删去对应行。"
                .to_string(),
        );
        return Step::fail(notes);
    }
    if !write {
        return Step::pass(vec![format!(
            "预演：{}/sources/{} 将登记 {} 个文件（未写入）",
            issue.rel(),
            offsite::MANIFEST,
            entries.len()
        )]);
    }
    // Written from the very entries just checked: a second scan could see a
    // file moved away in between and shrink the manifest after all.
    if let Err(e) = offsite::write_manifest(&issue.dir, &entries) {
        return Step::fail(vec![e]);
    }
    Step::pass(vec![format!(
        "{}/sources/{} 登记 {} 个文件",
        issue.rel(),
        offsite::MANIFEST,
        entries.len()
    )])
}

/// Files that would go into the commits: pending files of the issue and of
/// `.handoff/`, plus the two repo-layer files. Deleted files drop out.
fn candidates(issue: &Issue, rows: &[(String, String)]) -> Vec<String> {
    candidate_paths(issue, rows)
        .into_iter()
        .filter(|p| issue.root.join(p).is_file())
        .collect()
}

/// [`candidates`] before the filesystem is consulted.
fn candidate_paths(issue: &Issue, rows: &[(String, String)]) -> BTreeSet<String> {
    let dir = format!("{}/", issue.rel());
    let mut set: BTreeSet<String> = rows
        .iter()
        .filter(|(xy, p)| !xy.contains('D') && (p.starts_with(&dir) || p.starts_with(".handoff/")))
        .map(|(_, p)| p.clone())
        .collect();
    set.insert(issue.catalog().to_string());
    set.insert("daily-scan.md".to_string());
    set
}

fn size_of(root: &Path, rel: &str) -> Option<u64> {
    fs::metadata(root.join(rel)).ok().map(|m| m.len())
}

fn step_size(issue: &Issue) -> Step {
    let rows = match repo::git_status(&issue.root) {
        Ok(r) => r,
        Err(e) => return Step::fail(vec![e]),
    };
    let files = candidates(issue, &rows);
    let big: Vec<String> = files
        .iter()
        .filter_map(|p| {
            size_of(&issue.root, p)
                .filter(|&s| s > SIZE_LIMIT)
                .map(|s| format!("{p}（{}）", human_size(s)))
        })
        .collect();
    let mut notes = vec![format!("待提交候选 {} 个文件", files.len())];
    if big.is_empty() {
        return Step::pass(notes);
    }
    notes.push(
        "以下文件超过 1 MiB，先问 Develata 是否必须入库（入库的历史无法靠 .gitignore 撤回）："
            .into(),
    );
    notes.extend(big);
    Step::fail(notes)
}

/// One identity hit: `line` is `None` when the file *name* matched. Only the
/// index of the pattern is kept, so the report never echoes the identity.
#[derive(Debug, PartialEq, Eq)]
struct Hit {
    line: Option<usize>,
    pattern: usize,
}

/// `text` lower-cased one character at a time and, for each byte of the
/// result, the index of the character of `text` it came from. Detection and
/// masking both match on this, so what one finds the other hides.
pub(crate) fn fold(text: &str) -> (String, Vec<usize>) {
    let mut out = String::with_capacity(text.len());
    let mut from = Vec::with_capacity(text.len());
    for (i, c) in text.chars().enumerate() {
        for l in c.to_lowercase() {
            // The two lower-case sigmas differ only by position in a word.
            out.push(if l == 'ς' { 'σ' } else { l });
        }
        from.resize(out.len(), i);
    }
    (out, from)
}

fn fold_all(phrases: &[String]) -> Vec<String> {
    phrases.iter().map(|p| fold(p).0).collect()
}

/// Byte ranges of every occurrence of `phrase` in `text`, overlapping ones
/// included; none for an empty phrase.
fn occurrences<'a>(text: &'a str, phrase: &'a str) -> impl Iterator<Item = (usize, usize)> + 'a {
    text.char_indices()
        .filter(move |&(i, _)| !phrase.is_empty() && text[i..].starts_with(phrase))
        .map(|(i, _)| (i, i + phrase.len()))
}

/// Byte ranges of every occurrence of every allowed phrase in `text`,
/// computed on the unmodified text so order and overlap do not matter.
fn allowed_spans(text: &str, allow: &[String]) -> Vec<(usize, usize)> {
    allow.iter().flat_map(|a| occurrences(text, a)).collect()
}

/// The first pattern with an occurrence in `text` that is not wholly inside
/// one allowed phrase's occurrence.
fn first_hit(text: &str, patterns: &[String], spans: &[(usize, usize)]) -> Option<usize> {
    patterns.iter().position(|p| {
        occurrences(text, p).any(|(i, end)| !spans.iter().any(|&(s, e)| s <= i && end <= e))
    })
}

fn identity_hits(rel: &str, content: &str, patterns: &[String], allow: &[String]) -> Vec<Hit> {
    let mut hits = Vec::new();
    // File names are never exempted: an allowed word in a name is rare and
    // a name is not reviewed line by line.
    let (patterns, allow) = (fold_all(patterns), fold_all(allow));
    if let Some(pattern) = first_hit(&fold(rel).0, &patterns, &[]) {
        hits.push(Hit {
            line: None,
            pattern,
        });
    }
    for (i, line) in content.lines().enumerate() {
        let lower = fold(line).0;
        let spans = allowed_spans(&lower, &allow);
        if let Some(pattern) = first_hit(&lower, &patterns, &spans) {
            hits.push(Hit {
                line: Some(i + 1),
                pattern,
            });
        }
    }
    hits
}

/// `text` with every identity pattern in it, in any case, shown as `***`.
fn mask(text: &str, patterns: &[String]) -> String {
    let (lower, from) = fold(text);
    let chars: Vec<char> = text.chars().collect();
    let mut hidden = vec![false; chars.len()];
    for p in &fold_all(patterns) {
        for (start, end) in occurrences(&lower, p) {
            hidden[from[start]..=from[end - 1]].fill(true);
        }
    }
    let mut out = String::with_capacity(text.len());
    for (i, c) in chars.iter().enumerate() {
        match (hidden[i], i > 0 && hidden[i - 1]) {
            (false, _) => out.push(*c),
            (true, false) => out.push_str("***"),
            (true, true) => {}
        }
    }
    out
}

fn step_identity(issue: &Issue) -> Step {
    identity_step(issue, true)
}

fn identity_step(issue: &Issue, write: bool) -> Step {
    let (patterns, mut notes) = match crate::identity::patterns(&issue.root, write) {
        Ok(found) => found,
        Err(e) => return Step::fail(vec![e]),
    };
    if patterns.is_empty() {
        notes.push(
            "warn: 身份检查跳过：.env 未设置 BARKING_IDENTITY_HANDLES（抓取账号的 X handle）或 BARKING_IDENTITY_PATTERNS"
                .to_string(),
        );
        return Step::pass(notes);
    }
    let (allow, allow_notes) = match crate::identity::allowed(&issue.root, &patterns) {
        Ok(found) => found,
        Err(e) => return Step::fail(vec![e]),
    };
    notes.extend(allow_notes);
    let rows = match repo::git_status(&issue.root) {
        Ok(r) => r,
        Err(e) => return Step::fail(vec![e]),
    };
    let mut files = candidates(issue, &rows);
    // A rehearsal has not written the manifest `--go` would write and commit
    // in the offsite step before this one: check that text, in memory, so
    // the rehearsal cannot pass where `--go` then fails.
    let pending = if write {
        None
    } else {
        match pending_manifest(issue) {
            Ok(p) => p,
            Err(e) => return Step::fail(vec![e]),
        }
    };
    if let Some((rel, _)) = &pending
        && !files.contains(rel)
    {
        files.push(rel.clone());
    }
    let mut hits = Vec::new();
    for rel in &files {
        let content = match &pending {
            Some((p, text)) if p == rel => text.clone(),
            _ => match fs::read(issue.root.join(rel)) {
                Ok(b) => String::from_utf8_lossy(&b).into_owned(),
                Err(e) => return Step::fail(vec![format!("{}: {e}", mask(rel, &patterns))]),
            },
        };
        for h in identity_hits(rel, &content, &patterns, &allow) {
            let rel = mask(rel, &patterns);
            hits.push(match h.line {
                Some(n) => format!("{rel}:{n}（模式 #{}）", h.pattern + 1),
                None => format!("{rel}（文件名，模式 #{}）", h.pattern + 1),
            });
        }
    }
    notes.push(format!(
        "按 {} 个模式检查 {} 个候选文件",
        patterns.len(),
        files.len()
    ));
    if hits.is_empty() {
        return Step::pass(notes);
    }
    notes.push(format!(
        "命中 {} 处，须先脱敏再提交（模式序号：先手填的 BARKING_IDENTITY_PATTERNS，再各 handle 解析出的）：",
        hits.len()
    ));
    let rest = hits.len().saturating_sub(MAX_LISTED);
    notes.extend(hits.into_iter().take(MAX_LISTED));
    if rest > 0 {
        notes.push(format!("…另有 {rest} 处"));
    }
    Step::fail(notes)
}

/// The committed manifest the offsite step would write (repo-relative path,
/// text), when this repository's steps write one. Only the default
/// (`verified_manifest = false`) manifest is written by `publish-check`.
fn pending_manifest(issue: &Issue) -> Result<Option<(String, String)>, String> {
    let config = crate::config::for_dir(&issue.root)?;
    if config.offsite().verified_manifest || !config.publish().steps.contains(&PublishStep::Offsite)
    {
        return Ok(None);
    }
    // Even with no originals `--go` writes the header, so check it too.
    let entries = offsite::ignored_files(&issue.root, &issue.yymm, &issue.mmdd)?;
    Ok(Some((
        format!("{}/sources/{}", issue.rel(), offsite::MANIFEST),
        offsite::manifest_text(&entries),
    )))
}

/// `git check-ignore -q`: exit 0 = ignored, 1 = not ignored, else an error.
fn is_ignored(root: &Path, path: &str) -> Result<bool, String> {
    let out = Command::new("git")
        .current_dir(root)
        .args(["check-ignore", "-q", "--", path])
        .output()
        .map_err(|e| format!("无法运行 git：{e}"))?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(format!(
            "git check-ignore {path} 失败：{}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

fn step_secrets(issue: &Issue) -> Step {
    let mut problems = Vec::new();
    for path in MUST_IGNORE {
        match is_ignored(&issue.root, path) {
            Ok(true) => {}
            Ok(false) => problems.push(format!("{path} 不再被 .gitignore 排除")),
            Err(e) => return Step::fail(vec![e]),
        }
    }
    let rows = match repo::git_status(&issue.root) {
        Ok(r) => r,
        Err(e) => return Step::fail(vec![e]),
    };
    for p in candidates(issue, &rows) {
        if is_secret_name(&p) {
            problems.push(format!("待提交文件名像凭据或会话状态：{p}"));
        }
        if let Err(e) = crate::shot::check_archived_list(&issue.root, &issue.root.join(&p)) {
            problems.push(format!("{p}：{e}"));
        }
    }
    // Ignored files never reach a commit, but `offsite` registers every
    // ignored file of the issue (and `--upload` ships it to OpenList), so a
    // stray cookies.json in sources/ would leak through the manifest.
    let manifest = issue.sources().join(offsite::MANIFEST);
    match offsite::read_manifest(&manifest) {
        Err(e) => problems.push(e),
        Ok(rows) => problems.extend(rows.iter().filter(|r| is_secret_name(&r.0)).map(|r| {
            format!(
                "{} 登记了凭据或会话状态类文件，--upload 会把它传上网盘：{}",
                offsite::MANIFEST,
                r.0
            )
        })),
    }
    if problems.is_empty() {
        return Step::pass(vec![format!(
            "{} 项均被忽略，候选与 {} 中没有凭据文件",
            MUST_IGNORE.len(),
            offsite::MANIFEST
        )]);
    }
    Step::fail(problems)
}

// ---------------------------------------------------------------------- stage

struct StageOpts {
    dir: PathBuf,
    batch: Option<u8>,
    add: bool,
}

fn parse_stage_args(args: &[String]) -> Result<StageOpts, String> {
    let (mut dir, mut batch, mut add) = (None, None, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--add" => add = true,
            "--batch" => {
                let v = it.next().ok_or("--batch 需要 1、2 或 3")?;
                batch = Some(match v.as_str() {
                    "1" => 1,
                    "2" => 2,
                    "3" => 3,
                    _ => return Err(format!("--batch 只接受 1、2、3，收到 {v}")),
                });
            }
            f if f.starts_with("--") => return Err(format!("未知选项 {f}")),
            d if dir.is_none() => dir = Some(PathBuf::from(d)),
            _ => return Err("只能给一个期次目录".to_string()),
        }
    }
    let dir = dir.ok_or("缺少期次目录")?;
    if add && batch.is_none() {
        return Err("--add 须与 --batch 一起用（每批单独暂存、单独提交）".to_string());
    }
    Ok(StageOpts { dir, batch, add })
}

pub fn run_stage(args: &[String]) -> ExitCode {
    let opts = match parse_stage_args(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n{STAGE_USAGE}");
            return ExitCode::from(2);
        }
    };
    let issue = match Issue::resolve(&opts.dir) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    match stage(&issue, &opts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Pending files of the repository sorted into the commit batches. Paths are
/// repo-relative with `/`.
#[derive(Debug, Default, PartialEq, Eq)]
struct Plan {
    /// ① Issue index, daily-scan.md, this issue's `.handoff` sheets.
    repo: Vec<String>,
    /// ② the issue's remaining files: archives, scripts, offsite.tsv.
    archive: Vec<String>,
    /// ③ the finished issue.
    product: Vec<String>,
    /// CORRECTION.md: committed on its own after publishing.
    corrections: Vec<String>,
    /// Pending but not part of this issue (other issues, tooling, ...).
    others: Vec<String>,
}

/// The files of batch ③, relative to the issue directory.
fn product_files(mmdd: &str) -> [String; 9] {
    [
        format!("doc_{mmdd}_publish.txt"),
        "images/README.md".to_string(),
        "images/cards.toml".to_string(),
        "sources/README.md".to_string(),
        "sources/fact-check.md".to_string(),
        "sources/evidence.md".to_string(),
        "sources/capture-log.md".to_string(),
        "sources/titles.md".to_string(),
        "sources/style-review.md".to_string(),
    ]
}

/// `.handoff/<date>-<MMDD>-<slug>.md` of this issue.
fn is_handoff(path: &str, mmdd: &str) -> bool {
    let Some(name) = path.strip_prefix(".handoff/") else {
        return false;
    };
    !name.contains('/') && name.ends_with(".md") && name.contains(&format!("-{mmdd}-"))
}

/// Historical sheet index, automatically updated only in the legacy layout.
const HANDOFF_INDEX: &str = ".handoff/README.md";

fn partition(issue: &Issue, rows: &[(String, String)]) -> Plan {
    let dir = format!("{}/", issue.rel());
    let product = product_files(&issue.mmdd);
    let mut plan = Plan::default();
    // The index belongs to ① only alongside this issue's own sheet; a pending
    // index rewrite from some other change is not this issue's.
    let catalog = issue.catalog();
    let has_sheet = rows.iter().any(|(_, p)| is_handoff(p, &issue.mmdd));
    for (_, path) in rows {
        let bucket = if path == catalog
            || path == "daily-scan.md"
            || is_handoff(path, &issue.mmdd)
            || (catalog == repo::LEGACY_CATALOG && path == HANDOFF_INDEX && has_sheet)
        {
            &mut plan.repo
        } else if let Some(rest) = path.strip_prefix(&dir) {
            if rest == "CORRECTION.md" {
                &mut plan.corrections
            } else if product.iter().any(|f| f == rest) {
                &mut plan.product
            } else {
                &mut plan.archive
            }
        } else {
            &mut plan.others
        };
        bucket.push(path.clone());
    }
    for v in [
        &mut plan.repo,
        &mut plan.archive,
        &mut plan.product,
        &mut plan.corrections,
        &mut plan.others,
    ] {
        v.sort();
        v.dedup();
    }
    plan
}

/// Count the same issue and shared paths that staging can actually claim.
pub(crate) fn pending_counts(issue: &Issue) -> Result<(usize, usize), String> {
    let paths = repo::git_status_for(
        &issue.root,
        &[&issue.rel(), issue.catalog(), "daily-scan.md", ".handoff"],
    )?;
    let plan = partition(issue, &paths);
    Ok((
        plan.product.len() + plan.archive.len() + plan.corrections.len(),
        plan.repo.len(),
    ))
}

/// Group letter of a file under `sources/`: `a-foo.txt`, `evidence-a.md` and
/// `capture-log-a.md` all belong to group `a`; older issues write
/// `evidence-A.md`.
fn group_of(path: &str) -> Option<char> {
    let base = path.rsplit('/').next()?;
    let mut chars = base.chars();
    let (first, second) = (chars.next()?, chars.next());
    if first.is_ascii_lowercase() && second == Some('-') {
        return Some(first);
    }
    let rest = base
        .strip_prefix("evidence-")
        .or_else(|| base.strip_prefix("capture-log-"))?;
    let letter = rest.strip_suffix(".md")?;
    let mut it = letter.chars();
    match (it.next(), it.next()) {
        (Some(c), None) if c.is_ascii_alphabetic() => Some(c.to_ascii_lowercase()),
        _ => None,
    }
}

/// `a- 37 个，b- 21 个，其他 3 个`: counts for filling in the ② message.
pub(crate) fn group_stats(files: &[String]) -> String {
    let mut groups: BTreeMap<char, usize> = BTreeMap::new();
    let mut other = 0usize;
    for f in files {
        match group_of(f) {
            Some(g) => *groups.entry(g).or_default() += 1,
            None => other += 1,
        }
    }
    let mut parts: Vec<String> = groups.iter().map(|(g, n)| format!("{g}- {n} 个")).collect();
    if other > 0 {
        parts.push(format!("其他 {other} 个"));
    }
    parts.join("，")
}

fn is_script(path: &str) -> bool {
    [".py", ".mjs", ".js", ".ps1", ".sh"]
        .iter()
        .any(|ext| path.ends_with(ext))
}

/// ① message, trimmed to the parts that are actually in the batch. A 速览专帖
/// has no 已发过 row.
fn message_repo(files: &[String], mmdd: &str, roundup: bool) -> String {
    let mut parts = Vec::new();
    if files.iter().any(|f| f == repo::CATALOG) {
        parts.push("往期目录");
    } else if files.iter().any(|f| f == repo::LEGACY_CATALOG) {
        parts.push("README 期次索引");
    }
    if files.iter().any(|f| f == "daily-scan.md") {
        parts.push(if roundup {
            "daily-scan 近 3 天速览已收"
        } else {
            "daily-scan 已发过与近 3 天速览已收"
        });
    }
    if files.iter().any(|f| f.starts_with(".handoff/")) {
        parts.push("取证派工单");
    }
    format!("{mmdd}：仓库层——{}", parts.join("、"))
}

/// Left in batch ②'s suggested message for the executor (or `ship`) to fill.
pub(crate) const ARCHIVE_PLACEHOLDER: &str = "<待填：按组描述存档内容>";

fn message_archive(files: &[String], mmdd: &str) -> String {
    let mut parts = vec![ARCHIVE_PLACEHOLDER];
    if files.iter().any(|f| is_script(f)) {
        parts.push("截图脚本");
    }
    let mut body = parts.join("、");
    if files.iter().any(|f| f.ends_with(offsite::MANIFEST)) {
        body.push_str("与 offsite.tsv");
    }
    format!("{mmdd}：取证存档——{body}")
}

fn message_product(mmdd: &str) -> String {
    format!(
        "{mmdd}：本期成品——发布正文、配图说明与 cards.toml、来源入口、事实核验、取证清单与抓取日志"
    )
}

fn print_files(root: &Path, files: &[String]) {
    for f in files {
        match size_of(root, f) {
            Some(s) if s > SIZE_LIMIT => {
                println!("  {f}（{}）[超过 1 MiB，须先问 Develata]", human_size(s))
            }
            Some(s) => println!("  {f}（{}）", human_size(s)),
            None => println!("  {f}（已删除）"),
        }
    }
}

struct Batch<'a> {
    n: u8,
    name: &'static str,
    files: &'a [String],
    message: String,
}

fn print_batch(root: &Path, b: &Batch) {
    if b.files.is_empty() {
        if b.n == 2 {
            println!("第②批 {}：当期没有新增取证存档，第②批省略", b.name);
        } else {
            println!("第{}批 {}：没有待提交文件", circled(b.n), b.name);
        }
        return;
    }
    let big = b
        .files
        .iter()
        .filter(|f| size_of(root, f).is_some_and(|s| s > SIZE_LIMIT))
        .count();
    let big_note = if big > 0 {
        format!("，其中 {big} 个超过 1 MiB")
    } else {
        String::new()
    };
    println!(
        "第{}批 {}（{} 个文件{big_note}）：",
        circled(b.n),
        b.name,
        b.files.len()
    );
    print_files(root, b.files);
    if b.n == 2 {
        println!("  各组前缀：{}", group_stats(b.files));
    }
    println!("  建议提交信息：{}", b.message);
}

fn circled(n: u8) -> char {
    match n {
        1 => '①',
        2 => '②',
        _ => '③',
    }
}

fn git_staged(root: &Path) -> Result<Vec<String>, String> {
    // NUL-separated: with newlines git would quote names holding odd characters.
    // --no-renames: `git status` lists a rename inside a batch as delete-old
    // plus add-new, and both are staged; with rename detection this would
    // show only the new path and the comparison in `stage` would misfire.
    let out = repo::git(
        root,
        &["diff", "--cached", "--name-only", "--no-renames", "-z"],
    )?;
    Ok(out
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect())
}

/// `git add -- <exact paths>`; literal pathspecs so a name with glob
/// characters cannot match anything else.
fn git_add(root: &Path, paths: &[String]) -> Result<(), String> {
    for chunk in chunk_by_len(paths, MAX_ARG_LEN) {
        let out = Command::new("git")
            .current_dir(root)
            .env("GIT_LITERAL_PATHSPECS", "1")
            .args(["add", "--"])
            .args(chunk)
            .output()
            .map_err(|e| format!("无法运行 git：{e}"))?;
        if !out.status.success() {
            return Err(format!(
                "git add 失败：{}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
    }
    Ok(())
}

/// Batch ① commits whole documents. Check the same section boundaries and
/// date window as scan-rows, both before staging and during a ship rehearsal.
pub(crate) fn check_shared(issue: &Issue, files: &[String]) -> Result<(), String> {
    let catalog = issue.catalog();
    for file in files
        .iter()
        .filter(|f| [catalog, "daily-scan.md", HANDOFF_INDEX].contains(&f.as_str()))
    {
        let path = issue.root.join(file);
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            return Err(format!("{file} 必须是已有的普通文件"));
        }
        let meta = repo::git(&issue.root, &["diff", "--summary", "HEAD", "--", file])?;
        if !meta.is_empty() {
            return Err(format!("{file} 的文件属性有改动，先单独处理"));
        }
        let before = repo::git_text(&issue.root, &["show", &format!("HEAD:{file}")])
            .map_err(|_| format!("先单独提交共享文件 {file} 的创建或迁移"))?;
        let after = fs::read_to_string(&path).map_err(|e| format!("{file}: {e}"))?;
        if file == HANDOFF_INDEX {
            let owns = |line: &&str| {
                line.starts_with("- [")
                    && line
                        .strip_suffix(')')
                        .and_then(|s| s.rsplit_once("]("))
                        .is_some_and(|(_, name)| {
                            is_handoff(&format!(".handoff/{name}"), &issue.mmdd)
                        })
            };
            let before = before.replace("\r\n", "\n");
            let after = after.replace("\r\n", "\n");
            if before
                .split('\n')
                .filter(|l| !owns(l))
                .ne(after.split('\n').filter(|l| !owns(l)))
            {
                return Err(format!("{file} 含非本期派工条目的改动"));
            }
        } else {
            crate::scan::check_table_edits(&before, &after, issue.date()?, file == catalog)
                .map_err(|e| format!("{file}：{e}，先单独处理"))?;
        }
    }
    Ok(())
}

fn stage(issue: &Issue, opts: &StageOpts) -> Result<(), String> {
    // Staging follows the rules: drifted or unreadable ones stop it here,
    // before the card spec below is allowed to fail softly.
    crate::config::for_dir(&issue.root)?;
    let rows = repo::git_status(&issue.root)?;
    if let Some((xy, p)) = rows
        .iter()
        .find(|(xy, _)| xy.contains('U') || xy == "AA" || xy == "DD")
    {
        return Err(format!("{p} 有未解决的合并冲突（{xy}），先处理"));
    }
    let plan = partition(issue, &rows);
    let roundup = match card::load_spec(&issue.images()) {
        Ok(s) => s.is_some_and(|s| s.kind == Kind::Roundup),
        Err(e) => {
            eprintln!("warn: {e}");
            false
        }
    };
    let mmdd = issue.mmdd.as_str();
    let batches = [
        Batch {
            n: 1,
            name: "仓库层",
            files: &plan.repo,
            message: message_repo(&plan.repo, mmdd, roundup),
        },
        Batch {
            n: 2,
            name: "取证存档",
            files: &plan.archive,
            message: message_archive(&plan.archive, mmdd),
        },
        Batch {
            n: 3,
            name: "本期成品",
            files: &plan.product,
            message: message_product(mmdd),
        },
    ];

    let Some(n) = opts.batch else {
        for b in &batches {
            print_batch(&issue.root, b);
        }
        print_leftovers(&plan);
        println!(
            "暂存某一批：barking stage {} --batch N --add（不会 commit，不会 push）",
            issue.rel()
        );
        return Ok(());
    };
    let batch = &batches[usize::from(n) - 1];
    print_batch(&issue.root, batch);
    if n == 3 && !plan.archive.is_empty() {
        println!(
            "warn: 取证存档先于成品提交（第②批还有 {} 个未提交文件）",
            plan.archive.len()
        );
    }
    if !opts.add {
        return Ok(());
    }
    if batch.files.is_empty() {
        return Ok(());
    }

    let staged = git_staged(&issue.root)?;
    if !staged.is_empty() {
        return Err(format!(
            "暂存区不干净，先提交或 git restore --staged 后再暂存：\n  {}",
            staged.join("\n  ")
        ));
    }
    if n == 1 {
        check_shared(issue, batch.files)?;
        let path = issue.root.join("daily-scan.md");
        let scan = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        if scan.contains(PLACEHOLDER) {
            return Err(format!(
                "daily-scan.md 仍含“{PLACEHOLDER}”占位行：推送后会污染定时检索，先按最终发布版填写"
            ));
        }
    }
    git_add(&issue.root, batch.files)?;
    let after = git_staged(&issue.root)?;
    let want: BTreeSet<&str> = batch.files.iter().map(String::as_str).collect();
    let got: BTreeSet<&str> = after.iter().map(String::as_str).collect();
    if want != got {
        let diff: Vec<&str> = want.symmetric_difference(&got).copied().collect();
        return Err(format!(
            "暂存结果与第{}批不一致：{}（已暂存的未回滚，可 git restore --staged 后重试）",
            circled(n),
            diff.join("、")
        ));
    }
    println!("已暂存第{}批 {} 个文件。", circled(n), after.len());
    println!("建议提交信息：{}", batch.message);
    println!("提交由主执行方按实际内容改写后执行；本命令不 commit、不 push。");
    Ok(())
}

/// The three batches as `(n, repo-relative files, suggested message)`, for
/// `barking ship`; the same partition and messages `stage` prints.
pub(crate) fn ship_batches(issue: &Issue) -> Result<Vec<(u8, Vec<String>, String)>, String> {
    let rows = repo::git_status(&issue.root)?;
    if let Some((xy, p)) = rows
        .iter()
        .find(|(xy, _)| xy.contains('U') || xy == "AA" || xy == "DD")
    {
        return Err(format!("{p} 有未解决的合并冲突（{xy}），先处理"));
    }
    let staged = git_staged(&issue.root)?;
    if !staged.is_empty() {
        return Err(format!(
            "暂存区不干净，先提交或 git restore --staged：\n  {}",
            staged.join("\n  ")
        ));
    }
    let plan = partition(issue, &rows);
    if !plan.others.is_empty() {
        println!(
            "warn: 另有 {} 个不属于本期的未提交改动，ship 不碰它们",
            plan.others.len()
        );
    }
    let roundup = card::load_spec(&issue.images())
        .ok()
        .flatten()
        .is_some_and(|s| s.kind == Kind::Roundup);
    let mmdd = issue.mmdd.as_str();
    Ok(vec![
        (
            1,
            plan.repo.clone(),
            message_repo(&plan.repo, mmdd, roundup),
        ),
        (
            2,
            plan.archive.clone(),
            message_archive(&plan.archive, mmdd),
        ),
        (3, plan.product.clone(), message_product(mmdd)),
    ])
}

/// Stage batch `n` exactly as `stage --batch n --add` does (same checks).
pub(crate) fn stage_batch(issue: &Issue, n: u8) -> Result<(), String> {
    stage(
        issue,
        &StageOpts {
            dir: issue.dir.clone(),
            batch: Some(n),
            add: true,
        },
    )
}

fn print_leftovers(plan: &Plan) {
    if !plan.corrections.is_empty() {
        println!(
            "CORRECTION.md 不属于三批（发布后修订单独提交）：{}",
            plan.corrections.join("、")
        );
    }
    if !plan.others.is_empty() {
        let shown: Vec<&str> = plan.others.iter().take(8).map(String::as_str).collect();
        let more = plan.others.len().saturating_sub(shown.len());
        let tail = if more > 0 {
            format!(" …另有 {more} 个")
        } else {
            String::new()
        };
        println!(
            "另有 {} 个待提交文件不属于本期，未列入三批：{}{tail}",
            plan.others.len(),
            shown.join("、")
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issue(yymm: &str, mmdd: &str) -> Issue {
        Issue {
            root: PathBuf::from("/repo"),
            dir: PathBuf::from(format!("/repo/docs/{yymm}/{mmdd}")),
            yymm: yymm.to_string(),
            mmdd: mmdd.to_string(),
        }
    }

    fn rows(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(x, p)| (x.to_string(), p.to_string()))
            .collect()
    }

    const README: &str = "\
# AI 吠点

## 内容目录

| 期次 | 正文 | 配图与上传顺序 | 来源与限制 |
|---|---|---|---|
| 2026 / 1008 | [甲](docs/2610/1008/doc_1008_publish.txt) | [配图说明](docs/2610/1008/images/README.md) | [来源入口](docs/2610/1008/sources/README.md) |
| 2026 / 1009 | [乙](docs/2610/1009/doc_1009_publish.txt) | [配图说明](docs/2610/1009/images/README.md) | [来源入口](docs/2610/1009/sources/README.md) |

## 公开归档范围

| 2026 / 1010 | 不在内容目录节里 |
";

    const SCAN: &str = "\
## 近 3 天速览已收

| 期次 | 标签 | 事实 |
|---|---|---|
| 1009 | Epoch | 据 Epoch 评测，甲 |
| 1009 | Codex | Codex 乙 |

## 已发过

| 期次 | 选题 |
|---|---|
| 1008 | 旧选题 |
| 1009 | Anthropic 越界报告（已填） |
";

    #[test]
    fn section_stops_at_next_heading() {
        let lines = section(README, "## 内容目录").unwrap();
        assert!(lines.iter().any(|l| l.starts_with("| 2026 / 1009 |")));
        assert!(!lines.iter().any(|l| l.contains("不在内容目录节里")));
        assert!(section(README, "## 不存在").is_none());
        // Heading match is exact, not a prefix: "## 已发过" must not open "## 已发过去".
        assert!(section("## 已发过去\n| 1009 |\n", "## 已发过").is_none());
    }

    #[test]
    fn markers_present() {
        let entries = [("Epoch", "据 Epoch 评测，甲"), ("Codex", "Codex 乙")];
        let p = marker_problems(README, SCAN, &issue("2610", "1009"), Kind::Main, &entries);
        assert!(p.is_empty(), "{p:?}");
    }

    #[test]
    fn markers_missing_are_each_reported() {
        let entries = [("Epoch", "据 Epoch 评测，甲"), ("新", "没写进去")];
        let p = marker_problems(README, SCAN, &issue("2610", "1010"), Kind::Main, &entries);
        assert_eq!(p.len(), 4, "{p:?}");
        assert!(p[0].contains("README.md") && p[0].contains("2026 / 1010"));
        assert!(p[1].contains("已发过") && p[1].contains("| 1010 |"));
        assert!(p[2].contains("| 1010 | Epoch | 据 Epoch 评测，甲 |"));
        assert!(p[3].contains("| 1010 | 新 | 没写进去 |"));
    }

    #[test]
    fn marker_text_must_match_verbatim() {
        // A near-miss (extra word) is not the row: the check is exact per line.
        let entries = [("Codex", "Codex 乙乙")];
        let p = marker_problems(README, SCAN, &issue("2610", "1009"), Kind::Main, &entries);
        assert_eq!(p.len(), 1);
        // And the row must sit in its own section, not elsewhere in the file.
        let scan = SCAN.replace("## 已发过", "## 其他");
        let p = marker_problems(README, &scan, &issue("2610", "1009"), Kind::Main, &[]);
        assert!(p.iter().any(|m| m.contains("缺少“## 已发过”")));
    }

    #[test]
    fn placeholder_row_fails_and_roundup_needs_no_row() {
        let scan = SCAN.replace("Anthropic 越界报告（已填）", "标题：待填（选题与口径摘要）");
        let p = marker_problems(README, &scan, &issue("2610", "1009"), Kind::Main, &[]);
        assert_eq!(p.len(), 1);
        assert!(p[0].contains("待填"));
        // 速览专帖: no 已发过 row is fine ...
        let p = marker_problems(README, SCAN, &issue("2610", "1008"), Kind::Roundup, &[]);
        assert!(p.is_empty(), "{p:?}");
        let scan = "## 已发过\n\n| 期次 | 选题 |\n|---|---|\n| 1007 | x |\n";
        let readme = README.replace("1009", "1007");
        let p = marker_problems(&readme, scan, &issue("2610", "1007"), Kind::Roundup, &[]);
        assert!(p.is_empty(), "{p:?}");
        // ... but a README row must still link to the issue's own text.
        let readme = README.replace(
            "(docs/2610/1009/doc_1009_publish.txt)",
            "(docs/2610/1008/doc_1008_publish.txt)",
        );
        let p = marker_problems(&readme, SCAN, &issue("2610", "1009"), Kind::Main, &[]);
        assert_eq!(p.len(), 1);
        assert!(p[0].contains("没有链接"));
    }

    #[test]
    fn png_listing_is_flat_and_png_only() {
        let dir = std::env::temp_dir().join(format!("barking-publish-test-{}", std::process::id()));
        let images = dir.join("images");
        fs::create_dir_all(images.join("sub")).unwrap();
        for f in ["b.png", "a.PNG", "c.jpg", "README.md", "sub/d.png"] {
            fs::write(images.join(f), b"x").unwrap();
        }
        let names: Vec<String> = top_level_pngs(&images)
            .unwrap()
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["a.PNG", "b.png"]);
        assert!(top_level_pngs(&dir.join("missing")).unwrap().is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn registered_png_is_skipped_only_on_same_hash() {
        let m = vec![("images/a.png".to_string(), 10, "abc".to_string())];
        assert!(already_registered(&m, "images/a.png", "abc"));
        assert!(!already_registered(&m, "images/a.png", "abd"));
        assert!(!already_registered(&m, "images/b.png", "abc"));
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn chunking_respects_limit_and_keeps_order() {
        let items: Vec<String> = (0..10).map(|i| format!("file-{i}")).collect();
        let chunks = chunk_by_len(&items, 30);
        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|c| !c.is_empty()));
        let joined: Vec<&String> = chunks.iter().flat_map(|c| c.iter()).collect();
        assert_eq!(joined, items.iter().collect::<Vec<_>>());
        // One oversized item still gets its own run.
        let big = vec!["x".repeat(100)];
        assert_eq!(chunk_by_len(&big, 10).len(), 1);
        assert!(chunk_by_len::<String>(&[], 10).is_empty());
    }

    #[test]
    fn candidates_drop_deleted_and_other_issues() {
        let r = rows(&[
            ("??", "docs/2610/1009/sources/a-x.txt"),
            (" D", "docs/2610/1009/sources/gone.txt"),
            ("??", "docs/2610/1008/sources/b.txt"),
            (" M", ".handoff/2026-10-09-1009-evidence.md"),
            ("??", ".claude/settings.json"),
        ]);
        let kept: Vec<String> = candidate_paths(&issue("2610", "1009"), &r)
            .into_iter()
            .collect();
        // The repo-layer files are always candidates, even when unchanged.
        assert_eq!(
            kept,
            [
                ".handoff/2026-10-09-1009-evidence.md",
                "README.md",
                "daily-scan.md",
                "docs/2610/1009/sources/a-x.txt",
            ]
        );
    }

    #[test]
    fn identity_matches_case_insensitively_without_echoing() {
        let pats = crate::identity::split(" Alice ; ;@Bob_99;");
        assert_eq!(pats, ["alice", "@bob_99"]);
        let hits = identity_hits(
            "docs/2610/1009/sources/ALICE-profile.txt",
            "ok\nhandle @BOB_99 here\nnothing\n",
            &pats,
            &[],
        );
        assert_eq!(
            hits,
            [
                Hit {
                    line: None,
                    pattern: 0
                },
                Hit {
                    line: Some(2),
                    pattern: 1
                }
            ]
        );
        assert!(identity_hits("a.txt", "clean", &pats, &[]).is_empty());
        assert!(crate::identity::split("  ;; ").is_empty());
    }

    #[test]
    fn allowed_phrases_only_mask_themselves() {
        // Placeholder fragment: a two-character pattern inside a common word.
        let pats = vec!["甲乙".to_string()];
        let allow = vec!["甲乙丙".to_string()];
        assert!(identity_hits("a.txt", "只是甲乙丙的事", &pats, &allow).is_empty());
        let hits = identity_hits("a.txt", "甲乙丙\n署名 甲乙 与 甲乙丙", &pats, &allow);
        assert_eq!(
            hits,
            [Hit {
                line: Some(2),
                pattern: 0
            }]
        );
        assert_eq!(identity_hits("a.txt", "甲乙丙", &pats, &[]).len(), 1);
        // File names are never exempted.
        assert_eq!(identity_hits("甲乙丙.txt", "", &pats, &allow).len(), 1);
        // A longer identity that runs past the allowed phrase still hits.
        let long = vec!["甲乙丙丁".to_string(), "甲乙".to_string()];
        assert_eq!(identity_hits("a.txt", "甲乙丙丁", &long, &allow).len(), 1);
        // Order and overlap of allowed phrases do not matter.
        let a1 = vec!["甲乙丙".to_string(), "甲乙丙丁甲乙".to_string()];
        let a2 = vec!["甲乙丙丁甲乙".to_string(), "甲乙丙".to_string()];
        let t = "甲乙丙丁甲乙";
        assert_eq!(
            identity_hits("a.txt", t, &pats, &a1),
            identity_hits("a.txt", t, &pats, &a2)
        );
        assert!(identity_hits("a.txt", t, &pats, &a1).is_empty());
    }

    #[test]
    fn secret_names() {
        for bad in [
            ".env",
            ".env.local",
            "docs/2610/1009/sources/cookies.json",
            "docs/2610/1009/sources/Cookies.txt",
            "docs/2610/1009/sources/storage-state.json",
            "docs/2610/1009/sources/storage-state-x.json",
            "docs/2610/1009/.playwright-cli/page.yml",
        ] {
            assert!(is_secret_name(bad), "{bad}");
        }
        for ok in [
            ".env.example",
            "docs/2610/1009/sources/a-cookies-policy.txt",
            "docs/2610/1009/sources/storage-state-notes.md",
            "docs/2610/1009/sources/envelope.txt",
        ] {
            assert!(!is_secret_name(ok), "{ok}");
        }
    }

    fn mixed_rows() -> Vec<(String, String)> {
        rows(&[
            ("??", ".claude/settings.json"),
            (" M", "README.md"),
            (" M", "daily-scan.md"),
            ("??", ".handoff/2026-10-09-1009-evidence.md"),
            ("??", ".handoff/2026-10-08-1008-evidence.md"),
            (" M", ".handoff/README.md"),
            ("??", "docs/2610/1009/doc_1009_publish.txt"),
            ("??", "docs/2610/1009/images/README.md"),
            ("??", "docs/2610/1009/images/cards.toml"),
            ("??", "docs/2610/1009/sources/README.md"),
            ("??", "docs/2610/1009/sources/fact-check.md"),
            ("??", "docs/2610/1009/sources/evidence.md"),
            ("??", "docs/2610/1009/sources/capture-log.md"),
            ("??", "docs/2610/1009/sources/evidence-a.md"),
            ("??", "docs/2610/1009/sources/capture-log-a.md"),
            ("??", "docs/2610/1009/sources/a-shot.py"),
            ("??", "docs/2610/1009/sources/a-x.txt"),
            ("??", "docs/2610/1009/sources/b-y.json"),
            ("??", "docs/2610/1009/sources/offsite.tsv"),
            ("??", "docs/2610/1009/CORRECTION.md"),
            ("??", "docs/2610/1008/sources/z.txt"),
            ("??", "docs/2610/1005/sources/c-repo-tree.json"),
        ])
    }

    #[test]
    fn docs_catalog_links_and_stages_only_the_migrated_index() {
        let mut i = issue("2610", "1009");
        i.root = std::env::temp_dir().join(format!("barking-docs-index-{}", std::process::id()));
        i.dir = i.root.join(i.rel());
        fs::create_dir_all(&i.dir).unwrap();
        fs::write(i.root.join(repo::CATALOG), "## 内容目录\n").unwrap();
        fs::write(i.publish_txt(), "乙\n正文\n").unwrap();
        let spec = toml::from_str("kind = \"main\"").unwrap();
        let index = crate::scan::wanted_rows(&i, &spec).unwrap().readme;
        assert!(index.contains("](2610/1009/doc_1009_publish.txt)") && !index.contains("](docs/"));
        let catalog = format!("## 内容目录\n{index}\n");
        assert!(marker_problems(&catalog, SCAN, &i, Kind::Main, &[]).is_empty());
        assert!(!marker_problems(README, SCAN, &i, Kind::Main, &[]).is_empty());
        let mut changes = mixed_rows();
        changes.push((" M".into(), repo::CATALOG.into()));
        let plan = partition(&i, &changes);
        assert!(plan.repo.iter().any(|p| p == repo::CATALOG));
        assert!(plan.others.iter().any(|p| p == "README.md"));
        assert!(plan.others.iter().any(|p| p == HANDOFF_INDEX));
        assert!(candidate_paths(&i, &changes).contains(repo::CATALOG));
        fs::remove_dir_all(i.root).unwrap();
    }

    #[test]
    fn partition_sorts_files_into_three_batches() {
        let plan = partition(&issue("2610", "1009"), &mixed_rows());
        assert_eq!(
            plan.repo,
            [
                ".handoff/2026-10-09-1009-evidence.md",
                ".handoff/README.md",
                "README.md",
                "daily-scan.md"
            ]
        );
        assert_eq!(
            plan.product,
            [
                "docs/2610/1009/doc_1009_publish.txt",
                "docs/2610/1009/images/README.md",
                "docs/2610/1009/images/cards.toml",
                "docs/2610/1009/sources/README.md",
                "docs/2610/1009/sources/capture-log.md",
                "docs/2610/1009/sources/evidence.md",
                "docs/2610/1009/sources/fact-check.md",
            ]
        );
        assert_eq!(
            plan.archive,
            [
                "docs/2610/1009/sources/a-shot.py",
                "docs/2610/1009/sources/a-x.txt",
                "docs/2610/1009/sources/b-y.json",
                "docs/2610/1009/sources/capture-log-a.md",
                "docs/2610/1009/sources/evidence-a.md",
                "docs/2610/1009/sources/offsite.tsv",
            ]
        );
        assert_eq!(plan.corrections, ["docs/2610/1009/CORRECTION.md"]);
        // Other issues' files, their handoff sheet and unrelated tooling stay out.
        assert_eq!(
            plan.others,
            [
                ".claude/settings.json",
                ".handoff/2026-10-08-1008-evidence.md",
                "docs/2610/1005/sources/c-repo-tree.json",
                "docs/2610/1008/sources/z.txt",
            ]
        );
    }

    #[test]
    fn partition_ignores_files_of_other_issues_with_same_names() {
        // Product-file names only count inside this issue's directory.
        let r = rows(&[
            ("??", "docs/2610/1008/doc_1008_publish.txt"),
            ("??", "docs/2610/1009/sources/doc_1008_publish.txt"),
            ("??", "docs/2610/10090/doc_1009_publish.txt"),
        ]);
        let plan = partition(&issue("2610", "1009"), &r);
        assert!(plan.product.is_empty());
        assert_eq!(
            plan.archive,
            ["docs/2610/1009/sources/doc_1008_publish.txt"]
        );
        assert_eq!(plan.others.len(), 2);
    }

    #[test]
    fn handoff_matching() {
        assert!(is_handoff(".handoff/2026-10-09-1009-evidence.md", "1009"));
        assert!(is_handoff(".handoff/2026-09-30-0930-scan.md", "0930"));
        assert!(!is_handoff(".handoff/README.md", "1009"));
        assert!(!is_handoff(".handoff/2026-10-08-1008-evidence.md", "1009"));
        assert!(!is_handoff(".handoff/2026-10-09-1009-evidence.txt", "1009"));
        assert!(!is_handoff(".handoff/sub/2026-10-09-1009-x.md", "1009"));
        assert!(!is_handoff("docs/.handoff/2026-10-09-1009-x.md", "1009"));
    }

    #[test]
    fn group_prefix_stats() {
        let files: Vec<String> = [
            "docs/2610/1009/sources/a-1.txt",
            "docs/2610/1009/sources/a-2.txt",
            "docs/2610/1009/sources/b-1.txt",
            "docs/2610/1009/sources/evidence-a.md",
            "docs/2610/1009/sources/capture-log-b.md",
            "docs/2610/1009/sources/offsite.tsv",
            "docs/2610/1009/sources/m-raw-crops.py",
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(group_stats(&files), "a- 3 个，b- 2 个，m- 1 个，其他 1 个");
        assert_eq!(
            group_of("docs/2612/1208/sources/capture-log-A.md"),
            Some('a')
        );
        assert_eq!(group_of("docs/2612/1208/sources/evidence-B.md"), Some('b'));
        assert_eq!(group_of("x/evidence-ab.md"), None);
        assert_eq!(group_of("x/evidence.md"), None);
        assert_eq!(group_of("x/-a.txt"), None);
    }

    #[test]
    fn commit_messages() {
        let plan = partition(&issue("2610", "1009"), &mixed_rows());
        assert_eq!(
            message_repo(&plan.repo, "1009", false),
            "1009：仓库层——README 期次索引、daily-scan 已发过与近 3 天速览已收、取证派工单"
        );
        assert_eq!(
            message_repo(&plan.repo, "1009", true),
            "1009：仓库层——README 期次索引、daily-scan 近 3 天速览已收、取证派工单"
        );
        assert_eq!(
            message_repo(&["README.md".to_string()], "1009", false),
            "1009：仓库层——README 期次索引"
        );
        assert_eq!(
            message_archive(&plan.archive, "1009"),
            "1009：取证存档——<待填：按组描述存档内容>、截图脚本与 offsite.tsv"
        );
        assert_eq!(
            message_archive(&["docs/2610/1009/sources/a-x.txt".to_string()], "1009"),
            "1009：取证存档——<待填：按组描述存档内容>"
        );
        assert!(
            message_product("1009").starts_with("1009：本期成品——发布正文、配图说明与 cards.toml")
        );
    }

    #[test]
    fn manifest_rows_missing_locally_are_reported() {
        let [a, b, c] = ["a", "b", "c"].map(|x| x.repeat(64));
        let manifest = format!(
            "# header\n\
images/00-cover.png\t10\t{a}\n\
sources/a-page.html\t20\t{b}\n\
images/01-shot.png\t30\t{c}\n\
images/00-cover.png\t10\t{a}\n"
        );
        let old = offsite::parse_manifest(&manifest).unwrap();
        // Partly fetched back: only the HTML original is here.
        let present = BTreeSet::from(["sources/a-page.html", "images/02-new.png"]);
        assert_eq!(
            missing_offsite(&old, &present),
            ["images/00-cover.png", "images/01-shot.png"],
            "manifest order, each path once; new local files are not missing"
        );
        // A clone with no originals at all loses every row.
        assert_eq!(missing_offsite(&old, &BTreeSet::new()).len(), 3);
        // Everything present, or no manifest yet: nothing to report.
        let all = BTreeSet::from([
            "images/00-cover.png",
            "sources/a-page.html",
            "images/01-shot.png",
        ]);
        assert!(missing_offsite(&old, &all).is_empty());
        assert!(missing_offsite(&[], &BTreeSet::new()).is_empty());
    }

    #[test]
    fn stage_args() {
        let a = |v: &[&str]| parse_stage_args(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let o = a(&["docs/2610/1009"]).unwrap();
        assert_eq!((o.batch, o.add), (None, false));
        let o = a(&["--batch", "3", "docs/2610/1009", "--add"]).unwrap();
        assert_eq!((o.batch, o.add), (Some(3), true));
        assert!(a(&[]).is_err());
        assert!(a(&["d", "--add"]).is_err(), "--add needs --batch");
        assert!(a(&["d", "--batch", "4"]).is_err());
        assert!(a(&["d", "--batch"]).is_err());
        assert!(a(&["d", "e"]).is_err());
        assert!(a(&["d", "--force"]).is_err());
    }

    #[test]
    fn ship_needs_the_gates_it_relies_on() {
        let mut rules = PublishRules::default();
        assert!(missing_ship_gates(&rules).is_empty());
        rules.steps = vec![PublishStep::Outputs];
        assert_eq!(missing_ship_gates(&rules).len(), 6);
    }

    #[test]
    fn identity_patterns_are_masked_in_paths() {
        let p = vec!["alice".to_string(), "吠点".to_string()];
        assert_eq!(mask("a/Alice-吠点.md", &p), "a/***-***.md");
        assert_eq!(mask("a/bob.md", &p), "a/bob.md");
        // Whatever detection finds, masking hides: a lower-casing that grows
        // the text, a final sigma, overlaps and a pattern spanning `/`.
        for (name, pattern) in [
            ("a/İpek.md", "İpek".to_lowercase()),
            ("a/ΝΙΚΟΣ.md", "ΝΙΚΟΣ".to_lowercase()),
            ("a/xaaay.md", "aa".to_string()),
            ("a/profile_images/123.jpg", "profile_images/123".to_string()),
        ] {
            let pats = [pattern];
            assert_eq!(identity_hits(name, "", &pats, &[]).len(), 1, "{name}");
            let shown = mask(name, &pats);
            assert!(shown.contains("***"), "{shown}");
            assert!(identity_hits(&shown, "", &pats, &[]).is_empty(), "{shown}");
        }
    }

    #[test]
    fn delivered_sizes_follow_the_kind() {
        let wide = format!("publish/{}", card::COVER_WIDE_OUT);
        assert!(check_size("publish/00-cover.png", &Job::Picked, (1086, 1448)).is_ok());
        assert!(check_size("publish/00-cover.png", &Job::Picked, (1080, 1080)).is_err());
        assert!(check_size(&wide, &Job::Picked, (1600, 681)).is_ok());
        assert!(check_size(&wide, &Job::Cover((900, 383)), (900, 383)).is_ok());
        assert!(check_size("publish/01-tldr.png", &Job::Tldr, (1086, 1448)).is_err());
    }

    #[test]
    fn an_uncommitted_barking_toml_stops_a_handover() {
        let root = std::env::temp_dir().join(format!("barking-policy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let git = |args: &[&str]| {
            let ok = Command::new("git")
                .current_dir(&root)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args)
                .status()
                .unwrap()
                .success();
            assert!(ok, "{args:?}");
        };
        git(&["init", "-q"]);
        policy_committed(&root).unwrap();
        let toml = root.join("barking.toml");
        fs::write(&toml, "# a\n").unwrap();
        assert!(policy_committed(&root).is_err());
        git(&["add", "barking.toml"]);
        assert!(policy_committed(&root).is_err());
        git(&["commit", "-qm", "t"]);
        policy_committed(&root).unwrap();
        fs::write(&toml, "# b\n").unwrap();
        assert!(policy_committed(&root).is_err());
        fs::remove_file(&toml).unwrap();
        assert!(policy_committed(&root).is_err());
        let _ = fs::remove_dir_all(&root);
    }
}
