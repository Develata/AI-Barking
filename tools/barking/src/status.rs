//! `barking status <期次目录>`: which production phase an issue has reached
//! and the next command, read from the files on disk, so a fresh session can
//! resume an issue without the conversation that started it.
//!
//! Only presence is checked (plus the lint error count and git state); whether
//! a review's findings were adopted stays with the executor.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use crate::lint::{self, Level};
use crate::repo::{self, Issue};

const USAGE: &str = "用法：barking status <期次目录>";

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
    reverse_reports: usize,
    visual_reports: usize,
    cover: bool,
    cards: bool,
    lint_errors: usize,
    in_ledger: bool,
    /// Uncommitted paths under the issue directory.
    dirty: usize,
    /// Commits touching the issue directory, and how many are not on origin/main.
    commits: usize,
    unpushed: usize,
}

struct Step {
    name: &'static str,
    done: bool,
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
    let width = steps
        .iter()
        .map(|s| cols(s.name))
        .max()
        .unwrap_or(0);
    for s in &steps {
        let pad = " ".repeat(width - cols(s.name));
        out.push_str(&format!(
            "{} {}{pad}  {}\n",
            if s.done { "✓" } else { "✗" },
            s.name,
            s.detail
        ));
    }
    match steps.iter().find(|s| !s.done) {
        Some(s) => out.push_str(&format!("\n下一步（{}）：{}\n", s.name, s.next)),
        None => out.push_str("\n各步都已完成：本期已提交并推送。\n"),
    }
    out.push_str("（只看文件在不在、lint 结果与 git 状态，不判断复核意见是否已采纳；复核报告在本机临时目录，换过机器以 sources/README.md 的记录为准。）\n");
    Ok(out)
}

fn gather(issue: &Issue) -> Result<Facts, String> {
    let mut f = Facts::default();
    let sources: Vec<String> = fs::read_dir(issue.sources())
        .map(|rd| {
            rd.filter_map(|e| e.ok()?.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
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

    let work = std::env::temp_dir()
        .join("barking-review")
        .join(&issue.mmdd);
    let reports: Vec<String> = fs::read_dir(&work)
        .map(|rd| {
            rd.filter_map(|e| e.ok()?.file_name().into_string().ok())
                .collect()
        })
        .unwrap_or_default();
    let count = |prefix: &str| {
        reports
            .iter()
            .filter(|n| n.starts_with(prefix) && n.ends_with(".md"))
            .count()
    };
    f.reverse_reports = count("reverse-report");
    f.visual_reports = count("visual-report");

    let images = issue.images();
    let publish = images.join("publish");
    f.cover = publish.join("00-cover.png").is_file() || images.join("00-cover.png").is_file();
    let pngs = fs::read_dir(&publish)
        .map(|rd| {
            rd.filter_map(|e| e.ok()?.file_name().into_string().ok())
                .filter(|n| n.ends_with(".png") && n != "00-cover.png")
                .count()
        })
        .unwrap_or(0);
    f.cards = images.join("cards.toml").is_file() && pngs > 0;

    f.lint_errors = lint::lint_issue(&issue.dir)
        .iter()
        .filter(|x| matches!(x.level, Level::Error))
        .count();

    let scan = fs::read_to_string(issue.root.join("daily-scan.md")).unwrap_or_default();
    f.in_ledger = crate::dedup::ledger_rows(&scan, "已发过")
        .iter()
        .any(|row| first_cell(row) == Some(issue.mmdd.as_str()));

    let rel = issue.rel();
    let git = |args: &[&str]| repo::git(&issue.root, args);
    f.dirty = git(&["status", "--porcelain", "--", &rel])?
        .lines()
        .filter(|l| !l.trim().is_empty())
        .count();
    f.commits = count_out(&git(&["rev-list", "--count", "HEAD", "--", &rel])?);
    // No origin/main (fresh clone without remote): count every commit as unpushed.
    f.unpushed = git(&["rev-list", "--count", "origin/main..HEAD", "--", &rel])
        .map(|s| count_out(&s))
        .unwrap_or(f.commits);
    Ok(f)
}

/// Terminal columns: CJK and other non-ASCII characters take two.
fn cols(s: &str) -> usize {
    s.chars().map(|c| if c.is_ascii() { 1 } else { 2 }).sum()
}

fn count_out(s: &str) -> usize {
    s.trim().parse().unwrap_or(0)
}

fn first_cell(row: &str) -> Option<&str> {
    row.trim()
        .strip_prefix('|')
        .and_then(|r| r.split('|').next())
        .map(str::trim)
}

/// The phases of harness.md §6 in order, judged from `f`.
fn steps(f: &Facts, rel: &str, mmdd: &str) -> Vec<Step> {
    let review = |mode: &str| format!("barking review {rel} --{mode} --reviewer <异家族>");
    let mut out = Vec::new();

    out.push(match &f.brief {
        None => Step {
            name: "派工单",
            done: false,
            detail: "没有 .handoff/*-".to_string() + mmdd + "-evidence.md",
            next: format!("barking dedup \"关键词;别名\" … 定选题，再 barking handoff {rel}"),
        },
        Some(name) if f.brief_unfilled => Step {
            name: "派工单",
            done: false,
            detail: format!(".handoff/{name} 还有占位符或“待填”"),
            next: format!(
                "填好 .handoff/{name} 各组“已知情况”与取证清单，再 barking handoff {rel} --slices"
            ),
        },
        Some(name) => Step {
            name: "派工单",
            done: true,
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
        done: !f.groups.is_empty() && missing.is_empty(),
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
    out.push(Step {
        name: "起草",
        done: !f.draft.is_empty() && missing_draft.is_empty(),
        detail: if !f.draft.is_empty() && missing_draft.is_empty() {
            "正文、标题候选、fact-check 都在".into()
        } else {
            format!("缺 {}", missing_draft.join("、"))
        },
        next: format!("起草 {}", missing_draft.join("、")),
    });

    out.push(Step {
        name: "读者稿检查",
        done: f.style_review,
        detail: if f.style_review {
            "sources/style-review.md"
        } else {
            "没有 sources/style-review.md"
        }
        .into(),
        next: review("style"),
    });

    out.push(Step {
        name: "反向核验",
        done: f.reverse_reports > 0,
        detail: format!("本机报告 {} 份", f.reverse_reports),
        next: review("reverse"),
    });

    out.push(Step {
        name: "封面",
        done: f.cover,
        detail: if f.cover { "00-cover.png 在" } else { "没有 images/publish/00-cover.png" }.into(),
        next: format!("barking cover-draw {rel}，按 templates/codex-cover.md 生图后复制为 images/publish/00-cover.png"),
    });

    out.push(Step {
        name: "卡片",
        done: f.cards,
        detail: if f.cards {
            "cards.toml 与 publish/ 卡片都在"
        } else {
            "缺 images/cards.toml 或 publish/ 下的卡片"
        }
        .into(),
        next: format!("写 images/cards.toml 后 barking card {rel}"),
    });

    out.push(Step {
        name: "视觉复核",
        done: f.visual_reports > 0,
        detail: format!("本机报告 {} 份", f.visual_reports),
        next: review("visual"),
    });

    out.push(Step {
        name: "lint",
        done: f.lint_errors == 0,
        detail: format!("{} 个错误", f.lint_errors),
        next: format!("barking lint {rel}，改到 0 个错误"),
    });

    out.push(Step {
        name: "已发过",
        done: f.in_ledger,
        detail: if f.in_ledger {
            "daily-scan.md 已有本期行"
        } else {
            "daily-scan.md“已发过”没有本期行"
        }
        .into(),
        next: format!("barking scan-rows {rel}，再手写“已发过”摘要"),
    });

    let shipped = f.dirty == 0 && f.commits > 0 && f.unpushed == 0;
    out.push(Step {
        name: "提交推送",
        done: shipped,
        detail: format!(
            "未提交 {} 项，本期提交 {} 个，未推送 {} 个",
            f.dirty, f.commits, f.unpushed
        ),
        next: format!("barking ship {rel}（先预演，再加 --go）"),
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn done(f: &Facts) -> Vec<(&'static str, bool)> {
        steps(f, "docs/2612/1208", "1208")
            .into_iter()
            .map(|s| (s.name, s.done))
            .collect()
    }

    #[test]
    fn empty_issue_starts_at_handoff() {
        let f = Facts::default();
        let s = steps(&f, "docs/2612/1208", "1208");
        assert!(s.iter().all(|x| !x.done || x.name == "lint"));
        assert_eq!(s.iter().find(|x| !x.done).unwrap().name, "派工单");
        assert!(s[0].next.contains("barking dedup"));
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
        assert!(!s[0].done && s[0].detail.contains("待填"));
        assert!(!s[1].done && s[1].detail.starts_with("B 组"));
        assert!(s[1].next.contains("等 B 组"));
    }

    #[test]
    fn finished_issue_is_all_done() {
        let f = Facts {
            brief: Some("x".into()),
            groups: vec![('A', true)],
            draft: vec![("doc_1208_publish.txt".into(), true)],
            style_review: true,
            reverse_reports: 2,
            visual_reports: 1,
            cover: true,
            cards: true,
            in_ledger: true,
            commits: 3,
            ..Facts::default()
        };
        assert!(done(&f).iter().all(|(_, d)| *d));
        let unpushed = Facts { unpushed: 1, ..f };
        assert_eq!(done(&unpushed).last(), Some(&("提交推送", false)));
    }

    #[test]
    fn ledger_first_cell() {
        assert_eq!(first_cell("| 1205 | 标题 | x |"), Some("1205"));
        assert_eq!(first_cell("no table"), None);
    }
}
