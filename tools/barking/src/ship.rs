//! `barking ship`: the mechanical tail of an issue (docs/workflow/publish.md,
//! AGENTS.md 提交约定) as one command: publish-check → the three batch
//! commits → OpenList upload → push gate → push → fetch and compare.
//!
//! Without `--go` it only checks and prints the plan. With `--go` it commits
//! and pushes, but only when every commit in `origin/main..HEAD` belongs to
//! this issue (subject starts with `<MMDD>：`): the standing push authorisation
//! covers the issue's own commits only, so anything else stops the run before
//! a single commit is made. The 已发过 summary stays hand-written; batch ①
//! refuses while its placeholder is still there.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::offsite;
use crate::publish;
use crate::repo::{self, Issue};

const USAGE: &str =
    "用法：barking ship <期次目录> [--go] [--msg1 提交信息] [--msg2 提交信息] [--msg3 提交信息]";

struct Opts {
    dir: PathBuf,
    go: bool,
    msgs: [Option<String>; 3],
}

fn parse_args(args: &[String]) -> Result<Opts, String> {
    let (mut dir, mut go) = (None, false);
    let mut msgs: [Option<String>; 3] = [None, None, None];
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--go" => go = true,
            "--msg1" | "--msg2" | "--msg3" => {
                let i = usize::from(a.as_bytes()[5] - b'1');
                let v = it.next().ok_or_else(|| format!("{a} 缺少取值"))?;
                if v.trim().is_empty() {
                    return Err(format!("{a} 不能为空"));
                }
                msgs[i] = Some(v.clone());
            }
            f if f.starts_with("--") => return Err(format!("未知选项 {f}")),
            d if dir.is_none() => dir = Some(PathBuf::from(d)),
            _ => return Err("只能给一个期次目录".into()),
        }
    }
    Ok(Opts {
        dir: dir.ok_or("缺少期次目录")?,
        go,
        msgs,
    })
}

pub fn run(args: &[String]) -> ExitCode {
    let opts = match parse_args(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match ship(&opts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Commit subjects in `origin/main..HEAD` that are not this issue's.
fn foreign_commits(subjects: &[String], mmdd: &str) -> Vec<String> {
    let prefix = format!("{mmdd}：");
    subjects
        .iter()
        .filter(|s| !s.starts_with(&prefix))
        .cloned()
        .collect()
}

/// The commit message for a batch: the override, else the suggestion with
/// its placeholder replaced by what the batch actually holds. A message that
/// still has a placeholder is refused.
fn message_for(
    n: u8,
    suggested: &str,
    files: &[String],
    over: Option<&String>,
) -> Result<String, String> {
    let msg = match over {
        Some(m) => m.clone(),
        None => suggested.replace(
            publish::ARCHIVE_PLACEHOLDER,
            &format!("各组存档（{}）", publish::group_stats(files)),
        ),
    };
    if msg.contains("待填") {
        return Err(format!("第 {n} 批提交信息仍含“待填”，用 --msg{n} 给出"));
    }
    Ok(msg)
}

fn unpushed(root: &Path) -> Result<Vec<String>, String> {
    let out = repo::git(root, &["log", "--format=%s", "origin/main..HEAD"])?;
    Ok(out
        .lines()
        .map(str::to_string)
        .filter(|s| !s.is_empty())
        .collect())
}

fn ship(opts: &Opts) -> Result<(), String> {
    let issue = Issue::resolve(&opts.dir)?;
    let root = issue.root.clone();
    let mmdd = issue.mmdd.clone();

    let branch = repo::git(&root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    if branch.trim() != "main" {
        return Err(format!(
            "当前分支是 {}，期次只在 main 上提交与推送",
            branch.trim()
        ));
    }
    println!("== [1/5] 同步远端（git fetch origin）");
    repo::git(&root, &["fetch", "-q", "origin"])?;
    let foreign = foreign_commits(&unpushed(&root)?, &mmdd);
    if !foreign.is_empty() {
        return Err(format!(
            "origin/main..HEAD 里有当期以外的提交，长期推送授权不覆盖，先问 Develata：\n  {}",
            foreign.join("\n  ")
        ));
    }

    println!("== [2/5] publish-check");
    if publish::check(&issue) != ExitCode::SUCCESS {
        return Err("publish-check 未通过，已停止".into());
    }

    let plan = publish::ship_batches(&issue)?;
    let mut commits = Vec::new();
    for (n, files, suggested) in &plan {
        if files.is_empty() {
            continue;
        }
        let msg = message_for(
            *n,
            suggested,
            files,
            opts.msgs[usize::from(*n) - 1].as_ref(),
        )?;
        commits.push((*n, files.len(), msg));
    }
    println!("== [3/5] 三批提交（{} 批）", commits.len());
    for (n, count, msg) in &commits {
        println!("  第 {n} 批 {count} 个文件：{msg}");
    }
    if !opts.go {
        println!("-- 预演结束：未暂存、未提交、未上传、未推送。确认无误后加 --go 执行。");
        return Ok(());
    }
    for (n, _, msg) in &commits {
        publish::stage_batch(&issue, *n)?;
        repo::git(&root, &["commit", "-q", "-m", msg])?;
        let head = repo::git(&root, &["log", "--oneline", "-1"])?;
        println!("  已提交 {}", head.trim());
    }

    println!("== [4/5] 上传 OpenList");
    let dir = issue.dir.display().to_string();
    if offsite::run(&[dir, "--upload".to_string()]) != ExitCode::SUCCESS {
        return Err("上传有失败项，未推送；修好后重跑 barking ship（已提交的不会重复提交）".into());
    }

    println!("== [5/5] 推送");
    let foreign = foreign_commits(&unpushed(&root)?, &mmdd);
    if !foreign.is_empty() {
        return Err(format!(
            "推送前发现当期以外的提交，未推送：\n  {}",
            foreign.join("\n  ")
        ));
    }
    repo::git(&root, &["push", "-q", "origin", "main"])?;
    repo::git(&root, &["fetch", "-q", "origin"])?;
    let head = repo::git(&root, &["rev-parse", "HEAD"])?;
    let remote = repo::git(&root, &["rev-parse", "origin/main"])?;
    if head.trim() != remote.trim() {
        return Err(format!(
            "推送后 origin/main（{}）与 HEAD（{}）不一致",
            remote.trim(),
            head.trim()
        ));
    }
    println!(
        "-- 完成：origin/main = HEAD = {}",
        &head.trim()[..head.trim().len().min(12)]
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args() {
        let a = |v: &[&str]| parse_args(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let o = a(&["d", "--msg2", "x", "--go"]).unwrap();
        assert!(o.go);
        assert_eq!(o.msgs[1].as_deref(), Some("x"));
        assert!(!a(&["d"]).unwrap().go);
        assert!(a(&["d", "--msg1"]).is_err());
        assert!(a(&["d", "--msg3", " "]).is_err());
        assert!(a(&["d", "e"]).is_err());
        assert!(a(&["--go"]).is_err());
        assert!(a(&["d", "--push"]).is_err());
    }

    #[test]
    fn only_issue_commits_may_be_pushed() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(foreign_commits(&s(&["1209：仓库层", "1209：本期成品"]), "1209").is_empty());
        assert_eq!(
            foreign_commits(
                &s(&["1209：仓库层", "barking：新功能", "1208：旧期"]),
                "1209"
            ),
            ["barking：新功能", "1208：旧期"]
        );
    }

    #[test]
    fn archive_message_fills_or_refuses_placeholder() {
        let files = vec!["docs/2612/1209/sources/a-x.txt".to_string()];
        let sug = format!(
            "1209：取证存档——{}与 offsite.tsv",
            publish::ARCHIVE_PLACEHOLDER
        );
        let m = message_for(2, &sug, &files, None).unwrap();
        assert!(m.starts_with("1209：取证存档——各组存档（") && !m.contains("待填"));
        let over = "1209：取证存档——A 组论文".to_string();
        assert_eq!(message_for(2, &sug, &files, Some(&over)).unwrap(), over);
        let bad = "1209：<待填>".to_string();
        assert!(message_for(1, &bad, &files, None).is_err());
    }
}
