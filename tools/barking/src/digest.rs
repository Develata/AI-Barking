//! `barking digest`: one group's evidence as a short index, so the main
//! executor reads where things are instead of whole archives.
//!
//! It joins `sources/<g>-fetch-log.jsonl` (the latest entry per name) with
//! the group's text archives `sources/<g>-*.txt`, and for each search term
//! lists the lines that contain it (at most [`PER_FILE`] per file, cut to a
//! window around the hit). The result goes to stdout and to
//! `sources/<g>-digest.md`, which is derived and rewritten on every run.
//!
//! It is an index, not evidence: a term with no hit may still be in the
//! original (a PDF figure, a script-rendered page, other wording). Before
//! writing "原文没有", search the full text and open the original.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::Value;

use crate::repo::{self, Issue};

const USAGE: &str = "\
用法：barking digest <期次目录> <组前缀> [\"词;别名\"]... [--width 60] [--brief]
  把本组 sources/<组前缀>-fetch-log.jsonl 与 sources/<组前缀>-*.txt 汇成索引：各来源的结果与网址，
  每个词（; 分隔的别名任一命中即算）在各文本里命中的行（每个文件至多 3 处，命中处前后各 --width 个字）。
  完整索引写 sources/<组前缀>-digest.md。--brief 只回显路径和统计。没命中时回全文与原件核对。";

/// Hits listed per file and term.
const PER_FILE: usize = 3;
pub(crate) const DEFAULT_WIDTH: usize = 60;

#[derive(Debug, PartialEq)]
struct Opts {
    issue: PathBuf,
    group: String,
    terms: Vec<Vec<String>>,
    width: usize,
    brief: bool,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut pos = Vec::new();
    let mut width = DEFAULT_WIDTH;
    let mut brief = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--brief" => brief = true,
            "--width" => {
                width = it
                    .next()
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|w| (10..=400).contains(w))
                    .ok_or("--width 须为 10–400 的整数")?;
            }
            s if s.starts_with("--") => return Err(format!("未知选项 {s}")),
            _ => pos.push(a.clone()),
        }
    }
    if pos.len() < 2 {
        return Err("缺少期次目录或组前缀".into());
    }
    let group = pos[1].clone();
    if group.is_empty()
        || !group
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err(format!("组前缀只允许小写字母、数字与 -，收到「{group}」"));
    }
    let mut terms = Vec::new();
    for raw in &pos[2..] {
        terms.push(aliases(raw)?);
    }
    Ok(Opts {
        issue: PathBuf::from(&pos[0]),
        group,
        terms,
        width,
        brief,
    })
}

pub(crate) fn aliases(raw: &str) -> Result<Vec<String>, String> {
    let terms: Vec<_> = raw
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect();
    if terms.is_empty() {
        return Err(format!("空的检索词「{raw}」"));
    }
    Ok(terms)
}

pub fn run(args: &[String]) -> ExitCode {
    let opts = match parse(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match Issue::resolve(&opts.issue)
        .and_then(|issue| digest(&issue, &opts.group, &opts.terms, opts.width, opts.brief))
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

/// One fetched source, as its last fetch-log line records it.
#[derive(Debug, Default, PartialEq)]
struct Fetched {
    url: String,
    result: String,
    reason: String,
    txt: Option<String>,
}

/// The latest log entry per name, in first-seen order.
fn read_log(text: &str) -> Result<Vec<(String, Fetched)>, String> {
    let mut order: Vec<String> = Vec::new();
    let mut by_name: BTreeMap<String, Fetched> = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let v: Value =
            serde_json::from_str(line).map_err(|e| format!("第 {} 行不是 JSON：{e}", i + 1))?;
        let s = |k: &str| {
            v.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        let name = s("name");
        if name.is_empty() {
            continue;
        }
        let txt = v
            .get("outputs")
            .and_then(Value::as_array)
            .and_then(|o| {
                o.iter()
                    .filter_map(Value::as_str)
                    .find(|p| p.ends_with(".txt"))
            })
            .map(String::from);
        if !by_name.contains_key(&name) {
            order.push(name.clone());
        }
        by_name.insert(
            name,
            Fetched {
                url: s("url"),
                result: s("result"),
                reason: s("reason"),
                txt,
            },
        );
    }
    Ok(order
        .into_iter()
        .map(|n| {
            let f = by_name.remove(&n).unwrap_or_default();
            (n, f)
        })
        .collect())
}

/// One character lowercased to one character (the first of its lowercase
/// form), so positions in the lowered text are positions in the original.
/// Text and query go through the same function.
fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// The window of `line` around the first case-insensitive occurrence of any
/// of `alts`, or `None`. Lowercasing is done per character (first char of
/// its lowercase form), so indices match the original line.
fn hit(line: &str, alts: &[Vec<char>], width: usize) -> Option<String> {
    let orig: Vec<char> = line.chars().collect();
    let low: Vec<char> = orig.iter().copied().map(lower).collect();
    let at = alts.iter().filter(|a| !a.is_empty()).find_map(|a| {
        low.windows(a.len())
            .position(|w| w == a.as_slice())
            .map(|p| (p, a.len()))
    })?;
    let (p, n) = at;
    let lo = p.saturating_sub(width);
    let hi = (p + n + width).min(orig.len());
    let mut s = String::new();
    if lo > 0 {
        s.push('…');
    }
    // Runs of whitespace (pdftotext -layout columns) become one space.
    for &c in &orig[lo..hi] {
        if !c.is_whitespace() {
            s.push(c);
        } else if !s.ends_with(' ') {
            s.push(' ');
        }
    }
    if hi < orig.len() {
        s.push('…');
    }
    Some(s.trim().to_string())
}

/// `(line number, window)` of the first [`PER_FILE`] hits in `text`, and
/// the total hit count.
fn hits(text: &str, alts: &[String], width: usize) -> (Vec<(usize, String)>, usize) {
    let alts: Vec<Vec<char>> = alts
        .iter()
        .map(|a| a.chars().map(lower).collect())
        .collect();
    let mut shown = Vec::new();
    let mut total = 0;
    for (i, line) in text.lines().enumerate() {
        if let Some(w) = hit(line, &alts, width) {
            total += 1;
            if shown.len() < PER_FILE {
                shown.push((i + 1, w));
            }
        }
    }
    (shown, total)
}

pub(crate) fn digest(
    issue: &Issue,
    g: &str,
    terms: &[Vec<String>],
    width: usize,
    brief: bool,
) -> Result<(), String> {
    let sources = issue.sources();
    let log_path = sources.join(format!("{g}-fetch-log.jsonl"));
    let log = match fs::read_to_string(&log_path) {
        Ok(t) => read_log(&t).map_err(|e| format!("{}: {e}", log_path.display()))?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("{}: {e}", log_path.display())),
    };
    // Every text archive of the group, logged or not (opencli, hand-made).
    let mut txts: Vec<PathBuf> = Vec::new();
    let dir_err = |e: std::io::Error| format!("{}: {e}", sources.display());
    for entry in fs::read_dir(&sources).map_err(dir_err)? {
        let p = entry.map_err(dir_err)?.path();
        let ours = p.extension().is_some_and(|x| x == "txt")
            && p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&format!("{g}-")));
        if !ours {
            continue;
        }
        // A name of ours that cannot be inspected (a dangling link, no
        // permission) is an error: skipping it would read as "no hit".
        let meta = fs::metadata(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        if meta.is_file() {
            txts.push(p);
        }
    }
    txts.sort();
    // A group may legitimately deliver nothing indexable (every claim “未找到
    // 一手来源”, or only screenshots and opencli JSON). The index then says
    // so, so the hand-in is not blocked on a file that cannot be built.
    if log.is_empty() && txts.is_empty() {
        let out = sources.join(format!("{g}-digest.md"));
        let md = format!(
            "# {g} 组取证索引（barking digest，{}）\n\n本组没有抓取日志，也没有 {g}-*.txt 文本存档（例如全部“未找到一手来源”，或只有截图与 opencli JSON）。起草时直接读 evidence 表与原件；漏跑 barking fetch 的，先补抓再重跑本命令。\n",
            repo::beijing_now()
        );
        fs::write(&out, &md).map_err(|e| format!("{}: {e}", out.display()))?;
        eprintln!(
            "警告：{} 下没有本组的抓取日志或 {g}-*.txt，只写了说明",
            repo_rel(issue, &sources)
        );
        if !brief {
            print!("{md}");
        }
        println!("\n（已写 {}）", repo_rel(issue, &out));
        return Ok(());
    }
    let mut md = format!(
        "# {g} 组取证索引（barking digest，{}）\n\n\
         > 只是索引：每个词在各文本里命中的行，每个文件至多 {PER_FILE} 处，大小写不敏感的子串匹配。\
         没命中不等于原文没有（图里的字、脚本渲染的页、换了说法）：写“原文没有”前对全文 rg 并打开原件核对。\n\n",
        repo::beijing_now()
    );
    md.push_str("## 来源\n\n| 名称 | 结果 | 文本 | 网址 |\n|---|---|---|---|\n");
    let cell = |s: &str| s.replace('|', "\\|").replace('\n', " ");
    for (name, f) in &log {
        let result = if f.reason.is_empty() {
            f.result.clone()
        } else {
            format!("{}：{}", f.result, f.reason)
        };
        let txt = match &f.txt {
            Some(t) => {
                let p = issue.root.join(t);
                match fs::metadata(&p) {
                    Ok(m) => format!(
                        "`{}`（{}）",
                        p.file_name().and_then(|n| n.to_str()).unwrap_or(t),
                        repo::human_size(m.len())
                    ),
                    Err(_) => "（文件不在）".into(),
                }
            }
            None => "—".into(),
        };
        md.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            cell(name),
            cell(&result),
            txt,
            cell(&f.url)
        ));
    }
    // Every text is read here, once: one that cannot be read is an error,
    // never a silent "no hit".
    let logged: Vec<&str> = log.iter().filter_map(|(_, f)| f.txt.as_deref()).collect();
    let is_logged = |p: &PathBuf| logged.iter().any(|t| issue.root.join(t) == *p);
    let mut texts: Vec<(PathBuf, String)> = Vec::new();
    let mut lists: Vec<&PathBuf> = Vec::new();
    for p in &txts {
        let bytes = fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        // What `fetch` logged as a page's text is page text, whatever it
        // looks like (a TSV of names and links); only other files are
        // judged by shape.
        if !is_logged(p) && is_fetch_list(&text) {
            lists.push(p);
        } else if !terms.is_empty() {
            texts.push((p.clone(), text));
        }
    }
    let extra: Vec<&PathBuf> = txts
        .iter()
        .filter(|p| !is_logged(p))
        .filter(|p| !lists.contains(p))
        .collect();
    if !extra.is_empty() {
        md.push_str("\n抓取日志以外的文本：");
        let names: Vec<String> = extra
            .iter()
            .map(|p| format!("`{}`", p.file_name().and_then(|n| n.to_str()).unwrap_or("")))
            .collect();
        md.push_str(&names.join("、"));
        md.push('\n');
    }
    let heat = sources.join(format!("{g}-heat.json"));
    if heat.is_file() {
        md.push_str(&format!("\n热度：`{}`\n", repo_rel(issue, &heat)));
    }
    let mut matches = 0;
    if !terms.is_empty() {
        md.push_str("\n## 命中\n");
        let texts: Vec<(String, &String)> = texts
            .iter()
            .map(|(p, t)| {
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned());
                (name.unwrap_or_default(), t)
            })
            .collect();
        for alts in terms {
            let label = if alts.len() > 1 {
                format!("「{}」（别名：{}）", alts[0], alts[1..].join("、"))
            } else {
                format!("「{}」", alts[0])
            };
            let mut body = String::new();
            for (name, text) in &texts {
                let (shown, total) = hits(text, alts, width);
                matches += total;
                if total == 0 {
                    continue;
                }
                let more = if total > shown.len() {
                    format!("，列前 {}", shown.len())
                } else {
                    String::new()
                };
                body.push_str(&format!("- `{name}`（{total} 处{more}）\n"));
                for (n, w) in shown {
                    body.push_str(&format!("  - {n}：{w}\n"));
                }
            }
            if body.is_empty() {
                md.push_str(&format!("\n### {label}：各文本均无命中\n"));
            } else {
                md.push_str(&format!("\n### {label}\n\n{body}"));
            }
        }
    }
    let out = sources.join(format!("{g}-digest.md"));
    fs::write(&out, &md).map_err(|e| format!("{}: {e}", out.display()))?;
    if brief {
        println!(
            "{}：{} 份文本，{} 组关键词，累计命中 {} 行，索引 {} 字节",
            repo_rel(issue, &out),
            txts.len() - lists.len(),
            terms.len(),
            matches,
            md.len()
        );
    } else {
        print!("{md}");
        println!("\n（已写 {}）", repo_rel(issue, &out));
    }
    Ok(())
}

/// A `barking fetch` list (`name<TAB>url` lines, as `fetch` itself parses
/// them), not an archive: its raw URLs must not be quoted as page text.
///
/// By shape too: a list `fetch` refuses (a repeated name, a bad URL) still
/// holds raw URLs and is still not page text.
fn is_fetch_list(text: &str) -> bool {
    if crate::archive::is_manifest(text) {
        return true;
    }
    let mut rows = text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .peekable();
    rows.peek().is_some()
        && rows.all(|l| {
            l.split_once('\t').is_some_and(|(n, u)| {
                let u = u.trim_start().to_ascii_lowercase();
                !n.trim().is_empty() && (u.starts_with("http://") || u.starts_with("https://"))
            })
        })
}

fn repo_rel(issue: &Issue, p: &Path) -> String {
    p.strip_prefix(&issue.root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn parses_terms_and_rejects_bad_input() {
        let o = parse(&s(&[
            "docs/2612/1209",
            "a",
            "GPT-6;gpt6",
            "价格",
            "--width",
            "30",
        ]))
        .unwrap();
        assert_eq!(o.group, "a");
        assert_eq!(o.terms, vec![s(&["GPT-6", "gpt6"]), s(&["价格"])]);
        assert_eq!(o.width, 30);
        assert!(!o.brief);
        assert!(parse(&s(&["d", "a", "词", "--brief"])).unwrap().brief);
        assert!(parse(&s(&["d"])).unwrap_err().contains("缺少"));
        assert!(parse(&s(&["d", "A"])).unwrap_err().contains("组前缀"));
        assert!(
            parse(&s(&["d", "a", " ; "]))
                .unwrap_err()
                .contains("空的检索词")
        );
        assert!(
            parse(&s(&["d", "a", "--width", "5"]))
                .unwrap_err()
                .contains("--width")
        );
        assert!(
            parse(&s(&["d", "a", "--x"]))
                .unwrap_err()
                .contains("未知选项")
        );
    }

    #[test]
    fn the_last_log_line_per_name_wins() {
        let log = r#"{"name":"x","url":"u1","result":"blocked","reason":"403","outputs":["a.headers"]}
{"name":"y","url":"u2","result":"ok","reason":"","outputs":["s/a-y.html","s/a-y.txt"]}

{"name":"x","url":"u1","result":"ok","reason":"","outputs":["s/a-x.txt"]}"#;
        let got = read_log(log).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!(got[0].0, "x");
        assert_eq!(got[0].1.result, "ok");
        assert_eq!(got[0].1.txt.as_deref(), Some("s/a-x.txt"));
        assert_eq!(got[1].1.txt.as_deref(), Some("s/a-y.txt"));
        assert!(read_log("{oops").unwrap_err().contains("第 1 行"));
    }

    #[test]
    fn hits_are_windows_of_the_original_text() {
        let text =
            "前言\n本模型的 API 价格为每百万词元 2 美元，较上一代下降 40%。\n价格未含税\nnothing";
        let (shown, total) = hits(text, &s(&["价格"]), 4);
        assert_eq!(total, 2);
        assert_eq!(
            shown,
            vec![
                (2, "…API 价格为每百万…".to_string()),
                (3, "价格未含税".to_string())
            ]
        );
        // Case-insensitive, any alias, original case kept.
        let (shown, _) = hits("Released GPT-6 Today", &s(&["gpt6", "gpt-6"]), 3);
        assert_eq!(shown, vec![(1, "…ed GPT-6 To…".to_string())]);
        let (shown, total) = hits("a\nb\na\na\na", &s(&["a"]), 3);
        assert_eq!((shown.len(), total), (3, 4));
        assert_eq!(hits("abc", &s(&["x"]), 3).1, 0);
        // A verbatim copy always matches, even where lowercase is two chars.
        assert_eq!(hits("İstanbul da", &s(&["İstanbul"]), 3).1, 1);
        let (shown, _) = hits("   Vidu      S3 model", &s(&["s3"]), 30);
        assert_eq!(shown, vec![(1, "Vidu S3 model".to_string())]);
    }

    #[test]
    fn fetch_lists_are_not_archives() {
        assert!(is_fetch_list(
            "# list\nx\thttps://e.com/a\n\ny\thttp://e.com/b\n"
        ));
        assert!(!is_fetch_list("x\thttps://e.com/a\nSome prose here.\n"));
        assert!(!is_fetch_list("\n# only a comment\n"));
        // A URL path with spaces is still a list line (fetch encodes it).
        assert!(is_fetch_list("x\thttps://e.com/a b?session=SECRET\n"));
        // One fetch refuses (repeated name) is still a list.
        assert!(is_fetch_list(
            "x\thttps://e.com/a\nx\thttps://e.com/b?session=SECRET\n"
        ));
    }
}
