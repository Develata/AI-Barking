//! Cover chores from templates/codex-cover.md §4, as commands:
//! - `barking cover-badge <候选.png> <输出.png> [--corner br|bl|tr|tl]` lays the
//!   round avatar (common_images/profile_picture.png, diameter = short side / 6,
//!   margin = short side / 30) on the corner the draw left free.
//! - `barking cover-compare <期次目录> <候选.png>...` puts the previous three
//!   issues' covers and the candidates on one labelled sheet, so the
//!   "looks like the same series?" check is one image read.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use crate::repo::Issue;

const BADGE_USAGE: &str =
    "用法：barking cover-badge <候选.png> <输出.png> [--corner br|bl|tr|tl]（默认 br 右下）";
const COMPARE_USAGE: &str =
    "用法：barking cover-compare <期次目录> <候选.png>... [--out 联系表.png]";
const AVATAR: &str = "common_images/profile_picture.png";
const PREVIOUS: usize = 3;

/// The ffmpeg overlay position for a corner, margin = short side / 30.
fn overlay_xy(corner: &str) -> Option<(&'static str, &'static str)> {
    match corner {
        "br" => Some(("W-w-min(W\\,H)/30", "H-h-min(W\\,H)/30")),
        "bl" => Some(("min(W\\,H)/30", "H-h-min(W\\,H)/30")),
        "tr" => Some(("W-w-min(W\\,H)/30", "min(W\\,H)/30")),
        "tl" => Some(("min(W\\,H)/30", "min(W\\,H)/30")),
        _ => None,
    }
}

fn filter(corner: &str) -> Option<String> {
    let (x, y) = overlay_xy(corner)?;
    Some(format!(
        "[1][0]scale2ref=w='min(iw,ih)/6':h='ow/mdar'[av][bg];[av]format=rgba,geq=r='r(X,Y)':g='g(X,Y)':b='b(X,Y)':a='if(lte(hypot(X-W/2,Y-H/2),W/2),255,0)'[avc];[bg][avc]overlay={x}:{y}:format=rgb"
    ))
}

pub fn run_badge(args: &[String]) -> ExitCode {
    let mut corner = "br".to_string();
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--corner" => match it.next() {
                Some(c) => corner = c.clone(),
                None => {
                    eprintln!("{BADGE_USAGE}");
                    return ExitCode::from(2);
                }
            },
            f if f.starts_with("--") => {
                eprintln!("{BADGE_USAGE}");
                return ExitCode::from(2);
            }
            p => paths.push(PathBuf::from(p)),
        }
    }
    let (Ok([input, output]), Some(filter)) = (<[PathBuf; 2]>::try_from(paths), filter(&corner))
    else {
        eprintln!("{BADGE_USAGE}");
        return ExitCode::from(2);
    };
    // FFmpeg's image2 muxer expands `%d`-style patterns, which would slip
    // past the existence check; `-update 1` also makes it write the name
    // literally.
    if output.to_string_lossy().contains('%') {
        eprintln!("error: 输出文件名不能含 %：FFmpeg 会把它当成编号模式");
        return ExitCode::from(2);
    }
    if input == output || output.exists() {
        eprintln!(
            "error: 输出 {} 已存在或与候选相同：用新文件名，不覆盖候选",
            output.display()
        );
        return ExitCode::FAILURE;
    }
    let root = match crate::repo_root() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let status = Command::new("ffmpeg")
        .args(["-v", "error", "-n", "-i"])
        .arg(&input)
        .arg("-i")
        .arg(root.join(AVATAR))
        .args(["-filter_complex", &filter])
        .args(["-frames:v", "1", "-update", "1"])
        .arg(&output)
        .status();
    match status {
        Ok(s) if s.success() => {
            println!(
                "{}（角标 {corner}）；叠好后再看一眼没压住标题和主体",
                output.display()
            );
            ExitCode::SUCCESS
        }
        Ok(s) => {
            eprintln!("error: ffmpeg 失败（{s}）");
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("error: 无法运行 ffmpeg（{e}）；先装 ffmpeg，barking doctor 可查");
            ExitCode::FAILURE
        }
    }
}

/// Cover of an earlier issue: `images/publish/00-cover.png` from 1029, else
/// the flat `images/00-cover.png`.
fn cover_of(issue: &Issue) -> Option<PathBuf> {
    [
        issue.images().join("publish/00-cover.png"),
        issue.images().join("00-cover.png"),
    ]
    .into_iter()
    .find(|p| p.is_file())
}

pub fn run_compare(args: &[String]) -> ExitCode {
    let mut out: Option<PathBuf> = None;
    let mut rest: Vec<String> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--out" {
            out = it.next().map(PathBuf::from);
            if out.is_none() {
                eprintln!("{COMPARE_USAGE}");
                return ExitCode::from(2);
            }
        } else {
            rest.push(a.clone());
        }
    }
    if rest.len() < 2 {
        eprintln!("{COMPARE_USAGE}");
        return ExitCode::from(2);
    }
    let issue = match Issue::resolve(Path::new(&rest[0])) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let mut images: Vec<String> = Vec::new();
    let mut missing = Vec::new();
    let earlier: Vec<Issue> = match Issue::all(&issue.root) {
        Ok(all) => all.into_iter().filter(|i| i.key() < issue.key()).collect(),
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };
    for prev in earlier
        .iter()
        .rev()
        .take(PREVIOUS)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        match cover_of(prev) {
            Some(p) => images.push(p.display().to_string()),
            None => missing.push(prev.mmdd.clone()),
        }
    }
    if !missing.is_empty() {
        let paths: Vec<String> = earlier
            .iter()
            .filter(|i| missing.contains(&i.mmdd))
            .map(|i| format!("{}/images/publish/00-cover.png", i.rel()))
            .collect();
        eprintln!(
            "error: 前几期封面本地缺 {} 期（图片不入库）：先从 OpenList 同路径取回 {}，再比对",
            missing.join("、"),
            paths.join("、")
        );
        return ExitCode::FAILURE;
    }
    let before = images.len();
    images.extend(rest[1..].iter().cloned());
    let default = || {
        crate::config::scratch(&format!(
            "cover-compare-{}-{}.png",
            issue.mmdd,
            std::process::id()
        ))
    };
    let out = match out.map_or_else(default, Ok) {
        Ok(out) => out,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    println!("#1–#{before} 是前几期封面（旧→新），其后是候选");
    let mut sheet_args = vec![out.display().to_string()];
    sheet_args.extend(images);
    sheet_args.extend([
        "--cols".to_string(),
        "3".to_string(),
        "--width".to_string(),
        "1500".to_string(),
    ]);
    crate::sheet::run(&sheet_args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_and_filter() {
        assert!(
            filter("br")
                .unwrap()
                .contains("overlay=W-w-min(W\\,H)/30:H-h-min(W\\,H)/30:format=rgb")
        );
        assert!(
            filter("tl")
                .unwrap()
                .contains("overlay=min(W\\,H)/30:min(W\\,H)/30:")
        );
        assert!(filter("xx").is_none());
        // Same filter the template documented for the bottom-right corner.
        assert!(
            filter("br")
                .unwrap()
                .starts_with("[1][0]scale2ref=w='min(iw,ih)/6':h='ow/mdar'")
        );
    }
}
