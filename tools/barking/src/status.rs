//! `barking status <期次目录>`: which production phase an issue has reached
//! and the next command, read from the files on disk, so a fresh session can
//! resume an issue without the conversation that started it.
//!
//! Presence is checked, plus the lint error count, the publish markers
//! publish-check checks, and git state. Reviews are never marked done here:
//! a report file proves a run, not a pass, so they show as “待确认” and the
//! executor reads the verdict in `sources/fact-check.md`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use crate::lint::{self, Level};
use crate::repo::{self, Issue};

const USAGE: &str = "用法：barking status <期次目录>";
/// Repository-level files of batch 1 (publish.md 提交约定).
const SHARED: [&str; 3] = ["README.md", "daily-scan.md", ".handoff"];

/// What the disk says about one issue. Gathered once, judged by [`steps`].
#[derive(Default)]
struct Facts {
    /// File name of the latest brief in `.handoff/`, if any.
    brief: Option<String>,
    /// The brief still has placeholders or “待填”.
    brief_unfilled: bool,
    /// Evidence groups named in the brief, and whether each delivered.
    groups: Vec<(char, bool)>,
    /// Draft files (relative to the issue) and whether each exists.
    draft: Vec<(String, bool)>,
    style_review: bool,
    /// Local review reports whose prompt names this issue directory.
    reverse_reports: usize,
    visual_reports: usize,
    cover: bool,
    /// The repository's layout has no cover (`[cards] cover = "none"`).
    no_cover: bool,
    /// The cover is not on disk but recorded in offsite.tsv.
    cover_offsite: bool,
    /// `cards.toml` exists.
    card_spec: bool,
    /// Card outputs (relative to `images/`) neither on disk nor in offsite.tsv.
    cards_missing: Vec<String>,
    /// Card outputs only recorded in offsite.tsv (not on this disk).
    cards_offsite: usize,
    lint_errors: usize,
    /// publish-check's marker problems (README index, 已发过, 速览已收).
    marker_problems: Vec<String>,
    /// Uncommitted paths under the issue directory and in the shared files.
    dirty: usize,
    shared_dirty: usize,
    /// Commits touching the issue directory, and how many are not on the
    /// local `origin/main` tracking ref.
    commits: usize,
    unpushed: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Done,
    Todo,
    /// Something exists but only the executor can judge it.
    Confirm,
}

struct Step {
    name: &'static str,
    state: State,
    detail: String,
    next: String,
}

pub fn run(args: &[String]) -> ExitCode {
    let [dir] = args else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    match report(Path::new(dir)) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

fn report(dir: &Path) -> Result<String, String> {
    let issue = Issue::resolve(dir)?;
    let facts = gather(&issue)?;
    let rel = issue.rel();
    let mut out = format!("{} · {rel}", issue.mmdd);
    if let Ok(t) = issue.title()
        && !t.is_empty()
    {
        out.push_str(&format!(" · {t}"));
    }
    out.push('\n');
    let steps = steps(&facts, &rel, &issue.mmdd);
    let width = steps.iter().map(|s| cols(s.name)).max().unwrap_or(0);
    for s in &steps {
        let pad = " ".repeat(width - cols(s.name));
        let mark = match s.state {
            State::Done => "✓",
            State::Todo => "✗",
            State::Confirm => "?",
        };
        out.push_str(&format!("{mark} {}{pad}  {}\n", s.name, s.detail));
    }
    let confirm: Vec<&str> = steps
        .iter()
        .filter(|s| s.state == State::Confirm)
        .map(|s| s.name)
        .collect();
    match steps.iter().find(|s| s.state == State::Todo) {
        Some(s) => out.push_str(&format!("\n下一步（{}）：{}\n", s.name, s.next)),
        None => out.push_str("\n没有未做的步骤：本期已提交，本地 origin/main 已含全部提交。\n"),
    }
    if !confirm.is_empty() {
        out.push_str(&format!(
            "待确认（工具不判断；复核看 sources/fact-check.md 的结论，发布标记对已推送期次多半是速览行已按期移出）：{}\n",
            confirm.join("、")
        ));
    }
    out.push_str("（origin/main 是本地跟踪引用，本命令不 fetch；OpenList 上传与远端核对以 barking ship / offsite 的回执为准。）\n");
    Ok(out)
}

fn list_dir(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok()?.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default()
}

fn gather(issue: &Issue) -> Result<Facts, String> {
    let mut f = Facts::default();
    let rel = issue.rel();
    let sources = list_dir(&issue.sources());
    let has_source = |name: &str| sources.iter().any(|n| n.eq_ignore_ascii_case(name));

    if let Ok(path) = crate::handoff::latest_brief(&issue.root, &issue.mmdd) {
        f.brief = path.file_name().and_then(|n| n.to_str()).map(String::from);
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .replace("\r\n", "\n");
        f.brief_unfilled =
            text.contains("{TOPIC}") || text.contains("{GROUP}") || text.contains("待填");
        if let Ok((_, groups)) = crate::handoff::split_brief(&text) {
            f.groups = groups
                .iter()
                .map(|(l, _)| (*l, has_source(&format!("evidence-{l}.md"))))
                .collect();
        }
    }

    let txt = format!("doc_{}_publish.txt", issue.mmdd);
    f.draft = vec![
        (txt.clone(), issue.dir.join(&txt).is_file()),
        ("sources/titles.md".into(), has_source("titles.md")),
        ("sources/fact-check.md".into(), has_source("fact-check.md")),
    ];
    f.style_review = has_source("style-review.md");

    // Reports live in $TMPDIR/barking-review/<MMDD>/, shared by every year's
    // issue of that MMDD; count only those whose prompt names this issue.
    // The same repository's name as `review` uses, so they meet.
    let work = crate::config::for_issue(&issue.dir)
        .map(|c| c.scratch("review"))
        .unwrap_or_else(|_| crate::config::scratch("review"))
        .join(&issue.mmdd);
    let names = list_dir(&work);
    let count = |mode: &str| {
        names
            .iter()
            .filter(|n| n.starts_with(&format!("{mode}-report")) && n.ends_with(".md"))
            .filter(|n| {
                let prompt = n.replacen("-report", "-prompt", 1);
                fs::read_to_string(work.join(prompt)).is_ok_and(|p| p.contains(&rel))
            })
            .count()
    };
    f.reverse_reports = count("reverse");
    f.visual_reports = count("visual");

    let images = issue.images();
    let offsite = offsite_paths(&issue.sources().join("offsite.tsv"));
    f.no_cover = crate::config::for_dir(&issue.root)?.cards().cover == crate::config::Cover::None;
    let covers = ["publish/00-cover.png", "00-cover.png"];
    f.cover = covers.iter().any(|c| images.join(c).is_file());
    f.cover_offsite = !f.cover
        && covers
            .iter()
            .any(|c| offsite.contains(&format!("images/{c}")));
    if let Some(spec) = crate::card::load_spec(&images)? {
        f.card_spec = true;
        for (out, _) in spec.items() {
            let name = out.rsplit('/').next().unwrap_or(&out);
            if name.starts_with("00-cover") {
                continue; // the cover is its own step
            }
            if images.join(&out).is_file() {
                continue;
            }
            if offsite.contains(&format!("images/{out}")) {
                f.cards_offsite += 1;
            } else {
                f.cards_missing.push(out);
            }
        }
    }

    f.lint_errors = lint::lint_issue(&issue.dir)
        .iter()
        .filter(|x| matches!(x.level, Level::Error))
        .count();
    f.marker_problems = crate::publish::read_markers(issue)?;

    let git = |args: &[&str]| repo::git(&issue.root, args);
    let porcelain = |paths: &[&str]| -> Result<usize, String> {
        let mut args = vec!["--no-optional-locks", "status", "--porcelain", "--"];
        args.extend_from_slice(paths);
        Ok(git(&args)?.lines().filter(|l| !l.trim().is_empty()).count())
    };
    f.dirty = porcelain(&[&rel])?;
    f.shared_dirty = porcelain(&SHARED)?;
    f.commits = count_out(&git(&["rev-list", "--count", "HEAD", "--", &rel])?);
    // No origin/main (clone without remote): count every commit as unpushed.
    f.unpushed = git(&["rev-list", "--count", "origin/main..HEAD", "--", &rel])
        .map(|s| count_out(&s))
        .unwrap_or(f.commits);
    Ok(f)
}

/// First column of `sources/offsite.tsv` (paths relative to the issue).
fn offsite_paths(path: &Path) -> BTreeSet<String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split('\t').next())
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

/// Terminal columns: CJK and other non-ASCII characters take two.
fn cols(s: &str) -> usize {
    s.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum()
}

fn count_out(s: &str) -> usize {
    s.trim().parse().unwrap_or(0)
}

fn state(done: bool) -> State {
    if done { State::Done } else { State::Todo }
}

/// The phases of harness.md §6 in order, judged from `f`.
fn steps(f: &Facts, rel: &str, mmdd: &str) -> Vec<Step> {
    let review = |mode: &str| {
        format!(
            "barking review {rel} --{mode} --reviewer codex|claude --executor <本家族> --run（须与主执行方异家族；Gemini/DeepSeek 用 --reviewer print-only 生成提示词）"
        )
    };
    let shipped = f.dirty == 0 && f.shared_dirty == 0 && f.commits > 0 && f.unpushed == 0;
    let mut out = Vec::new();

    out.push(match &f.brief {
        None => Step {
            name: "派工单",
            state: State::Todo,
            detail: format!("没有 .handoff/*-{mmdd}-evidence.md"),
            next: format!(
                "barking dedup \"关键词;别名\" … 定选题，再 barking handoff {rel} --groups \"A=主题1,B=主题2,C=速览\""
            ),
        },
        Some(name) if f.brief_unfilled => Step {
            name: "派工单",
            state: State::Todo,
            detail: format!(".handoff/{name} 还有占位符或“待填”"),
            next: format!(
                "填好 .handoff/{name} 各组“已知情况”与取证清单，再 barking handoff {rel} --slices"
            ),
        },
        Some(name) => Step {
            name: "派工单",
            state: State::Done,
            detail: format!(".handoff/{name}"),
            next: String::new(),
        },
    });

    let missing: Vec<String> = f
        .groups
        .iter()
        .filter(|(_, ok)| !ok)
        .map(|(l, _)| l.to_string())
        .collect();
    let all: Vec<String> = f.groups.iter().map(|(l, _)| l.to_string()).collect();
    out.push(Step {
        name: "取证",
        state: state(!f.groups.is_empty() && missing.is_empty()),
        detail: if f.groups.is_empty() {
            "派工单里没有分组".into()
        } else if missing.is_empty() {
            format!("{} 组都已交付 evidence-*.md", all.join(" "))
        } else {
            format!("{} 组未交付 sources/evidence-<组>.md", missing.join(" "))
        },
        next: format!(
            "barking handoff {rel} --slices 后按组派工；等 {} 组交付",
            if missing.is_empty() {
                all.join(" ")
            } else {
                missing.join(" ")
            }
        ),
    });

    let missing_draft: Vec<&str> = f
        .draft
        .iter()
        .filter(|(_, ok)| !ok)
        .map(|(n, _)| n.as_str())
        .collect();
    let drafted = !f.draft.is_empty() && missing_draft.is_empty();
    out.push(Step {
        name: "起草",
        state: state(drafted),
        detail: if drafted {
            "正文、标题候选、fact-check 都在".into()
        } else {
            format!("缺 {}", missing_draft.join("、"))
        },
        next: format!("起草 {}", missing_draft.join("、")),
    });

    out.push(Step {
        name: "读者稿检查",
        state: state(f.style_review),
        detail: if f.style_review {
            "sources/style-review.md"
        } else {
            "没有 sources/style-review.md"
        }
        .into(),
        next: review("style"),
    });

    // A report proves a run, not a pass. Without a local report, an issue
    // already shipped was reviewed elsewhere or before a reboot.
    let review_step = |name: &'static str, n: usize, mode: &str| Step {
        name,
        state: if n > 0 || shipped {
            State::Confirm
        } else {
            State::Todo
        },
        detail: if n > 0 {
            format!("本机报告 {n} 份")
        } else if shipped {
            "本机没有报告（本期已推送，看 fact-check.md 记录）".into()
        } else {
            "本机没有报告".into()
        },
        next: review(mode),
    };
    out.push(review_step("反向核验", f.reverse_reports, "reverse"));

    if !f.no_cover {
        out.push(Step {
            name: "封面",
            state: state(f.cover || f.cover_offsite),
            detail: if f.cover {
                "00-cover.png 在"
            } else if f.cover_offsite {
                "只在 offsite.tsv（需要时从 OpenList 取回）"
            } else {
                "没有 images/publish/00-cover.png"
            }
            .into(),
            next: format!(
                "barking cover-draw {rel}，按 templates/codex-cover.md 生图，cover-compare 验收后复制为 images/publish/00-cover.png"
            ),
        });
    }

    let cards_ok = f.card_spec && f.cards_missing.is_empty();
    out.push(Step {
        name: "卡片",
        state: state(cards_ok),
        detail: if !f.card_spec {
            "没有 images/cards.toml".into()
        } else if !f.cards_missing.is_empty() {
            let head: Vec<&str> = f.cards_missing.iter().take(3).map(String::as_str).collect();
            format!(
                "缺 {} 张：{}{}",
                f.cards_missing.len(),
                head.join("、"),
                if f.cards_missing.len() > 3 { "…" } else { "" }
            )
        } else if f.cards_offsite > 0 {
            format!(
                "都在（其中 {} 张只在 offsite.tsv，需要时从 OpenList 取回）",
                f.cards_offsite
            )
        } else {
            "cards.toml 列出的卡片都在".into()
        },
        next: format!("写好 images/cards.toml 后 barking card {rel}（预检加 --check）"),
    });

    out.push(review_step("视觉复核", f.visual_reports, "visual"));

    out.push(Step {
        name: "lint",
        state: state(f.lint_errors == 0),
        detail: format!("{} 个错误", f.lint_errors),
        next: format!("barking lint {rel}，改到 0 个错误"),
    });

    out.push(Step {
        name: "发布标记",
        // “近 3 天速览已收” rows roll off after a few days, so on an issue
        // already shipped a missing row is history, not a step to redo.
        state: if f.marker_problems.is_empty() {
            State::Done
        } else if shipped {
            State::Confirm
        } else {
            State::Todo
        },
        detail: match f.marker_problems.first() {
            None => "README 索引、已发过与速览已收都齐".into(),
            Some(p) if f.marker_problems.len() > 1 => {
                format!("{p}（另有 {} 项）", f.marker_problems.len() - 1)
            }
            Some(p) => p.clone(),
        },
        next: format!(
            "barking scan-rows {rel}，手写“已发过”摘要替换“待填”，再 barking publish-check {rel}"
        ),
    });

    out.push(Step {
        name: "提交推送",
        state: state(shipped),
        detail: format!(
            "期次目录未提交 {} 项，仓库层文件未提交 {} 项，本期提交 {} 个，未推送 {} 个",
            f.dirty, f.shared_dirty, f.commits, f.unpushed
        ),
        next: format!("barking ship {rel}（先预演，再加 --go）"),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn states(f: &Facts) -> Vec<(&'static str, State)> {
        steps(f, "docs/2612/1208", "1208")
            .into_iter()
            .map(|s| (s.name, s.state))
            .collect()
    }

    fn finished() -> Facts {
        Facts {
            brief: Some("x".into()),
            groups: vec![('A', true)],
            draft: vec![("doc_1208_publish.txt".into(), true)],
            style_review: true,
            reverse_reports: 2,
            visual_reports: 1,
            cover: true,
            card_spec: true,
            commits: 3,
            ..Facts::default()
        }
    }

    #[test]
    fn empty_issue_starts_at_handoff() {
        let f = Facts {
            marker_problems: vec!["README.md 内容目录没有行".into()],
            ..Facts::default()
        };
        let s = steps(&f, "docs/2612/1208", "1208");
        assert!(s.iter().all(|x| x.state == State::Todo || x.name == "lint"));
        assert_eq!(s[0].name, "派工单");
        assert!(s[0].next.contains("barking dedup") && s[0].next.contains("--groups"));
    }

    #[test]
    fn unfilled_brief_and_missing_groups() {
        let f = Facts {
            brief: Some("2026-12-09-1208-evidence.md".into()),
            brief_unfilled: true,
            groups: vec![('A', true), ('B', false)],
            ..Facts::default()
        };
        let s = steps(&f, "docs/2612/1208", "1208");
        assert!(s[0].state == State::Todo && s[0].detail.contains("待填"));
        assert!(s[1].state == State::Todo && s[1].detail.starts_with("B 组"));
        assert!(s[1].next.contains("等 B 组"));
    }

    #[test]
    fn reviews_are_never_done_only_confirm() {
        let st = states(&finished());
        assert!(st.contains(&("反向核验", State::Confirm)));
        assert!(st.contains(&("视觉复核", State::Confirm)));
        assert!(st.iter().all(|(_, s)| *s != State::Todo));
        // Shipped elsewhere: no local report is not a reason to rerun.
        let gone = Facts {
            reverse_reports: 0,
            visual_reports: 0,
            ..finished()
        };
        assert!(states(&gone).contains(&("反向核验", State::Confirm)));
        // Not shipped and no report: the review is to do.
        let fresh = Facts {
            unpushed: 1,
            ..gone
        };
        assert!(states(&fresh).contains(&("反向核验", State::Todo)));
    }

    #[test]
    fn markers_cards_and_shared_files_block_completion() {
        let marker = Facts {
            marker_problems: vec!["daily-scan.md“已发过”仍含“待填”".into()],
            unpushed: 1,
            ..finished()
        };
        assert!(states(&marker).contains(&("发布标记", State::Todo)));
        let card = Facts {
            cards_missing: vec!["publish/01-tldr.png".into()],
            ..finished()
        };
        assert!(states(&card).contains(&("卡片", State::Todo)));
        let shared = Facts {
            shared_dirty: 1,
            ..finished()
        };
        assert!(states(&shared).contains(&("提交推送", State::Todo)));
    }

    #[test]
    fn offsite_first_column() {
        let dir = std::env::temp_dir().join(format!("barking-status-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let tsv = dir.join("offsite.tsv");
        fs::write(&tsv, "images/publish/01-tldr.png\t10\tab\n\n").unwrap();
        assert!(offsite_paths(&tsv).contains("images/publish/01-tldr.png"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_layout_without_a_cover_has_no_cover_step() {
        let f = Facts {
            no_cover: true,
            cover: false,
            ..finished()
        };
        assert!(states(&f).iter().all(|(name, _)| *name != "封面"));
        assert!(states(&finished()).iter().any(|(name, _)| *name == "封面"));
    }
}
