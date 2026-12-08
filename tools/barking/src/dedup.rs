//! `barking dedup`: the next issue number and a keyword check of topic
//! candidates against what was already published, so the executor never
//! reads the whole of `daily-scan.md` (100+ KB, mostly the 已发过 ledger)
//! into its context. Matching is plain case-insensitive substring search;
//! judging whether a hit is really the same story stays with the executor.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use crate::repo::{Date, Issue};

const USAGE: &str = "用法：barking dedup [候选...]\n  每个候选是一组关键词，用 ; 分隔（任一命中即列出），如 \"Meta;Mini-Frontier\" \"Vidu\"\n  总是先打印新期号与目录";
/// Hits listed per candidate; the rest are counted.
const MAX_HITS: usize = 8;
/// Characters of a hit row shown.
const ROW_CHARS: usize = 140;
const LEDGERS: [&str; 2] = ["已发过", "近 3 天速览已收"];

/// One searchable line: where it came from and its text.
struct Entry {
    source: String,
    text: String,
}

/// Table rows of a `## title` section whose first cell is a 4-digit issue.
pub(crate) fn ledger_rows(scan: &str, title: &str) -> Vec<String> {
    let mut inside = false;
    let mut out = Vec::new();
    for line in scan.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            inside = h.trim() == title;
            continue;
        }
        if !inside {
            continue;
        }
        let first = line
            .trim()
            .strip_prefix('|')
            .and_then(|r| r.split('|').next())
            .map(str::trim);
        if first.is_some_and(|c| c.len() == 4 && c.bytes().all(|b| b.is_ascii_digit())) {
            out.push(line.trim().to_string());
        }
    }
    out
}

/// `terms` split on `;`/`；`, lower-cased, empty ones dropped.
fn terms(arg: &str) -> Vec<String> {
    arg.split([';', '；'])
        .map(|t| t.trim().to_lowercase())
        .filter(|t| !t.is_empty())
        .collect()
}

fn clip(s: &str) -> String {
    let n = s.chars().count();
    if n <= ROW_CHARS {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(ROW_CHARS).collect::<String>())
    }
}

fn hits<'a>(entries: &'a [Entry], terms: &[String]) -> Vec<&'a Entry> {
    entries
        .iter()
        .filter(|e| {
            let t = e.text.to_lowercase();
            terms.iter().any(|w| t.contains(w.as_str()))
        })
        .collect()
}

/// The day after the latest issue, as `(YYMM, MMDD)`.
fn next_issue(latest: Date) -> (String, String) {
    let d = latest.plus_days(1);
    (format!("{:02}{:02}", d.y % 100, d.m), d.mmdd())
}

pub fn run(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a.starts_with("--")) {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let root = match crate::repo_root() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    match dedup(&root, args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn dedup(root: &Path, args: &[String]) -> Result<(), String> {
    let issues = Issue::all(root)?;
    let latest = issues
        .iter()
        .filter_map(|i| i.date().ok().map(|d| (d, i)))
        .max_by_key(|(d, _)| d.days())
        .ok_or("docs/ 下没有期次")?;
    let (yymm, mmdd) = next_issue(latest.0);
    println!(
        "最新一期 {}；新期号 {mmdd}，目录 docs/{yymm}/{mmdd}",
        latest.1.mmdd
    );
    if args.is_empty() {
        return Ok(());
    }

    let scan_path = root.join("daily-scan.md");
    let scan =
        fs::read_to_string(&scan_path).map_err(|e| format!("{}: {e}", scan_path.display()))?;
    let mut entries = Vec::new();
    for title in LEDGERS {
        for row in ledger_rows(&scan, title) {
            entries.push(Entry {
                source: title.to_string(),
                text: row,
            });
        }
    }
    for i in &issues {
        if let Ok(t) = i.title() {
            entries.push(Entry {
                source: format!("{} 标题", i.mmdd),
                text: t,
            });
        }
    }
    println!(
        "比对范围：已发过、近 3 天速览已收与各期标题，共 {} 行",
        entries.len()
    );
    for arg in args {
        let ts = terms(arg);
        if ts.is_empty() {
            continue;
        }
        let found = hits(&entries, &ts);
        println!("\n== {arg}：{} 处", found.len());
        for e in found.iter().take(MAX_HITS) {
            println!("  [{}] {}", e.source, clip(&e.text));
        }
        if found.len() > MAX_HITS {
            println!("  …另有 {} 处，换更具体的关键词", found.len() - MAX_HITS);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCAN: &str = "## 1. 先确定时间\n| 0101 | 不是账本 |\n## 近 3 天速览已收\n\n| 期次 | 标签 | 事实 |\n|---|---|---|\n| 1207 | 模型 | Vidu 出新版 |\n## 已发过\n\n| 期次 | 选题 |\n|---|---|\n| 1205 | 加密联合声明 |\n| 1206 | OpenRouter 会话成本 |\n";

    #[test]
    fn only_ledger_rows_are_searched() {
        assert_eq!(ledger_rows(SCAN, "已发过").len(), 2);
        assert_eq!(
            ledger_rows(SCAN, "近 3 天速览已收"),
            ["| 1207 | 模型 | Vidu 出新版 |"]
        );
        assert!(ledger_rows(SCAN, "1. 先确定时间").len() == 1);
    }

    #[test]
    fn terms_match_case_insensitively() {
        let entries: Vec<Entry> = ledger_rows(SCAN, "已发过")
            .into_iter()
            .map(|text| Entry {
                source: "已发过".into(),
                text,
            })
            .collect();
        assert_eq!(terms(" OpenRouter；x ; "), ["openrouter", "x"]);
        assert_eq!(hits(&entries, &terms("openrouter")).len(), 1);
        assert!(hits(&entries, &terms("Nvidia")).is_empty());
    }

    #[test]
    fn next_issue_rolls_over_months_and_years() {
        let d = |y, m, day| Date::new(y, m, day).unwrap();
        assert_eq!(next_issue(d(2026, 12, 7)), ("2612".into(), "1208".into()));
        assert_eq!(next_issue(d(2026, 10, 31)), ("2611".into(), "1101".into()));
        assert_eq!(next_issue(d(2026, 12, 31)), ("2701".into(), "0101".into()));
    }
}
