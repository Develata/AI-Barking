//! `barking ship`: the mechanical tail of an issue (docs/workflow/publish.md,
//! publish.md 提交约定) as one command: publish-check → the three batch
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

/// `origin/main..HEAD` as `(hash, subject)`; an empty subject stays in the
/// list so the gate sees it.
fn unpushed(root: &Path) -> Result<Vec<(String, String)>, String> {
    let out = repo::git(root, &["log", "--format=%H%x09%s", "origin/main..HEAD"])?;
    Ok(out
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (h, s) = l.split_once('\t').unwrap_or((l, ""));
            (h.to_string(), s.to_string())
        })
        .collect())
}

/// Refuse unless every unpushed commit is this issue's.
fn gate(root: &Path, mmdd: &str, when: &str) -> Result<(), String> {
    let rows = unpushed(root)?;
    let subjects: Vec<String> = rows.iter().map(|(_, s)| s.clone()).collect();
    let foreign = foreign_commits(&subjects, mmdd);
    if foreign.is_empty() {
        return Ok(());
    }
    let listed: Vec<String> = rows
        .iter()
        .filter(|(_, s)| foreign.contains(s))
        .map(|(h, s)| {
            format!(
                "{} {}",
                &h[..h.len().min(10)],
                if s.is_empty() {
                    "（空提交信息）"
                } else {
                    s
                }
            )
        })
        .collect();
    Err(format!(
        "{when}：origin/main..HEAD 里有当期以外的提交，长期推送授权不覆盖，先问 Develata：\n  {}",
        listed.join("\n  ")
    ))
}

/// A merge, cherry-pick, revert or rebase in progress would let the first
/// commit finish it and pull another branch into the issue's history.
fn sequencer_busy(root: &Path) -> Result<Option<&'static str>, String> {
    for (marker, what) in [
        ("MERGE_HEAD", "合并"),
        ("CHERRY_PICK_HEAD", "cherry-pick"),
        ("REVERT_HEAD", "revert"),
        ("rebase-merge", "rebase"),
        ("rebase-apply", "rebase/am"),
    ] {
        let p = repo::git(root, &["rev-parse", "--git-path", marker])?;
        if root.join(p.trim()).exists() {
            return Ok(Some(what));
        }
    }
    Ok(None)
}

/// Shared files batch ① commits whole. Their diff may only touch table rows
/// (`| …`, the index and the two ledgers) or list items (`- [`, the handoff
/// index); any other changed line is someone else's edit and must not ride
/// along under the issue's subject.
const SHARED: [&str; 3] = ["README.md", "daily-scan.md", ".handoff/README.md"];

fn foreign_lines(diff: &str) -> Vec<String> {
    diff.lines()
        .filter(|l| {
            (l.starts_with('+') || l.starts_with('-'))
                && !l.starts_with("+++")
                && !l.starts_with("---")
        })
        .filter(|l| {
            let body = l[1..].trim_start();
            !(body.is_empty() || body.starts_with('|') || body.starts_with("- ["))
        })
        .map(str::to_string)
        .collect()
}

fn check_shared(root: &Path, files: &[String]) -> Result<(), String> {
    let mut bad = Vec::new();
    for f in files.iter().filter(|f| SHARED.contains(&f.as_str())) {
        let diff = repo::git(root, &["diff", "-U0", "HEAD", "--", f])?;
        for l in foreign_lines(&diff) {
            bad.push(format!("{f}: {l}"));
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "共享文件里有表格行以外的改动，不能混进当期提交，先单独处理：\n  {}",
            bad.join("\n  ")
        ))
    }
}

/// Commit exactly `files` (pathspec from stdin, NUL-separated), then check
/// that the new commit touches exactly those paths.
fn commit_exact(root: &Path, files: &[String], msg: &str) -> Result<(), String> {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let mut child = Command::new("git")
        .current_dir(root)
        .env("GIT_LITERAL_PATHSPECS", "1")
        .args([
            "commit",
            "-q",
            "-m",
            msg,
            "--pathspec-from-file=-",
            "--pathspec-file-nul",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("无法运行 git：{e}"))?;
    let list: String = files.iter().map(|f| format!("{f}\0")).collect();
    child
        .stdin
        .take()
        .ok_or("git stdin 不可用")?
        .write_all(list.as_bytes())
        .map_err(|e| format!("git commit 写入路径失败：{e}"))?;
    let out = child
        .wait_with_output()
        .map_err(|e| format!("git commit：{e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git commit 失败：{}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let got = repo::git(
        root,
        &[
            "diff-tree",
            "--no-commit-id",
            "--name-only",
            "--no-renames",
            "-r",
            "-z",
            "HEAD",
        ],
    )?;
    let got: std::collections::BTreeSet<&str> = got.split('\0').filter(|s| !s.is_empty()).collect();
    let want: std::collections::BTreeSet<&str> = files.iter().map(String::as_str).collect();
    if got != want {
        let diff: Vec<&str> = want.symmetric_difference(&got).copied().collect();
        return Err(format!(
            "刚提交的路径与本批不一致（{}）：已停止，未上传、未推送；用 git show --stat HEAD 核对",
            diff.join("、")
        ));
    }
    Ok(())
}

/// The rehearsal's stand-in for `git fetch`, which writes: the gate reads
/// `origin/main`, so it must still be what the remote has.
fn check_remote_head(root: &Path) -> Result<(), String> {
    let remote = repo::git(root, &["ls-remote", "origin", "refs/heads/main"])?;
    let local = repo::git(root, &["rev-parse", "refs/remotes/origin/main"])?;
    if remote.split_whitespace().next() != Some(local.trim()) {
        return Err(
            "远端 main 与本地记录的 origin/main 不一致：先 git fetch origin，再预演".into(),
        );
    }
    Ok(())
}

fn ship(opts: &Opts) -> Result<(), String> {
    let issue = Issue::resolve(&opts.dir)?;
    let root = issue.root.clone();
    let mmdd = issue.mmdd.clone();

    // Refused before the fetch: `ship` commits and pushes on the strength of
    // these gates, as committed.
    publish::policy_committed(&root)?;
    let missing = publish::missing_ship_gates(crate::config::for_dir(&root)?.publish());
    if !missing.is_empty() {
        return Err(format!(
            "本仓库的 [publish] steps 缺少 ship 依赖的门禁（{}）：ship 不适用，按仓库自己的发布步骤做",
            missing.join("、")
        ));
    }

    // Everything the upload would refuse, before the fetch, the manifest and
    // the commits.
    // The account too: with --go, log in and list the remote directories
    // now (read-only), so a missing password or a refused listing stops the
    // run before anything is written or committed.
    offsite::prepare(&root, &issue.dir, true)?.preflight(opts.go)?;

    if opts.go {
        println!("== [1/6] 同步远端与门禁（git fetch origin）");
        repo::git(&root, &["fetch", "-q", "origin"])?;
    } else {
        println!("== [1/6] 门禁（预演不 fetch，只核对远端 main）");
        check_remote_head(&root)?;
    }
    let branch = repo::git(&root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    if branch.trim() != "main" {
        return Err(format!(
            "当前分支是 {}，期次只在 main 上提交与推送",
            branch.trim()
        ));
    }
    if let Some(what) = sequencer_busy(&root)? {
        return Err(format!("有进行中的{what}，先完成或中止"));
    }
    gate(&root, &mmdd, "开工前")?;

    if opts.go {
        println!("== [2/6] publish-check（会就地压缩 PNG、补 offsite.tsv）");
    } else {
        println!("== [2/6] publish-check（预演：只检查，不改文件）");
    }
    if publish::check(&issue, opts.go) != ExitCode::SUCCESS {
        return Err("publish-check 未通过，已停止".into());
    }

    let plan = publish::ship_batches(&issue)?;
    let mut commits = Vec::new();
    let prefix = format!("{mmdd}：");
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
        if !msg.starts_with(&prefix) {
            return Err(format!(
                "第 {n} 批提交信息须以“{prefix}”开头，否则推送门禁会拒绝"
            ));
        }
        if *n == 1 {
            check_shared(&root, files)?;
        }
        commits.push((*n, files.clone(), msg));
    }
    println!("== [3/6] 三批提交（{} 批）", commits.len());
    for (n, files, msg) in &commits {
        println!("  第 {n} 批 {} 个文件：{msg}", files.len());
    }
    if !opts.go {
        println!(
            "-- 预演结束：没有改任何文件，未暂存、未提交、未上传、未推送；offsite.tsv 在 --go 时写入并进第 2 批。确认无误后加 --go 执行。"
        );
        return Ok(());
    }
    for (n, files, msg) in &commits {
        publish::stage_batch(&issue, *n)?;
        commit_exact(&root, files, msg).map_err(|e| format!("第 {n} 批：{e}"))?;
        let head = repo::git(&root, &["log", "--oneline", "-1"])?;
        println!("  已提交 {}", head.trim());
    }

    println!("== [4/6] 上传 OpenList");
    let dir = issue.dir.display().to_string();
    if offsite::run(&[dir, "--upload".to_string()]) != ExitCode::SUCCESS {
        return Err("上传有失败项，未推送；修好后重跑 barking ship（已提交的不会重复提交）".into());
    }
    // The upload rescans the originals; if that changed the committed
    // manifest, files changed after publish-check and the push would carry
    // stale hashes.
    let manifest = issue.sources().join(offsite::MANIFEST);
    let rel = manifest
        .strip_prefix(&root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();
    if !rel.is_empty()
        && !repo::git(&root, &["status", "--porcelain", "--", &rel])?
            .trim()
            .is_empty()
    {
        return Err(format!(
            "上传后 {rel} 有变化：提交之后原件又改过。核对后重跑 publish-check 与 ship，未推送"
        ));
    }

    println!("== [5/6] 推送门禁");
    gate(&root, &mmdd, "推送前")?;
    let head = repo::git(&root, &["rev-parse", "HEAD"])?.trim().to_string();

    println!("== [6/6] 推送并核对");
    let refspec = format!("{head}:refs/heads/main");
    repo::git(
        &root,
        &["push", "-q", "--no-follow-tags", "origin", &refspec],
    )?;
    repo::git(&root, &["fetch", "-q", "origin"])?;
    let remote = repo::git(&root, &["rev-parse", "origin/main"])?
        .trim()
        .to_string();
    if remote != head {
        return Err(format!(
            "推送后 origin/main（{remote}）与推送的提交（{head}）不一致"
        ));
    }
    println!("-- 完成：origin/main = {}", &head[..head.len().min(12)]);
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
    fn shared_file_diffs_only_allow_rows() {
        let d = "diff --git a/daily-scan.md b/daily-scan.md\n--- a/daily-scan.md\n+++ b/daily-scan.md\n@@ -1 +1 @@\n+| 1209 | 题 |\n-| 1205 | 旧 |\n+- [取证](x.md)\n+\n";
        assert!(foreign_lines(d).is_empty());
        let e = "@@ -9 +9 @@\n-检索此前 36 小时\n+检索此前 48 小时\n";
        assert_eq!(foreign_lines(e).len(), 2);
    }

    #[test]
    fn only_issue_commits_may_be_pushed() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(foreign_commits(&s(&["1209：仓库层", "1209：本期成品"]), "1209").is_empty());
        assert_eq!(foreign_commits(&s(&[""]), "1209"), [""]);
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
