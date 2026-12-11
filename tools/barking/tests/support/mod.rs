mod site;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub use site::PAGES;
pub const ISSUE: &str = "docs/2701/0102";
const CLI: &str = env!("CARGO_BIN_EXE_barking");

pub struct Case {
    pub root: PathBuf,
    pub repo: PathBuf,
    pub site: site::Site,
    calls: Vec<Value>,
}

/// Isolate both the content repository and the product's browser/screenshot scratch.
/// Failed assertions keep the same artifacts as an explicitly recorded success.
pub fn exercise(name: &str, scenario: impl FnOnce(&mut Case)) {
    let destination = std::env::var_os("BARKING_ACCEPTANCE_OUT");
    let base = destination
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    fs::create_dir_all(&base).unwrap();
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::path::absolute(base)
        .unwrap()
        .join(format!("barking-{name}-{}-{stamp}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let repo = root.join("repo");
    fs::create_dir_all(repo.join(ISSUE).join("images")).unwrap();
    fs::create_dir(repo.join(ISSUE).join("sources")).unwrap();
    fs::create_dir(root.join("tmp")).unwrap();
    let mut case = Case {
        root,
        repo,
        site: site::Site::start(),
        calls: vec![],
    };
    let result = catch_unwind(AssertUnwindSafe(|| {
        // Also gives this fixture its own config root when artifacts live inside a checkout.
        let init = Command::new("git")
            .args(["init", "--quiet", "--template="])
            .current_dir(&case.repo)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .unwrap();
        assert!(
            init.status.success(),
            "git init: {}",
            String::from_utf8_lossy(&init.stderr)
        );
        fs::write(case.repo.join("EDITORIAL.md"), "# Acceptance fixture\n").unwrap();
        scenario(&mut case);
    }));
    if result.is_err() || destination.is_some() {
        let inputs: &[(&str, &[u8])] = match name {
            "cards" => &[("card.html", include_bytes!("../fixtures/card.html"))],
            "draft-review" => &[
                ("reviewer.sh", include_bytes!("../fixtures/reviewer.sh")),
                (
                    "style-review.md",
                    include_bytes!("../../../../templates/style-review.md"),
                ),
                (
                    "reverse-review.md",
                    include_bytes!("../../../../templates/reverse-review.md"),
                ),
            ],
            _ => &PAGES,
        };
        let fixtures: Value = inputs
            .iter()
            .map(|&(page, bytes)| (page, json!(sha256(bytes))))
            .collect();
        let failure = result.as_ref().err().map(|e| {
            e.downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| e.downcast_ref::<&str>().copied())
                .unwrap_or("验收过程异常退出")
        });
        let receipt = json!({
            "case": name, "status": if result.is_ok() { "PASS" } else { "FAIL" },
            "failure": failure,
            "os": std::env::consts::OS, "arch": std::env::consts::ARCH,
            "binary_sha256": sha256(&fs::read(CLI).unwrap()), "fixture_sha256": fixtures,
            "commands": case.calls,
        });
        fs::write(
            case.root.join("receipt.json"),
            serde_json::to_vec_pretty(&receipt).unwrap(),
        )
        .unwrap();
        eprintln!("验收现场 {}", case.root.display());
    } else {
        fs::remove_dir_all(&case.root).unwrap();
    }
    if let Err(error) = result {
        resume_unwind(error);
    }
}

pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

impl Case {
    pub fn file(&self, path: &str) -> PathBuf {
        self.repo.join(ISSUE).join(path)
    }

    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.file(path)).unwrap()
    }

    pub fn jsonl(&self, path: &str) -> Vec<Value> {
        self.read(path)
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    pub fn cli(&mut self, args: &[&str], expected: i32) -> String {
        self.cli_env(args, expected, &[])
    }

    pub fn cli_env(&mut self, args: &[&str], expected: i32, paths: &[(&str, &Path)]) -> String {
        let log_name = format!("command-{:02}.log", self.calls.len() + 1);
        let log_path = self.root.join(&log_name);
        let log = File::create(&log_path).unwrap();
        let tmp = self.root.join("tmp");
        let mut command = Command::new(CLI);
        command
            .args(args)
            .current_dir(&self.repo)
            .stdin(Stdio::null())
            .stdout(log.try_clone().unwrap())
            .stderr(log)
            .env("TMPDIR", &tmp)
            .env("TEMP", &tmp)
            .env("TMP", &tmp)
            .env("NO_PROXY", "127.0.0.1,localhost")
            .env("no_proxy", "127.0.0.1,localhost");
        for key in [
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "http_proxy",
            "https_proxy",
            "all_proxy",
            "GIT_DIR",
            "GIT_WORK_TREE",
        ] {
            command.env_remove(key);
        }
        for (key, path) in paths {
            command.env(key, path);
        }
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let start = Instant::now();
        let mut child = command.spawn().unwrap();
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break Some(status);
            }
            if start.elapsed() > Duration::from_secs(120) {
                stop(&mut child);
                break None;
            }
            thread::sleep(Duration::from_millis(25));
        };
        let elapsed = start.elapsed();
        let output = fs::read_to_string(log_path).unwrap();
        self.calls.push(json!({
            "args": args, "expected_exit": expected, "exit": status.and_then(|s| s.code()),
            "timed_out": status.is_none(), "elapsed_ms": elapsed.as_millis(),
            "output_bytes": output.len(), "log": log_name,
        }));
        assert_eq!(
            status.and_then(|s| s.code()),
            Some(expected),
            "barking {args:?}\n{output}"
        );
        output
    }
}

fn stop(child: &mut Child) {
    #[cfg(unix)]
    let _ = Command::new("kill")
        .args(["-KILL", "--", &format!("-{}", child.id())])
        .output();
    #[cfg(windows)]
    let _ = Command::new("taskkill")
        .args(["/PID", &child.id().to_string(), "/T", "/F"])
        .output();
    let _ = child.kill();
    let _ = child.wait();
}

pub fn png_pixels(path: &Path) -> (u32, u32, Vec<u8>) {
    let reader = std::io::BufReader::new(File::open(path).unwrap());
    let mut decoder = png::Decoder::new(reader);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut data).unwrap();
    data.truncate(frame.buffer_size());
    assert_eq!(frame.bit_depth, png::BitDepth::Eight);
    let rgba = match frame.color_type {
        png::ColorType::Grayscale => data.into_iter().flat_map(|v| [v, v, v, 255]).collect(),
        png::ColorType::GrayscaleAlpha => data
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Rgb => data
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::Rgba => data,
        png::ColorType::Indexed => unreachable!("EXPAND removes the palette"),
    };
    (frame.width, frame.height, rgba)
}
