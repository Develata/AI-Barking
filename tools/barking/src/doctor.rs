//! `barking doctor`: one pass over everything a host needs to make an issue
//! (docs/workflow/hosts.md), so an executor does not probe tools one shell
//! command at a time. It only reads: it runs `--version`-style probes and
//! checks which `.env` keys are set, never printing their values.

use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use crate::{card, shot};

/// Install hint for the current OS: (windows, macos, linux).
fn hint(w: &str, m: &str, l: &str) -> String {
    if cfg!(windows) {
        w.into()
    } else if cfg!(target_os = "macos") {
        m.into()
    } else {
        l.into()
    }
}

/// First line of `program args…` if it ran and exited 0.
fn probe(program: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let text = if text.trim().is_empty() {
        String::from_utf8_lossy(&out.stderr).into_owned()
    } else {
        text.into_owned()
    };
    Some(text.lines().next().unwrap_or("").trim().to_string())
}

struct Row {
    name: &'static str,
    /// What it is for, so a missing optional tool can be judged.
    used_by: &'static str,
    required: bool,
    result: Result<String, String>,
}

fn tool(
    name: &'static str,
    used_by: &'static str,
    required: bool,
    bin: &str,
    args: &[&str],
    install: String,
) -> Row {
    let result = probe(Path::new(bin), args).ok_or(install);
    Row {
        name,
        used_by,
        required,
        result,
    }
}

/// `.env` keys that must be non-empty, with what breaks without them.
const ENV_KEYS: [(&str, &str); 5] = [
    ("OPENLIST_URL", "offsite --upload"),
    ("OPENLIST_USERNAME", "offsite --upload"),
    ("OPENLIST_PASSWORD", "offsite --upload"),
    ("OPENLIST_ROOT", "offsite --upload"),
    ("BARKING_IDENTITY_HANDLES", "publish-check 身份检查"),
];

/// Keys among `found` with no value in any layer.
fn missing_keys<'a>(found: &[(&'a str, Option<crate::config::Layer>)]) -> Vec<&'a str> {
    found
        .iter()
        .filter(|(_, l)| l.is_none())
        .map(|(k, _)| *k)
        .collect()
}

/// `KEY 来自 层` for each found key, so a value set in the shell that masks
/// `.env` is visible (values are never printed).
fn layer_summary(found: &[(&str, Option<crate::config::Layer>)]) -> String {
    found
        .iter()
        .filter_map(|(k, l)| l.map(|l| format!("{k}：{}", l.label())))
        .collect::<Vec<_>>()
        .join("，")
}

/// What `doctor` says about `BARKING_EXECUTOR`; the value is never echoed.
fn executor_line(value: Option<&str>) -> String {
    use crate::review::Family;
    match value.map(Family::parse) {
        None => "BARKING_EXECUTOR 未设：review --run 须加 --executor".into(),
        Some(Ok(Family::Other(_))) => {
            "BARKING_EXECUTOR 已设，取值有效（按其他家族处理；若本是 claude、gpt 等，请核对拼写）"
                .into()
        }
        Some(Ok(_)) => "BARKING_EXECUTOR 已设，取值有效".into(),
        Some(Err(e)) => format!("BARKING_EXECUTOR 已设，但无效：{e}"),
    }
}

pub fn run(args: &[String]) -> ExitCode {
    if !args.is_empty() {
        eprintln!("用法：barking doctor");
        return ExitCode::from(2);
    }
    let root = match crate::repo_root() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: 不在仓库内：{e}");
            return ExitCode::from(2);
        }
    };
    let mut rows = Vec::new();

    let chrome = card::find_chrome();
    rows.push(Row {
        name: "Chrome",
        used_by: "card、shot 渲染",
        required: true,
        result: chrome.and_then(|p| {
            if p.is_file() {
                Ok(p.display().to_string())
            } else {
                Err(format!("{} 不存在（BARKING_CHROME 指错了？）", p.display()))
            }
        }),
    });
    let pdftotext = shot::pick_tool(&shot::poppler_dirs().unwrap_or_default(), "pdftotext");
    rows.push(Row {
        name: "poppler",
        used_by: "shot pdf、fetch 的 PDF 转文本（须支持 -bbox-layout）",
        required: true,
        result: match Command::new(&pdftotext).arg("-h").output() {
            Ok(o)
                if String::from_utf8_lossy(&o.stderr).contains("-bbox-layout")
                    || String::from_utf8_lossy(&o.stdout).contains("-bbox-layout") =>
            {
                Ok(pdftotext.display().to_string())
            }
            Ok(_) => Err(format!(
                "{} 不支持 -bbox-layout（多半是 xpdf 版）；设 BARKING_POPPLER 指向 poppler 的 bin",
                pdftotext.display()
            )),
            Err(_) => Err(hint(
                "scoop install poppler",
                "brew install poppler",
                "sudo apt install poppler-utils",
            )),
        },
    });
    let pdftoppm = shot::pick_tool(&shot::poppler_dirs().unwrap_or_default(), "pdftoppm");
    rows.push(Row {
        name: "pdftoppm",
        used_by: "shot pdf 渲页",
        required: true,
        result: probe(&pdftoppm, &["-v"])
            .or_else(|| {
                Command::new(&pdftoppm)
                    .arg("-v")
                    .output()
                    .ok()
                    .map(|o| {
                        String::from_utf8_lossy(&o.stderr)
                            .lines()
                            .next()
                            .unwrap_or("")
                            .to_string()
                    })
                    .filter(|l| !l.is_empty())
            })
            .ok_or_else(|| {
                hint(
                    "scoop install poppler",
                    "brew install poppler",
                    "sudo apt install poppler-utils",
                )
            }),
    });
    let langs = probe(Path::new("tesseract"), &["--version"]).map(|v| {
        let out = Command::new("tesseract").arg("--list-langs").output().ok();
        let list = out
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        (v, list.lines().any(|l| l.trim() == "chi_sim"))
    });
    rows.push(Row {
        name: "Tesseract",
        used_by: "card 批注图 OCR（须有 chi_sim）",
        required: true,
        result: match langs {
            Some((v, true)) => Ok(v),
            Some((v, false)) => Err(format!("{v} 缺中文语言包 chi_sim")),
            None => Err(hint(
                "scoop install tesseract tesseract-languages",
                "brew install tesseract tesseract-lang",
                "sudo apt install tesseract-ocr tesseract-ocr-chi-sim",
            )),
        },
    });
    rows.push(tool(
        "oxipng",
        "publish-check 压缩",
        true,
        "oxipng",
        &["--version"],
        hint(
            "scoop install oxipng",
            "cargo binstall oxipng",
            "cargo binstall oxipng",
        ),
    ));
    rows.push(tool(
        "git",
        "stage、ship",
        true,
        "git",
        &["--version"],
        "安装 git".into(),
    ));
    rows.push(tool(
        "opencli",
        "取证截图（之后另跑 opencli doctor 查浏览器扩展）",
        true,
        "opencli",
        &["--version"],
        "bun add -g @jackwener/opencli".into(),
    ));
    let codex = crate::config::get("BARKING_CODEX")
        .ok()
        .flatten()
        .unwrap_or_else(|| "codex".into());
    rows.push(tool(
        "codex",
        "review --reviewer codex、封面生图",
        false,
        &codex,
        &["--version"],
        "bun add -g @openai/codex，或设 BARKING_CODEX".into(),
    ));
    let claude = crate::config::get("BARKING_CLAUDE")
        .ok()
        .flatten()
        .unwrap_or_else(|| "claude".into());
    rows.push(tool(
        "claude",
        "review --reviewer claude",
        false,
        &claude,
        &["--version"],
        "bun add -g @anthropic-ai/claude-code，或设 BARKING_CLAUDE".into(),
    ));
    let timeout = ["timeout", "gtimeout"]
        .iter()
        .find_map(|t| probe(Path::new(t), &["--version"]).map(|v| format!("{t}：{v}")));
    rows.push(Row {
        name: "timeout",
        used_by: "review --effort medium 限时",
        required: false,
        result: timeout
            .ok_or_else(|| hint("Git Bash 自带", "brew install coreutils", "coreutils 自带")),
    });
    rows.push(tool(
        "ffmpeg",
        "批注底图 OCR 放大、往期封面角标",
        false,
        "ffmpeg",
        &["-version"],
        hint(
            "scoop install ffmpeg",
            "brew install ffmpeg",
            "sudo apt install ffmpeg",
        ),
    ));

    let cfg = match crate::config::for_dir(&root) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let found: Vec<(&str, Option<crate::config::Layer>)> = ENV_KEYS
        .iter()
        .map(|(k, _)| (*k, cfg.lookup(k).map(|(_, l)| l)))
        .collect();
    let missing = missing_keys(&found);
    rows.push(Row {
        name: ".env",
        used_by: "offsite 上传、publish-check 身份检查",
        required: true,
        result: if missing.is_empty() {
            Ok(format!(
                "{} 个必填键均已设置（{}）",
                ENV_KEYS.len(),
                layer_summary(&found)
            ))
        } else if !root.join(".env").is_file() {
            Err(format!(
                "缺 .env：照 .env.example 建，值从旧主机拷，不入库、不贴进对话；未设置：{}",
                missing.join("、")
            ))
        } else {
            Err(format!("未设置：{}", missing.join("、")))
        },
    });
    println!("{}", executor_line(cfg.get("BARKING_EXECUTOR").as_deref()));

    let mut bad = 0;
    for r in &rows {
        match &r.result {
            Ok(v) => println!("ok    {:<9} {v}", r.name),
            Err(e) => {
                let tag = if r.required {
                    bad += 1;
                    "缺失 "
                } else {
                    "可选 "
                };
                println!("{tag} {:<9} {e}（用于 {}）", r.name, r.used_by);
            }
        }
    }
    println!("-- {bad} 项必需的缺失");
    if bad > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn executor_line_judges_without_echoing() {
        assert!(executor_line(None).contains("未设"));
        for ok in ["claude", "minimax", "qwen"] {
            let line = executor_line(Some(ok));
            assert!(
                line.contains("取值有效") && !line.contains("qwen"),
                "{line}"
            );
        }
        let bad = executor_line(Some("sk/secret"));
        assert!(bad.contains("无效") && !bad.contains("secret"), "{bad}");
    }

    #[test]
    fn env_keys_missing_and_layers() {
        use crate::config::Layer;
        let found = [
            ("OPENLIST_URL", Some(Layer::DotEnv)),
            ("OPENLIST_ROOT", None),
            ("BARKING_IDENTITY_HANDLES", Some(Layer::Env)),
        ];
        assert_eq!(missing_keys(&found), ["OPENLIST_ROOT"]);
        assert_eq!(
            layer_summary(&found),
            "OPENLIST_URL：.env，BARKING_IDENTITY_HANDLES：环境变量"
        );
    }

    #[test]
    fn reported_keys_are_known_machine_keys() {
        for (key, _) in ENV_KEYS {
            assert!(crate::config::MACHINE_KEYS.contains(&key), "{key}");
        }
    }
}
