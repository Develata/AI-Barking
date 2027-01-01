mod archive;
mod card;
mod cdp;
mod config;
mod cover;
mod coverkit;
mod dedup;
mod digest;
mod doctor;
mod fetch;
mod handoff;
mod identity;
mod lint;
mod offsite;
mod page;
mod publish;
mod repo;
mod review;
mod scan;
mod sheet;
mod ship;
mod shot;
mod status;
mod textlayer;
mod timing;

use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use lint::Level;

const USAGE: &str = "\
用法：
  barking doctor                            本机环境自检：Chrome、poppler、Tesseract、oxipng、opencli、codex、claude、timeout、ffmpeg 与 .env 必填键（不显示值）
  barking lint [期次目录...]                定稿前机械检查；不给目录则检查 docs/<YYMM>/<MMDD> 下全部期次（如 docs/2609/0925）
  barking offsite <期次目录>... [--upload [--text-only] [--jobs N]] | --check-remote  把不入库的原件（含 images/publish/ 下的上传图）记入 sources/offsite.tsv；--upload 同时上传 OpenList（默认 4 路并发，--jobs 1 串行），并附发布正文 doc_<MMDD>_publish.txt（不记清单，每次重传）；--text-only 只传正文，不看原件与清单
  barking card <期次目录> [文件名...|--all|--check] 按 images/cards.toml 渲染省流卡、速览聚合图、事件卡、吠点卡与批注截图（见 templates/cards/）；输入未变的跳过，--all 全部重渲，--check 只检查并列出输出清单（不渲染、不改文件）。1029 期起输出在 images/publish/，按上传顺序编号，序号变了会删旧编号的残留；1218 期起不出省流卡，每个主帖吠点卡在前；速览聚合图自 1221 期起紧跟封面（1218–1220 期排最后）
  barking cover-draw <期次目录> [--redraw|--seed N]  按 templates/cover-styles.toml 抽两组封面画风轴（A、B），排除前几期用过的取值；种子由期号定，重跑结果不变，--redraw 为允许的那一次重抽
  barking cover-badge <候选.png> <输出.png> [--corner br|bl|tr|tl]  复刻往期角标封面时叠圆形头像（短边 1/6，边距 1/30）
  barking cover-compare <期次目录> <候选.png>... [--out 文件]  前 3 期封面与候选拼成一张联系表，一次看完是否撞系列
  barking dedup [候选...]                   打印新期号与目录；每个候选一组 ; 分隔的关键词，查已发过、近 3 天速览已收与各期标题（不必通读 daily-scan.md）
  barking sheet <输出.png> <图片.png>... [--cols N] [--width W]  多张 PNG 拼成带编号的联系表，一次读图看完一批裁图或卡片
  barking publish-check <期次目录>          发布后检查七步：lint、标记行、oxipng、offsite 清单、大文件、身份、凭据（docs/workflow/publish.md）
  barking stage <期次目录> [--batch 1|2|3] [--add]  按提交约定分三批列出待提交文件与建议提交信息；--add 暂存该批（不 commit）
  barking ship <期次目录> [--go] [--msgN 提交信息]  一键收尾：fetch → 当期外提交门禁 → publish-check → 三批提交 → 上传 OpenList（原件与发布正文）→ 推送并核对；不加 --go 只预演
  barking scan-rows <期次目录> [--dry-run]  更新往期目录、daily-scan 的速览已收与已发过行
  barking status <期次目录>                 按文件、lint 与 git 状态列出本期阶段、下一步、阶段计时与 sources/ 体量
  barking timing <期次目录> start|end|pause|resume <阶段> [--note 文本] | show；或 timing --limits  记录与查看各阶段活跃、墙钟耗时（存系统临时目录，不入库）；handoff、review --run、ship --go 自动打点
  barking handoff <期次目录> --groups \"A=主题,B=速览\" [--note 要点]... [--force] [--out 文件] | --index | --slices  生成取证派工单，--slices 按组切片；--index 手动重建历史派工索引
  barking shot <期次目录> <组前缀> <动作>   batch <清单.toml> <联系表.png> 批量按摘句截图；单页与 PDF 可用 page|blocks|block|render|pdf|lines|crop|cropbox|stack
  barking fetch <期次目录> <组前缀> <清单|-> [--jobs 6] [--force] [--no-html] [--digest \"词;别名\"]...  批量存档网页与 PDF、转换文本；可同时生成关键词索引；--no-html 不留已转出文本的原始 .html
  barking digest <期次目录> <组前缀> [\"词;别名\"]... [--width 60] [--brief]  写 sources/<组前缀>-digest.md；--brief 只回显路径与统计
  barking html2txt <in> <out> [--force]     把保存的网页转成纯文本：去 script/style，保留链接目标
  barking heat <期次目录> <组前缀> [选项]   取 HN / Reddit 热度存入 sources/<组前缀>-heat.json（--hn --reddit --item --since）
  barking review <期次目录> --draft|--visual|--reverse|--style [--full] [--all-images] [--reviewer codex|claude|print-only] [--executor 家族] [--effort 档位] [--run [--brief]]  起草后用 --draft 并发读者稿检查与反向核验，成图后用 --visual。--full 展开反查范围。--visual 自 1218 期起只附封面与批注图（含底图），--all-images 附全部成图。--run 要求异家族；--draft 默认精简回显，单项可加 --brief，详见报告和运行日志。print-only 可导出提示词

退出码：0 无错误；1 有错误；2 用法错误";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Only these change nothing, so they may run on uncommitted rules.
    let read_only = match args.split_first() {
        Some((cmd, rest)) => match cmd.as_str() {
            "lint" | "status" | "doctor" | "help" | "--help" | "-h" => true,
            "card" => rest.iter().any(|a| a == "--check"),
            "timing" => timing::is_read_only(rest),
            _ => false,
        },
        None => true,
    };
    if read_only {
        config::set_read_only();
    }
    match args.split_first() {
        Some((cmd, rest)) if cmd == "lint" => run_lint(rest),
        Some((cmd, rest)) if cmd == "offsite" => offsite::run(rest),
        Some((cmd, rest)) if cmd == "card" => card::run(rest),
        Some((cmd, rest)) if cmd == "cover-draw" => cover::run(rest),
        Some((cmd, rest)) if cmd == "cover-badge" => coverkit::run_badge(rest),
        Some((cmd, rest)) if cmd == "cover-compare" => coverkit::run_compare(rest),
        Some((cmd, rest)) if cmd == "dedup" => dedup::run(rest),
        Some((cmd, rest)) if cmd == "sheet" => sheet::run(rest),
        Some((cmd, rest)) if cmd == "publish-check" => publish::run_check(rest),
        Some((cmd, rest)) if cmd == "stage" => publish::run_stage(rest),
        Some((cmd, rest)) if cmd == "ship" => ship::run(rest),
        Some((cmd, rest)) if cmd == "status" => status::run(rest),
        Some((cmd, rest)) if cmd == "timing" => timing::run(rest),
        Some((cmd, rest)) if cmd == "doctor" => doctor::run(rest),
        Some((cmd, rest)) if cmd == "scan-rows" => scan::run(rest),
        Some((cmd, rest)) if cmd == "handoff" => handoff::run(rest),
        Some((cmd, rest)) if cmd == "shot" => shot::run(rest),
        Some((cmd, rest)) if cmd == "fetch" => archive::run(rest),
        Some((cmd, rest)) if cmd == "digest" => digest::run(rest),
        Some((cmd, _)) if cmd == "html2txt" || cmd == "heat" => fetch::run(&args),
        Some((cmd, rest)) if cmd == "review" => review::run(rest),
        _ => {
            // The help names the program as this repository's barking.toml does.
            let name = config::current().map(|c| c.name().to_string());
            match name {
                Ok(n) if n != "barking" => {
                    eprintln!("{}", USAGE.replace("  barking ", &format!("  {n} ")))
                }
                _ => eprintln!("{USAGE}"),
            }
            ExitCode::from(2)
        }
    }
}

fn run_lint(args: &[String]) -> ExitCode {
    let dirs = if args.is_empty() {
        match all_issues() {
            Ok(d) => d,
            Err(e) => {
                eprintln!("error: 找不到期次目录：{e}");
                return ExitCode::from(2);
            }
        }
    } else {
        args.iter().map(PathBuf::from).collect()
    };

    let (mut errors, mut warns) = (0usize, 0usize);
    for dir in &dirs {
        println!("== {}", dir.display());
        if !dir.is_dir() {
            println!("error: {}: 不是目录", dir.display());
            errors += 1;
            continue;
        }
        for f in lint::lint_issue(dir) {
            match f.level {
                Level::Error => errors += 1,
                Level::Warn => warns += 1,
                Level::Info => {}
            }
            println!("{f}");
        }
    }
    println!("-- {errors} 个错误，{warns} 个警告");
    if errors > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// The repo root is found by walking up from the current directory to `EDITORIAL.md`.
fn repo_root() -> io::Result<PathBuf> {
    let cwd = std::env::current_dir()?;
    config::find_root(&cwd).map_err(io::Error::other)
}

fn is_four_digits(name: &str) -> bool {
    name.len() == 4 && name.bytes().all(|b| b.is_ascii_digit())
}

/// Sorted subdirectories of `dir` whose names are four ASCII digits.
fn digit_dirs(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(is_four_digits)
        })
        .collect();
    out.sort();
    Ok(out)
}

/// Issue directories are `docs/<YYMM>/<MMDD>/`, four digits at each level (see
/// AGENTS.md). Issues named in `docs/.lint-ignore` (one `YYMM/MMDD` per line,
/// `#` starts a comment) are skipped here; naming one explicitly on the
/// command line still lints it.
fn all_issues() -> io::Result<Vec<PathBuf>> {
    let docs = repo_root()?.join("docs");
    let ignored: Vec<String> = std::fs::read_to_string(docs.join(".lint-ignore"))
        .unwrap_or_default()
        .lines()
        .map(|l| l.split('#').next().unwrap_or("").trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    let mut dirs: Vec<PathBuf> = Vec::new();
    for month in digit_dirs(&docs)? {
        for issue in digit_dirs(&month)? {
            // Both names passed `is_four_digits`, so they are valid UTF-8.
            let key = format!(
                "{}/{}",
                month.file_name().and_then(|n| n.to_str()).unwrap_or(""),
                issue.file_name().and_then(|n| n.to_str()).unwrap_or("")
            );
            if ignored.contains(&key) {
                println!("skip: {}（列于 docs/.lint-ignore）", issue.display());
            } else {
                dirs.push(issue);
            }
        }
    }
    if dirs.is_empty() && ignored.is_empty() {
        return Err(io::Error::other("docs/ 下没有 <YYMM>/<MMDD> 期次目录"));
    }
    Ok(dirs)
}
