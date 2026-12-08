//! `barking offsite`: files that stay out of git are recorded in
//! `sources/offsite.tsv` and, with `--upload`, copied to OpenList under
//! `<OPENLIST_ROOT>/<YYMM>/<MMDD>/`: every image under `images/` and the PDFs,
//! page archives, screenshots and media under `sources/` (patterns in
//! `.gitignore`). Files are uploaded individually, several at a time, never
//! zipped. Workflow: docs/workflow/publish.md.
//!
//! `[offsite]` in `barking.toml` can pin the archive directory, make
//! `offsite.tsv` mean "uploaded and verified" and narrow what is archived.
//! `--check-remote` logs in and lists the archive directory without uploading.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::config::{Config, OffsiteRules};

pub(crate) const MANIFEST: &str = "offsite.tsv";
const MANIFEST_HEADER: &str = "# 存于 OpenList 的文件（见 docs/workflow/publish.md；1002 期起图片与原件不入 Git，更早期次的图片与原件已于历史改写时移出 Git，仍在网盘）。列：相对期次目录的路径	字节数	SHA-256";
const USAGE: &str =
    "用法：barking offsite <期次目录>... [--upload [--jobs N]]，或 barking offsite --check-remote";
/// `[offsite] verified_manifest`: first line of a manifest whose files were
/// all found on OpenList with their local size.
const VERIFIED: &str = "# openlist: size-verified";
const UNVERIFIED: &str = "# local inventory only; not uploaded";
const VERIFIED_HEADER: &str = "# 列：相对期次目录的路径\t字节数\t本地 SHA-256";
/// `[offsite] verified_manifest`: where a listing goes (git-ignored).
const LOCAL_MANIFEST: &str = "offsite-local.tsv";
/// Uploads in flight. A put returns only after OpenList has stored the file
/// in its backend, so each file cost ~2 s of waiting whatever its size
/// (serial runs of 1024–1026: 125–170 files in 290–538 s). Four overlap that
/// wait while staying gentle on cloud-drive rate limits.
const DEFAULT_JOBS: usize = 4;
const MAX_JOBS: usize = 16;
/// Tries per file; try `n` failing waits `RETRY_WAIT * n` before the next.
const PUT_ATTEMPTS: u32 = 3;
const RETRY_WAIT: Duration = Duration::from_secs(3);
/// Re-listings while an uploaded file is still absent: a fresh file can be
/// missing from a lookup for a moment (0928 run, 2026-10-01).
const VERIFY_RETRIES: u32 = 3;
const VERIFY_WAIT: Duration = Duration::from_secs(2);

/// One git-ignored file of an issue. Owned strings: entries are few and are
/// used after the `git ls-files` output buffer is gone.
pub(crate) struct Entry {
    /// Path relative to the issue directory, `/`-separated.
    pub(crate) rel: String,
    pub(crate) abs: PathBuf,
    pub(crate) size: u64,
    pub(crate) sha256: String,
}

#[derive(Debug, PartialEq, Eq)]
struct Opts {
    dirs: Vec<String>,
    upload: bool,
    jobs: usize,
}

pub fn run(args: &[String]) -> ExitCode {
    if args == ["--check-remote"] {
        let checked = crate::repo_root()
            .map_err(|e| e.to_string())
            .and_then(|root| Settings::load(&*crate::config::for_dir(&root)?))
            .and_then(|settings| check_remote(&settings));
        return match checked {
            Ok(()) => {
                println!("OpenList 登录及归档目录读取成功；未上传");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let opts = match parse_args(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    // Logged in on first use, so listing alone needs no credentials.
    let mut client: Option<OpenList> = None;
    let mut client_root: Option<PathBuf> = None;
    let mut failed = 0usize;
    for d in &opts.dirs {
        // The rules and the account are those of the repository holding the
        // issue, wherever the command is run from.
        let root = match crate::config::find_root(Path::new(d))
            .or_else(|_| crate::repo_root().map_err(|e| e.to_string()))
        {
            Ok(r) => r,
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(2);
            }
        };
        if client_root.as_ref() != Some(&root) {
            client = None;
            client_root = Some(root.clone());
        }
        println!("== {d}");
        match process(&root, Path::new(d), opts.upload, opts.jobs, &mut client) {
            Ok(n) => failed += n,
            Err(e) => {
                println!("error: {e}");
                failed += 1;
            }
        }
    }
    println!("-- {failed} 个失败");
    if failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn parse_args(args: &[String]) -> Result<Opts, String> {
    let mut opts = Opts {
        dirs: Vec::new(),
        upload: false,
        jobs: DEFAULT_JOBS,
    };
    let mut jobs_given = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--upload" => opts.upload = true,
            "--jobs" => {
                opts.jobs = parse_jobs(it.next().ok_or("--jobs 缺少取值")?)?;
                jobs_given = true;
            }
            s if s.starts_with("--jobs=") => {
                opts.jobs = parse_jobs(&s["--jobs=".len()..])?;
                jobs_given = true;
            }
            s if s.starts_with("--") => return Err(format!("未知选项 {s}")),
            _ => opts.dirs.push(a.clone()),
        }
    }
    if opts.dirs.is_empty() {
        return Err("缺少期次目录".into());
    }
    if jobs_given && !opts.upload {
        return Err("--jobs 只用于 --upload".into());
    }
    Ok(opts)
}

fn parse_jobs(s: &str) -> Result<usize, String> {
    match s.parse::<usize>() {
        Ok(n) if (1..=MAX_JOBS).contains(&n) => Ok(n),
        _ => Err(format!("--jobs 须为 1–{MAX_JOBS} 的整数，得到「{s}」")),
    }
}

/// Returns the number of files that failed to upload.
pub(crate) fn process(
    root: &Path,
    dir: &Path,
    upload: bool,
    jobs: usize,
    client: &mut Option<OpenList>,
) -> Result<usize, String> {
    let (yymm, mmdd) = issue_key(root, dir)?;
    let config = crate::config::for_dir(root)?;
    let verified = config.offsite().verified_manifest;
    let entries = ignored_files(root, &yymm, &mmdd)?;
    let issue = root.join("docs").join(&yymm).join(&mmdd);
    if upload {
        check_upload_set(&issue, &entries)?;
    }
    if entries.is_empty() {
        println!("没有不入库的原件");
        return Ok(0);
    }
    if !verified {
        write_manifest(&issue, &entries)?;
    }
    if !upload {
        if verified {
            write_state(&issue, LOCAL_MANIFEST, UNVERIFIED, &entries)?;
        }
        return Ok(0);
    }
    // Fingerprints of the last verified upload: a file that changed without
    // changing size must be sent again.
    let previous = if verified {
        // Before anything is sent: the manifest must be writable afterwards.
        checked_manifest_path(&issue, MANIFEST)?;
        verified_fingerprints(&issue)
    } else {
        HashMap::new()
    };

    if client.is_none() {
        *client = Some(OpenList::connect(&Settings::load(&config)?, jobs)?);
    }
    let Some(ol) = client.as_ref() else {
        unreachable!("client was just set")
    };
    // (remote path, local size), index-aligned with `entries`.
    let files: Vec<(String, u64)> = entries
        .iter()
        .map(|e| (format!("{}/{yymm}/{mmdd}/{}", ol.root, e.rel), e.size))
        .collect();

    // One listing per remote directory instead of one lookup per file.
    let (remote, unlisted) = ol.snapshot(parents(&files, 0..files.len()));
    let mut todo = unmatched(&files, &remote, 0..files.len());
    if verified {
        todo.extend((0..files.len()).filter(|&i| {
            let e = &entries[i];
            remote.get(&files[i].0) == Some(&files[i].1)
                && previous
                    .get(&e.rel)
                    .is_none_or(|(size, sha)| *size != e.size || *sha != e.sha256)
        }));
    }
    let skipped = files.len() - todo.len();
    let same = if verified {
        "且本地指纹未变"
    } else {
        "大小一致"
    };
    if todo.is_empty() {
        if verified {
            println!("远端已有全部 {skipped} 个文件，{same}");
            write_state(&issue, MANIFEST, VERIFIED, &entries)?;
        } else {
            println!("远端已有全部 {skipped} 个文件，{same}，跳过");
        }
        return Ok(0);
    }
    let missing: BTreeSet<String> = unlisted
        .into_iter()
        .map(|(d, e)| {
            let shown = ol.shown(&d);
            if e.contains("object not found") {
                println!("note: 远端还没有 {shown}，该目录的文件全部上传");
            } else {
                println!("note: 远端列不出 {shown}（{e}），按空目录处理");
            }
            d
        })
        .collect();
    let mode = match jobs {
        1 => "串行".to_string(),
        n => format!("{n} 路并发"),
    };
    let kept = if verified {
        "远端大小一致且本地指纹未变"
    } else {
        "远端已有且大小一致"
    };
    println!(
        "上传 {} 个（{mode}），{kept}、跳过 {skipped} 个",
        todo.len()
    );

    // The first file into a directory the remote lacks goes alone, so that
    // the concurrent puts find the directory instead of all creating it.
    let (seeds, rest) = split_seeds(&files, &todo, &missing);
    let done = AtomicUsize::new(0);
    let put = |&i: &usize| {
        let r = put_with_retry(ol, &entries[i], &files[i].0, verified);
        let k = done.fetch_add(1, Ordering::Relaxed) + 1;
        match &r {
            Ok(()) => println!("put [{k}/{}]: {}", todo.len(), entries[i].rel),
            Err(err) => println!("error: {}: {err}", entries[i].rel),
        }
        r.is_ok()
    };
    let seeds_ok: Vec<bool> = seeds.iter().map(&put).collect();
    let (rest, blocked) = drop_dead_dirs(&files, &seeds, &seeds_ok, rest);
    if !blocked.is_empty() {
        println!(
            "error: 有新目录的首个文件没传上，目录多半没建起来；同目录其余 {} 个文件不再尝试",
            blocked.len()
        );
    }
    let rest_ok = run_pool(&rest, jobs, put);

    let mut sent = Vec::new();
    let mut failed = blocked.len();
    for (&i, ok) in seeds
        .iter()
        .chain(&rest)
        .zip(seeds_ok.into_iter().chain(rest_ok))
    {
        if ok {
            sent.push(i);
        } else {
            failed += 1;
        }
    }
    let uploaded = sent.len();
    let bad = verify(ol, &entries, &files, sent);
    failed += bad;
    println!(
        "已上传并核对 {} 个，跳过 {skipped} 个，失败 {failed} 个",
        uploaded - bad
    );
    if verified && failed == 0 {
        write_state(&issue, MANIFEST, VERIFIED, &entries)?;
    }
    Ok(failed)
}

/// Reads the file once and puts it, up to `PUT_ATTEMPTS` tries. With
/// `unchanged`, the bytes must still be the ones the manifest will vouch for.
fn put_with_retry(ol: &OpenList, e: &Entry, remote: &str, unchanged: bool) -> Result<(), String> {
    let bytes = fs::read(&e.abs).map_err(|err| format!("读取失败：{err}"))?;
    if unchanged && sha256_hex(&bytes) != e.sha256 {
        return Err("文件在生成清单后发生变更，请重新运行".into());
    }
    let mut attempt = 1;
    loop {
        match ol.put(remote, &bytes) {
            Ok(()) => return Ok(()),
            Err(err) if attempt == PUT_ATTEMPTS => {
                return Err(format!("上传 {PUT_ATTEMPTS} 次都失败，最后一次：{err}"));
            }
            Err(err) => {
                println!("retry: {}（第 {attempt} 次上传失败：{err}）", e.rel);
                std::thread::sleep(RETRY_WAIT * attempt);
                attempt += 1;
            }
        }
    }
}

/// Re-lists the directories of the uploaded files `sent` (indices into
/// `files`) and reports every file whose remote size is not the local one.
/// Returns how many.
fn verify(ol: &OpenList, entries: &[Entry], files: &[(String, u64)], sent: Vec<usize>) -> usize {
    let mut pending = sent;
    let mut round = 0;
    let (remote, unlisted) = loop {
        let (remote, unlisted) = ol.snapshot(parents(files, pending.iter().copied()));
        pending = unmatched(files, &remote, pending);
        // Only an absent file is worth waiting for; a wrong size stays wrong.
        if round == VERIFY_RETRIES || pending.iter().all(|&i| remote.contains_key(&files[i].0)) {
            break (remote, unlisted);
        }
        round += 1;
        std::thread::sleep(VERIFY_WAIT);
    };
    for &i in &pending {
        match remote.get(&files[i].0) {
            Some(s) => println!(
                "error: {}: 上传后远端 {s} 字节，本地 {} 字节",
                entries[i].rel, files[i].1
            ),
            None => println!("error: {}: 上传后远端查不到该文件", entries[i].rel),
        }
    }
    if !pending.is_empty() {
        for (d, e) in unlisted {
            println!("note: 核对时列不出 {}（{e}）", ol.shown(&d));
        }
    }
    pending.len()
}

/// The remote directories holding `files[i]` for each `i`, deduplicated.
fn parents(files: &[(String, u64)], idx: impl IntoIterator<Item = usize>) -> BTreeSet<&str> {
    idx.into_iter().map(|i| parent(&files[i].0)).collect()
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(d, _)| d)
}

/// The indices among `idx` whose file is absent from `remote` or has another
/// size there, in the order given.
fn unmatched(
    files: &[(String, u64)],
    remote: &HashMap<String, u64>,
    idx: impl IntoIterator<Item = usize>,
) -> Vec<usize> {
    idx.into_iter()
        .filter(|&i| remote.get(&files[i].0) != Some(&files[i].1))
        .collect()
}

/// Splits `todo` into the first file of each directory in `missing`, to be
/// sent one at a time, and the rest; both keep `todo`'s order.
fn split_seeds(
    files: &[(String, u64)],
    todo: &[usize],
    missing: &BTreeSet<String>,
) -> (Vec<usize>, Vec<usize>) {
    let mut seeded = BTreeSet::new();
    todo.iter().partition(|&&i| {
        let d = parent(&files[i].0);
        missing.contains(d) && seeded.insert(d)
    })
}

/// Splits `rest` into the files to send and those in a directory whose seed
/// failed: that directory was most likely not created, and each of its files
/// would fail the same way after three tries (1026 test run against a bad
/// root: 170 files, 6.5 minutes of retries).
fn drop_dead_dirs(
    files: &[(String, u64)],
    seeds: &[usize],
    seeds_ok: &[bool],
    rest: Vec<usize>,
) -> (Vec<usize>, Vec<usize>) {
    let dead: BTreeSet<&str> = seeds
        .iter()
        .zip(seeds_ok)
        .filter(|&(_, &ok)| !ok)
        .map(|(&i, _)| parent(&files[i].0))
        .collect();
    rest.into_iter()
        .partition(|&i| !dead.contains(parent(&files[i].0)))
}

/// Runs `f` on every item with up to `jobs` threads; results come back in
/// input order. Each worker claims the next unclaimed index, so a slow file
/// holds up only its own thread.
fn run_pool<T: Sync, R: Send>(items: &[T], jobs: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    if items.is_empty() {
        return Vec::new();
    }
    let next = AtomicUsize::new(0);
    let mut out: Vec<(usize, R)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..jobs.clamp(1, items.len()))
            .map(|_| {
                s.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(i) else { break };
                        done.push((i, f(item)));
                    }
                    done
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
            .collect()
    });
    out.sort_by_key(|&(i, _)| i);
    out.into_iter().map(|(_, r)| r).collect()
}
/// `docs/<YYMM>/<MMDD>` relative to the repo root, both four ASCII digits.
fn issue_key(root: &Path, dir: &Path) -> Result<(String, String), String> {
    let abs = dir
        .canonicalize()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let rel = abs
        .strip_prefix(&root)
        .map_err(|_| format!("{} 不在仓库内", dir.display()))?;
    let parts: Vec<&str> = rel
        .components()
        .filter_map(|c| c.as_os_str().to_str())
        .collect();
    match parts.as_slice() {
        ["docs", m, d] if crate::is_four_digits(m) && crate::is_four_digits(d) => {
            Ok((m.to_string(), d.to_string()))
        }
        _ => Err(format!(
            "{} 不是 docs/<YYMM>/<MMDD> 期次目录",
            rel.display()
        )),
    }
}

/// Files under the issue that match the offsite rules. `--cached` adds files
/// committed before the rules existed (0928 and earlier originals, older
/// backup images): they stay in git but are archived offsite too.
pub(crate) fn ignored_files(root: &Path, yymm: &str, mmdd: &str) -> Result<Vec<Entry>, String> {
    let materials_only = crate::config::for_dir(root)?.offsite().materials_only;
    let prefix = format!("docs/{yymm}/{mmdd}/");
    let mut entries = Vec::new();
    for path in git_ls_files(
        root,
        &["--cached", "--others", "--ignored", "--exclude-standard"],
        &prefix,
    )? {
        let Some(rel) = path.strip_prefix(&prefix) else {
            continue;
        };
        if materials_only && !is_backup_material(rel) {
            continue;
        }
        let abs = root.join(&path);
        if materials_only {
            refuse_links(root, &path)?;
        }
        let bytes = fs::read(&abs).map_err(|e| format!("{path}: {e}"))?;
        entries.push(Entry {
            rel: rel.to_string(),
            abs,
            size: bytes.len() as u64,
            sha256: sha256_hex(&bytes),
        });
    }
    entries.sort_by(|a, b| a.rel.cmp(&b.rel));
    Ok(entries)
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// `.env*` (except the example), `cookies.*`, `storage-state*.json`, or
/// anything under `.playwright-cli/`: names that carry credentials or a
/// logged-in browser session.
pub(crate) fn is_secret_name(rel: &str) -> bool {
    let lower = rel.to_lowercase();
    if lower.split('/').any(|c| c == ".playwright-cli") {
        return true;
    }
    let base = lower.rsplit('/').next().unwrap_or("");
    (base.starts_with(".env") && base != ".env.example")
        || base.starts_with("cookies.")
        || (base.starts_with("storage-state") && base.ends_with(".json"))
}

/// Paths in the old manifest (`old`, as [`parse_manifest`] gives
/// them) that the rewritten manifest would lose because they are not among
/// the offsite files found now (`present`). In manifest order, deduplicated.
pub(crate) fn missing_offsite(
    old: &[(String, u64, String)],
    present: &BTreeSet<&str>,
) -> Vec<String> {
    let mut seen = BTreeSet::new();
    old.iter()
        .map(|(p, _, _)| p.as_str())
        .filter(|p| !present.contains(p) && seen.insert(*p))
        .map(str::to_string)
        .collect()
}

/// Checks on what an upload is about to send and record, made before the
/// manifest is rewritten and before any request: once a file has left the
/// machine, a later gate cannot take it back.
fn check_upload_set(issue: &Path, entries: &[Entry]) -> Result<(), String> {
    let names = |keep: fn(&str) -> bool| -> Vec<&str> {
        entries
            .iter()
            .map(|e| e.rel.as_str())
            .filter(|p| keep(p))
            .collect()
    };
    let secrets = names(is_secret_name);
    if !secrets.is_empty() {
        return Err(format!(
            "不入库原件里有凭据或会话状态类文件，不登记、不上传：{}",
            secrets.join("、")
        ));
    }
    let backslash = names(|p| p.contains('\\'));
    if !backslash.is_empty() {
        return Err(format!(
            "文件名含反斜杠（OpenList 会当成目录分隔符），先改名：{}",
            backslash.join("、")
        ));
    }
    let path = issue.join("sources").join(MANIFEST);
    let old = match fs::read_to_string(&path) {
        Ok(t) => parse_manifest(&t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let present: BTreeSet<&str> = entries.iter().map(|e| e.rel.as_str()).collect();
    let missing = missing_offsite(&old, &present);
    if !missing.is_empty() {
        let shown: Vec<&str> = missing.iter().take(10).map(String::as_str).collect();
        return Err(format!(
            "sources/{MANIFEST} 已登记、但本地不在不入库原件里的文件有 {} 个：{}{}。重写清单会丢掉它们的大小与 SHA-256，未写入、未上传；先从 OpenList 取回，确属删除的手动从清单删行",
            missing.len(),
            shown.join("、"),
            if missing.len() > shown.len() {
                " 等"
            } else {
                ""
            }
        ));
    }
    Ok(())
}

/// `[offsite] materials_only`: images under `images/`; images, documents,
/// saved pages and media under `sources/`. No hidden or control-character
/// names.
fn is_backup_material(rel: &str) -> bool {
    if rel.chars().any(char::is_control) || rel.split('/').any(|part| part.starts_with('.')) {
        return false;
    }
    let ext = Path::new(rel)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let image = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif");
    let document = matches!(
        ext.as_str(),
        "pdf"
            | "wps"
            | "doc"
            | "docx"
            | "htm"
            | "html"
            | "mp4"
            | "webm"
            | "mov"
            | "mp3"
            | "m4a"
            | "wav"
    );
    (rel.starts_with("images/") && image) || (rel.starts_with("sources/") && (image || document))
}

/// The repository-relative `path` must be a regular file reached without any
/// symlink, so nothing outside the issue can be uploaded under its name.
fn refuse_links(root: &Path, path: &str) -> Result<(), String> {
    let at = |e: std::io::Error| format!("{path}: {e}");
    let abs = root.join(path);
    let expected = root.canonicalize().map_err(|e| e.to_string())?.join(path);
    if abs.canonicalize().map_err(at)? != expected
        || !fs::symlink_metadata(&abs).map_err(at)?.is_file()
    {
        return Err(format!("拒绝归档非普通文件或符号链接：{path}"));
    }
    Ok(())
}

/// `sources/<name>` of the issue, refused unless `sources` is a plain
/// directory (created if absent) and the file, if present, a plain file.
fn checked_manifest_path(issue: &Path, name: &str) -> Result<PathBuf, String> {
    let sources = issue.join("sources");
    match fs::symlink_metadata(&sources) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err("sources 必须是普通目录".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir(&sources).map_err(|e| format!("{}: {e}", sources.display()))?;
        }
        Err(e) => return Err(format!("{}: {e}", sources.display())),
    }
    let path = sources.join(name);
    match fs::symlink_metadata(&path) {
        Ok(meta) if meta.is_file() => Ok(path),
        Ok(_) => Err("归档清单必须是普通文件".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(path),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// `git ls-files -z <flags> -- <pathspec>`, as repo-relative `/` paths.
pub(crate) fn git_ls_files(
    root: &Path,
    flags: &[&str],
    pathspec: &str,
) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .current_dir(root)
        .arg("ls-files")
        .args(flags)
        .args(["-z", "--", pathspec])
        .output()
        .map_err(|e| format!("无法运行 git：{e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files 失败：{}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    out.stdout
        .split(|&b| b == 0)
        .filter(|s| !s.is_empty())
        .map(|raw| String::from_utf8(raw.to_vec()).map_err(|_| "git 输出了非 UTF-8 路径".into()))
        .collect()
}

/// Write `text` unless the file already holds it; the working copy may have
/// CRLF (`core.autocrlf`), so compare with line endings folded.
pub(crate) fn write_if_changed(path: &Path, text: &str, what: &str) -> Result<(), String> {
    let current = fs::read_to_string(path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    if current == text {
        println!("{} 未变（{what}）", path.display());
    } else {
        fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("写入 {}（{what}）", path.display());
    }
    Ok(())
}

/// Rows of an `offsite.tsv`: `(issue-relative path, bytes, sha256)`.
/// Comment lines and malformed rows are skipped.
pub(crate) fn parse_manifest(text: &str) -> Vec<(String, u64, String)> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.split('\t');
            let path = f.next()?.trim();
            let size = f.next()?.trim().parse().ok()?;
            let sha = f.next()?.trim();
            (!path.is_empty()).then(|| (path.to_string(), size, sha.to_string()))
        })
        .collect()
}

pub(crate) fn write_manifest(issue: &Path, entries: &[Entry]) -> Result<(), String> {
    write_rows(
        &issue.join("sources").join(MANIFEST),
        format!("{MANIFEST_HEADER}\n"),
        entries,
    )
}

/// A `verified_manifest` file: the state line, the header, the rows.
fn write_state(issue: &Path, name: &str, state: &str, entries: &[Entry]) -> Result<(), String> {
    write_rows(
        &checked_manifest_path(issue, name)?,
        format!("{state}\n{VERIFIED_HEADER}\n"),
        entries,
    )
}

fn write_rows(path: &Path, mut text: String, entries: &[Entry]) -> Result<(), String> {
    for e in entries {
        text.push_str(&format!("{}\t{}\t{}\n", e.rel, e.size, e.sha256));
    }
    write_if_changed(path, &text, &format!("{} 个文件", entries.len()))
}

/// `(size, sha256)` per path of the last verified `offsite.tsv`; empty when it
/// is absent or was not written by a verified upload.
fn verified_fingerprints(issue: &Path) -> HashMap<String, (u64, String)> {
    fs::read_to_string(issue.join("sources").join(MANIFEST))
        .ok()
        .filter(|text| text.lines().next() == Some(VERIFIED))
        .map(|text| {
            parse_manifest(&text)
                .into_iter()
                .map(|(path, size, sha)| (path, (size, sha)))
                .collect()
        })
        .unwrap_or_default()
}

/// Minimal OpenList API client: `/api/auth/login`, `/api/fs/list`, `/api/fs/put`
/// (OpenListTeam/OpenList `server/router.go`, `server/handles/fsread.go`,
/// `server/handles/fsup.go`). Shared by reference across the upload threads:
/// `ureq::Agent` is `Send + Sync` and pools connections internally.
pub(crate) struct OpenList {
    agent: ureq::Agent,
    base: String,
    token: String,
    /// Archive root: leading `/`, no trailing `/` (empty for the user's base path).
    root: String,
    /// Values no message may show; see `redact`.
    hidden: Vec<String>,
}

/// Adds `value` and the spellings a server or the HTTP client might echo to
/// `hidden`, longest first. Strings under three characters would blank out
/// ordinary words and identify nothing.
fn hide(hidden: &mut Vec<String>, value: &str) {
    let bare = value.trim_matches('/');
    for v in [value, bare, &encode_path(value), &encode_path(bare)] {
        if v.chars().count() >= 3 && !hidden.iter().any(|h| h == v) {
            hidden.push(v.to_string());
        }
    }
    hidden.sort_by_key(|h| std::cmp::Reverse(h.len()));
}

/// Remote errors can carry the server, the account or the archive path (the
/// server's own `message`, or a URL in a client error).
fn redact(text: &str, hidden: &[String]) -> String {
    hidden
        .iter()
        .fold(text.to_string(), |t, h| t.replace(h.as_str(), "***"))
}

/// What a login needs, with the `[offsite]` guards already applied.
struct Settings {
    base: String,
    username: String,
    password: String,
    root: String,
    pinned: Option<Pinned>,
}

struct Pinned {
    rules: OffsiteRules,
    /// `OPENLIST_ACCOUNT_BASE_PATH`: the account base path this machine is
    /// allowed to write under, when it is neither `/` nor the pinned root.
    account: Option<String>,
}

impl Settings {
    /// The secret-class values known before any request.
    fn hidden(&self) -> Vec<String> {
        let mut hidden = Vec::new();
        let account = self.pinned.as_ref().and_then(|p| p.account.as_deref());
        for v in [&self.base, &self.username, &self.password, &self.root] {
            hide(&mut hidden, v);
        }
        hide(&mut hidden, account.unwrap_or(""));
        if let Some((_, rest)) = self.base.split_once("://") {
            let authority = rest.split('/').next().unwrap_or(rest);
            let host = authority.rsplit('@').next().unwrap_or(authority);
            hide(&mut hidden, authority);
            hide(&mut hidden, host);
            hide(&mut hidden, host.rsplit_once(':').map_or(host, |(h, _)| h));
        }
        hidden
    }

    fn load(cfg: &Config) -> Result<Self, String> {
        let get = |k: &str| {
            cfg.get(k)
                .ok_or_else(|| format!("缺少 {k}（写入 .env，键名见 .env.example）"))
        };
        let rules = cfg.offsite();
        Settings::new(
            &get("OPENLIST_URL")?,
            get("OPENLIST_USERNAME")?,
            get("OPENLIST_PASSWORD")?,
            &get("OPENLIST_ROOT")?,
            (!rules.pinned_root.is_empty()).then(|| Pinned {
                rules: rules.clone(),
                account: cfg.get("OPENLIST_ACCOUNT_BASE_PATH"),
            }),
        )
    }

    fn new(
        url: &str,
        username: String,
        password: String,
        root: &str,
        pinned: Option<Pinned>,
    ) -> Result<Self, String> {
        let base = url.trim_end_matches('/').to_string();
        let root = match &pinned {
            Some(p) => {
                if !base.starts_with("https://") {
                    return Err("OPENLIST_URL 必须使用 HTTPS".into());
                }
                let want = &p.rules.pinned_root;
                if root.trim_end_matches('/') != want {
                    return Err(
                        "OPENLIST_ROOT 与 barking.toml [offsite] pinned_root 不一致；拒绝写入旧归档或其它路径"
                            .into(),
                    );
                }
                want.clone()
            }
            None => match root.trim().trim_matches('/') {
                "" => String::new(),
                r => format!("/{r}"),
            },
        };
        Ok(Settings {
            base,
            username,
            password,
            root,
            pinned,
        })
    }
}

/// Where a pinned archive lives as seen by this account (OpenList joins the
/// account's base path in front of every path it is given). A base path that is
/// a leading run of the pinned root's segments is cut off it, so `""` means the
/// base path already is the pinned root; any other base path this machine names
/// is taken as the directory that holds the pinned root. The base path must be
/// `/`, the pinned root, or the one named in `expected`, and must lie neither
/// inside another project's archive nor inside the pinned root.
fn archive_root(
    base_path: &str,
    expected: Option<&str>,
    rules: &OffsiteRules,
) -> Result<String, String> {
    let base = base_path
        .strip_suffix('/')
        .filter(|p| !p.is_empty())
        .unwrap_or(base_path);
    let pinned = rules.pinned_root.as_str();
    let foreign = |part: &str| {
        rules
            .foreign_dirs
            .iter()
            .any(|d| part.eq_ignore_ascii_case(d))
    };
    let valid = base == "/"
        || base.strip_prefix('/').is_some_and(|s| {
            !s.chars().any(|c| c.is_control() || c == '\\')
                && s.split('/')
                    .all(|part| !part.is_empty() && part != "." && part != ".." && !foreign(part))
        });
    let inside = base
        .strip_prefix(pinned)
        .is_some_and(|rest| rest.starts_with('/'));
    if !valid
        || inside
        || expected.is_some_and(|p| p != base && p.strip_suffix('/') != Some(base))
        || (expected.is_none() && base != "/" && base != pinned)
    {
        return Err("OpenList 账号基本路径未获配置允许，拒绝写入".into());
    }
    Ok(match pinned.strip_prefix(base) {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => rest.to_string(),
        _ => pinned.to_string(),
    })
}

/// Login, then one listing of the archive directory. Nothing is written.
fn check_remote(settings: &Settings) -> Result<(), String> {
    let client = OpenList::connect(settings, 1)?;
    let dir = if client.root.is_empty() {
        "/"
    } else {
        &client.root
    };
    client.list(dir).map(|_| ())
}

impl OpenList {
    fn connect(settings: &Settings, jobs: usize) -> Result<Self, String> {
        let base = settings.base.clone();
        // Status codes are read from the JSON `code` field, not the HTTP status.
        // Keep one idle connection per upload thread (ureq keeps 3 per host),
        // so the threads do not redo the ~0.3 s TLS handshake on every file.
        let builder = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(900)))
            .max_idle_connections(jobs.max(10))
            .max_idle_connections_per_host(jobs.max(3));
        // A redirect could carry the token or a file to another place.
        let builder = match settings.pinned {
            Some(_) => builder.max_redirects(0),
            None => builder,
        };
        let agent: ureq::Agent = builder.build().into();
        let mut hidden = settings.hidden();
        let v = api(agent
            .post(format!("{base}/api/auth/login").as_str())
            .send_json(json!({ "username": settings.username, "password": settings.password })))
        .map_err(|e| format!("OpenList 登录失败：{}", redact(&e, &hidden)))?;
        let token = v["data"]["token"]
            .as_str()
            .ok_or("OpenList 登录响应缺少 token")?
            .to_string();
        hide(&mut hidden, &token);
        let root = match &settings.pinned {
            None => settings.root.clone(),
            Some(p) => {
                let me = api(agent
                    .get(format!("{base}/api/me").as_str())
                    .header("Authorization", token.as_str())
                    .call())
                .map_err(|e| format!("无法核对 OpenList 账号基本路径：{}", redact(&e, &hidden)))?;
                let base_path = me["data"]["base_path"]
                    .as_str()
                    .ok_or("OpenList 未返回账号基本路径，拒绝上传")?;
                hide(&mut hidden, base_path);
                archive_root(base_path, p.account.as_deref(), &p.rules)?
            }
        };
        hide(&mut hidden, &root);
        Ok(Self {
            agent,
            base,
            token,
            root,
            hidden,
        })
    }

    /// `dir` as messages may name it: below the archive root.
    fn shown<'a>(&self, dir: &'a str) -> &'a str {
        dir.strip_prefix(&self.root)
            .unwrap_or(dir)
            .trim_start_matches('/')
    }

    /// Remote file sizes under `dirs` keyed by full path, and the directories
    /// that could not be listed (absent, or any other error) with the reason.
    fn snapshot<'a>(
        &self,
        dirs: impl IntoIterator<Item = &'a str>,
    ) -> (HashMap<String, u64>, Vec<(String, String)>) {
        let mut sizes = HashMap::new();
        let mut unlisted = Vec::new();
        for d in dirs {
            match self.list(d) {
                Ok(m) => sizes.extend(m),
                Err(e) => unlisted.push((d.to_string(), e)),
            }
        }
        (sizes, unlisted)
    }

    /// Sizes of the files directly under `dir`. `per_page: 0` means all
    /// entries (`model.PageReq.Validate`); no `refresh`, so this reads
    /// OpenList's directory cache, which a put updates.
    fn list(&self, dir: &str) -> Result<HashMap<String, u64>, String> {
        let v = api(self
            .agent
            .post(format!("{}/api/fs/list", self.base).as_str())
            .header("Authorization", self.token.as_str())
            .send_json(json!({ "path": dir, "password": "", "page": 1, "per_page": 0 })))
        .map_err(|e| redact(&e, &self.hidden))?;
        // An empty directory is `"content": null`; a reply without the field
        // says nothing about the directory.
        let content = v["data"]
            .as_object()
            .and_then(|d| d.get("content"))
            .filter(|c| c.is_null() || c.is_array())
            .ok_or("列目录响应缺少 data.content 或类型不对")?;
        Ok(file_sizes(dir, content))
    }

    fn put(&self, path: &str, body: &[u8]) -> Result<(), String> {
        api(self
            .agent
            .put(format!("{}/api/fs/put", self.base).as_str())
            .header("Authorization", self.token.as_str())
            .header("File-Path", encode_path(path).as_str())
            .header("As-Task", "false")
            .content_type("application/octet-stream")
            .send(body))
        .map(|_| ())
        .map_err(|e| redact(&e, &self.hidden))
    }
}

/// Files (not subdirectories) of an `fs/list` `content` array, keyed by full
/// path; `null` content is an empty directory.
fn file_sizes(dir: &str, content: &Value) -> HashMap<String, u64> {
    content
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| o["is_dir"].as_bool() != Some(true))
        .filter_map(|o| {
            Some((
                format!("{dir}/{}", o["name"].as_str()?),
                o["size"].as_u64()?,
            ))
        })
        .collect()
}

/// OpenList answers `{"code": 200, "message": ..., "data": ...}`; anything
/// else is an error carrying its message.
fn api(r: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<Value, String> {
    let mut resp = r.map_err(|e| format!("请求失败：{e}"))?;
    let status = resp.status();
    let v: Value = resp
        .body_mut()
        .read_json()
        .map_err(|e| format!("HTTP {status}，响应不是 JSON：{e}"))?;
    match v["code"].as_i64() {
        Some(200) => Ok(v),
        code => Err(format!(
            "HTTP {status}，code {}：{}",
            code.map_or("?".into(), |c| c.to_string()),
            v["message"].as_str().unwrap_or("")
        )),
    }
}

/// `File-Path` is URL-unescaped by the server; keep `/` and RFC 3986
/// unreserved bytes, percent-encode the rest (including all non-ASCII).
fn encode_path(p: &str) -> String {
    let mut s = String::with_capacity(p.len());
    for b in p.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~/".contains(&b) {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_non_ascii_and_spaces() {
        assert_eq!(
            encode_path("/AI-Barking/2610/1001/a b.pdf"),
            "/AI-Barking/2610/1001/a%20b.pdf"
        );
        assert_eq!(encode_path("/吠"), "/%E5%90%A0");
    }

    fn args(v: &[&str]) -> Result<Opts, String> {
        parse_args(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn jobs_default_to_four_and_need_upload() {
        let o = args(&["docs/2610/1026", "--upload"]).unwrap();
        assert_eq!((o.upload, o.jobs), (true, DEFAULT_JOBS));
        assert_eq!(args(&["d", "--upload", "--jobs", "1"]).unwrap().jobs, 1);
        assert_eq!(args(&["--jobs=8", "--upload", "d"]).unwrap().jobs, 8);
        assert_eq!(args(&["a", "b"]).unwrap().dirs, ["a", "b"]);
        for bad in [
            &["d", "--upload", "--jobs", "0"][..],
            &["d", "--upload", "--jobs=17"],
            &["d", "--upload", "--jobs", "x"],
            &["d", "--upload", "--jobs"],
            &["d", "--jobs", "2"],
            &["d", "--force"],
            &["--upload"],
        ] {
            assert!(args(bad).is_err(), "{bad:?}");
        }
    }

    fn files(v: &[(&str, u64)]) -> Vec<(String, u64)> {
        v.iter().map(|&(p, n)| (p.to_string(), n)).collect()
    }

    #[test]
    fn skips_only_files_present_with_the_same_size() {
        let f = files(&[
            ("/R/2610/1026/images/a.png", 10),
            ("/R/2610/1026/images/b.png", 20),
            ("/R/2610/1026/sources/c.pdf", 30),
            ("/R/2610/1026/sources/d/e.html", 40),
        ]);
        let remote: HashMap<String, u64> = [
            ("/R/2610/1026/images/a.png".to_string(), 10),
            ("/R/2610/1026/images/b.png".to_string(), 21),
        ]
        .into();
        assert_eq!(unmatched(&f, &remote, 0..f.len()), [1, 2, 3]);
        assert_eq!(unmatched(&f, &remote, vec![3, 0]), [3]);
        let dirs: Vec<&str> = parents(&f, 0..f.len()).into_iter().collect();
        assert_eq!(
            dirs,
            [
                "/R/2610/1026/images",
                "/R/2610/1026/sources",
                "/R/2610/1026/sources/d"
            ]
        );
    }

    #[test]
    fn the_publish_folder_is_its_own_remote_directory() {
        // 1029 on: the upload set sits in images/publish/, next to the
        // screenshots and raw bases in images/.
        let f = files(&[
            ("/R/2610/1029/images/carbon-raw.png", 5),
            ("/R/2610/1029/images/publish/00-cover.png", 6),
            ("/R/2610/1029/images/publish/01-tldr.png", 7),
        ]);
        let dirs: Vec<&str> = parents(&f, 0..f.len()).into_iter().collect();
        assert_eq!(dirs, ["/R/2610/1029/images", "/R/2610/1029/images/publish"]);
        // A listing of images/ alone does not vouch for what is in publish/.
        let remote: HashMap<String, u64> =
            [("/R/2610/1029/images/carbon-raw.png".to_string(), 5)].into();
        assert_eq!(unmatched(&f, &remote, 0..f.len()), [1, 2]);
        // The directory is created by its first file, alone.
        let missing: BTreeSet<String> = ["/R/2610/1029/images/publish".into()].into();
        let (seeds, rest) = split_seeds(&f, &[1, 2], &missing);
        assert_eq!((seeds, rest), (vec![1], vec![2]));
    }

    #[test]
    fn first_file_of_each_missing_directory_goes_alone() {
        let f = files(&[
            ("/R/1027/images/a.png", 1),
            ("/R/1027/images/b.png", 1),
            ("/R/1027/sources/c.pdf", 1),
            ("/R/1027/sources/d.pdf", 1),
            ("/R/old/x.png", 1),
            ("/R/old/y.png", 1),
        ]);
        let missing: BTreeSet<String> = ["/R/1027/images".into(), "/R/1027/sources".into()].into();
        let (seeds, rest) = split_seeds(&f, &[0, 1, 2, 3, 4, 5], &missing);
        assert_eq!((seeds, rest), (vec![0, 2], vec![1, 3, 4, 5]));
        let (seeds, rest) = split_seeds(&f, &[3, 1, 5], &missing);
        assert_eq!((seeds, rest), (vec![3, 1], vec![5]));

        // The images seed failed: its siblings are dropped, the rest go.
        let (go, blocked) = drop_dead_dirs(&f, &[0, 2], &[false, true], vec![1, 3, 4, 5]);
        assert_eq!((go, blocked), (vec![3, 4, 5], vec![1]));
        let (go, blocked) = drop_dead_dirs(&f, &[], &[], vec![1, 3]);
        assert_eq!((go, blocked), (vec![1, 3], vec![]));
    }

    #[test]
    fn pool_runs_each_item_once_and_keeps_order() {
        let items: Vec<u64> = (0..97).collect();
        for jobs in [1, 4, 200] {
            let calls = AtomicUsize::new(0);
            let out = run_pool(&items, jobs, |&x| {
                calls.fetch_add(1, Ordering::Relaxed);
                // Uneven work, so threads finish out of order.
                std::thread::sleep(Duration::from_micros((x * 37) % 500));
                x * 2
            });
            assert_eq!(calls.load(Ordering::Relaxed), items.len(), "jobs {jobs}");
            assert_eq!(out, items.iter().map(|x| x * 2).collect::<Vec<_>>());
        }
        assert!(run_pool(&[] as &[u8], 4, |_| 0).is_empty());
    }

    fn radar_rules() -> OffsiteRules {
        OffsiteRules {
            pinned_root: "/radar".into(),
            foreign_dirs: vec!["ai-barking".into(), "aibarking".into()],
            verified_manifest: true,
            materials_only: true,
        }
    }

    #[test]
    fn account_scope_is_pinned() {
        let r = radar_rules();
        let at = |base: &str, expected: Option<&str>| archive_root(base, expected, &r);
        assert_eq!(at("/", None).unwrap(), "/radar");
        assert_eq!(at("/radar", None).unwrap(), "");
        assert_eq!(at("/radar/", None).unwrap(), "");
        assert_eq!(at("/team", Some("/team/")).unwrap(), "/radar");
        // A pinned root two segments deep: the base path is not repeated.
        let nested = OffsiteRules {
            pinned_root: "/team/radar".into(),
            ..radar_rules()
        };
        let deep = |base: &str| archive_root(base, Some(base), &nested);
        assert_eq!(deep("/").unwrap(), "/team/radar");
        assert_eq!(deep("/team").unwrap(), "/radar");
        assert_eq!(deep("/team/radar").unwrap(), "");
        assert_eq!(deep("/tea").unwrap(), "/team/radar");
        assert!(deep("/team/radar/sub").is_err());
        for (base, expected) in [
            ("/team", None),
            ("/team", Some("/other")),
            ("/AI-Barking", Some("/AI-Barking")),
            ("/x/aibarking", Some("/x/aibarking")),
            ("/a/../b", Some("/a/../b")),
            ("/a//b", Some("/a//b")),
            ("relative", Some("relative")),
            ("", None),
        ] {
            assert!(at(base, expected).is_err(), "{base:?} {expected:?}");
        }
    }

    fn settings(url: &str, root: &str, pinned: bool) -> Result<Settings, String> {
        Settings::new(
            url,
            "u".into(),
            "p".into(),
            root,
            pinned.then(|| Pinned {
                rules: radar_rules(),
                account: None,
            }),
        )
    }

    #[test]
    fn pinned_settings_refuse_plain_http_and_other_roots() {
        assert_eq!(
            settings("https://h/", "/radar/", true).unwrap().root,
            "/radar"
        );
        assert!(settings("http://h", "/radar", true).is_err());
        assert!(settings("https://h", "/AI-Barking", true).is_err());
        assert!(settings("https://h", "/radar/sub", true).is_err());
        // Unpinned (AI-Barking): as before.
        assert_eq!(settings("http://h", "x/", false).unwrap().root, "/x");
    }

    #[test]
    fn material_scope() {
        for ok in [
            "images/publish/01.png",
            "images/a.JPG",
            "sources/x/report.pdf",
            "sources/page.html",
            "sources/clip.mp4",
        ] {
            assert!(is_backup_material(ok), "{ok}");
        }
        for no in [
            "images/report.pdf",
            "images/.hidden.png",
            "sources/.env",
            "sources/.cache/a.png",
            "sources/cookies.json",
            "sources/a\n.png",
            "doc.png",
        ] {
            assert!(!is_backup_material(no), "{no}");
        }
    }

    /// A stand-in OpenList on 127.0.0.1: answers each request from `reply`
    /// (given `"<METHOD> <path>"`) and records the request lines; a listing
    /// also records the JSON `path` it asked for and a put its `File-Path`.
    fn fake(
        reply: impl Fn(&str) -> (u16, String) + Send + 'static,
    ) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        use std::io::{BufRead, BufReader, Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let log = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = std::sync::Arc::clone(&log);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut reader = BufReader::new(stream.unwrap());
                let mut first = String::new();
                if reader.read_line(&mut first).unwrap() == 0 {
                    continue;
                }
                let mut length = 0;
                let mut file_path = None;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if line.trim().is_empty() {
                        break;
                    }
                    if let Some((k, v)) = line.split_once(':')
                        && k.eq_ignore_ascii_case("content-length")
                    {
                        length = v.trim().parse().unwrap();
                    }
                    if let Some((k, v)) = line.split_once(':')
                        && k.eq_ignore_ascii_case("file-path")
                    {
                        file_path = Some(v.trim().to_string());
                    }
                }
                let mut sent = vec![0; length];
                reader.read_exact(&mut sent).unwrap();
                let line: Vec<&str> = first.split_whitespace().take(2).collect();
                let line = line.join(" ");
                let target = match line.as_str() {
                    "POST /api/fs/list" => serde_json::from_slice::<Value>(&sent)
                        .ok()
                        .and_then(|v| v["path"].as_str().map(str::to_string)),
                    _ => file_path,
                };
                seen.lock().unwrap().push(match target {
                    Some(t) => format!("{line} {t}"),
                    None => line.clone(),
                });
                let (status, body) = reply(&line);
                let head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nLocation: /elsewhere\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = reader.get_mut().write_all((head + &body).as_bytes());
            }
        });
        (url, log)
    }

    fn ok(data: Value) -> (u16, String) {
        (200, json!({ "code": 200, "data": data }).to_string())
    }

    /// `Settings` pointing at the fake: the HTTPS rule is checked above, so
    /// the URL is swapped in afterwards.
    fn fake_settings(url: &str, pinned: bool) -> Settings {
        let mut s = settings("https://h", "/radar", pinned).unwrap();
        s.base = url.to_string();
        s
    }

    #[test]
    fn check_remote_logs_in_and_lists_without_writing() {
        let (url, log) = fake(|line| match line {
            "POST /api/auth/login" => ok(json!({ "token": "t" })),
            "GET /api/me" => ok(json!({ "base_path": "/" })),
            "POST /api/fs/list" => ok(json!({ "content": null })),
            other => (404, format!("unexpected {other}")),
        });
        check_remote(&fake_settings(&url, true)).unwrap();
        assert_eq!(
            *log.lock().unwrap(),
            [
                "POST /api/auth/login",
                "GET /api/me",
                "POST /api/fs/list /radar"
            ]
        );
        // Unpinned: no /api/me.
        log.lock().unwrap().clear();
        check_remote(&fake_settings(&url, false)).unwrap();
        assert_eq!(
            *log.lock().unwrap(),
            ["POST /api/auth/login", "POST /api/fs/list /radar"]
        );
    }

    #[test]
    fn check_remote_refuses_a_foreign_account_and_redirects() {
        let (url, log) = fake(|line| match line {
            "POST /api/auth/login" => ok(json!({ "token": "t" })),
            _ => ok(json!({ "base_path": "/AI-Barking" })),
        });
        let err = check_remote(&fake_settings(&url, true)).unwrap_err();
        assert!(err.contains("基本路径未获配置允许"), "{err}");
        assert_eq!(log.lock().unwrap().len(), 2);
        let (url, log) = fake(|_| (307, String::new()));
        assert!(check_remote(&fake_settings(&url, true)).is_err());
        assert_eq!(*log.lock().unwrap(), ["POST /api/auth/login"]);
    }

    /// A git repository with one issue holding one ignored image.
    fn archive_repo(tag: &str, toml: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("barking-offsite-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/2612/1206/images")).unwrap();
        fs::write(root.join("barking.toml"), toml).unwrap();
        fs::write(root.join(".gitignore"), "*.png\n").unwrap();
        fs::write(root.join("docs/2612/1206/images/a.png"), b"12345").unwrap();
        let init = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(init.success());
        root
    }

    #[test]
    fn verified_manifest_is_written_only_after_a_verified_upload() {
        let root = archive_repo(
            "verified",
            "[offsite]\nverified_manifest = true\nmaterials_only = true\n[publish]\nsteps = [\"outputs\"]\n",
        );
        let dir = root.join("docs/2612/1206");
        let manifest = dir.join("sources/offsite.tsv");
        // A listing writes only the local inventory.
        assert_eq!(process(&root, &dir, false, 1, &mut None).unwrap(), 0);
        let local = fs::read_to_string(dir.join("sources/offsite-local.tsv")).unwrap();
        assert!(local.starts_with(UNVERIFIED) && local.contains("images/a.png\t5\t"));
        assert!(!manifest.exists());

        // The remote reports another size after the put: no verified manifest.
        let listing = |size: u64| ok(json!({ "content": [{ "name": "a.png", "size": size }] }));
        let (url, _) = fake(move |line| match line {
            "POST /api/auth/login" => ok(json!({ "token": "t" })),
            "POST /api/fs/list" => listing(4),
            _ => ok(Value::Null),
        });
        let mut client = Some(OpenList::connect(&fake_settings(&url, false), 1).unwrap());
        assert_eq!(process(&root, &dir, true, 1, &mut client).unwrap(), 1);
        assert!(!manifest.exists());

        // Same size on the remote but no verified record: sent again.
        let (url, log) = fake(move |line| match line {
            "POST /api/auth/login" => ok(json!({ "token": "t" })),
            "POST /api/fs/list" => listing(5),
            _ => ok(Value::Null),
        });
        let mut client = Some(OpenList::connect(&fake_settings(&url, false), 1).unwrap());
        let puts = || {
            log.lock()
                .unwrap()
                .iter()
                .filter(|l| *l == "PUT /api/fs/put /radar/2612/1206/images/a.png")
                .count()
        };
        assert_eq!(process(&root, &dir, true, 1, &mut client).unwrap(), 0);
        assert_eq!(puts(), 1);
        assert!(fs::read_to_string(&manifest).unwrap().starts_with(VERIFIED));
        // Recorded now: skipped. Changed in place at the same size: sent.
        assert_eq!(process(&root, &dir, true, 1, &mut client).unwrap(), 0);
        assert_eq!(puts(), 1);
        fs::write(dir.join("images/a.png"), b"54321").unwrap();
        assert_eq!(process(&root, &dir, true, 1, &mut client).unwrap(), 0);
        assert_eq!(puts(), 2);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn default_upload_writes_the_manifest_first_and_skips_same_size() {
        let root = archive_repo("default", "");
        let dir = root.join("docs/2612/1206");
        let manifest = dir.join("sources/offsite.tsv");
        fs::create_dir_all(dir.join("sources")).unwrap();
        // The listing alone writes the committed manifest, no state line.
        assert_eq!(process(&root, &dir, false, 1, &mut None).unwrap(), 0);
        let text = fs::read_to_string(&manifest).unwrap();
        assert!(text.starts_with(MANIFEST_HEADER) && text.contains("images/a.png\t5\t"));
        assert!(!dir.join("sources/offsite-local.tsv").exists());
        // Same size on the remote: nothing is sent, whatever was recorded.
        let (url, log) = fake(|line| match line {
            "POST /api/auth/login" => ok(json!({ "token": "t" })),
            "POST /api/fs/list" => ok(json!({ "content": [{ "name": "a.png", "size": 5 }] })),
            other => (404, format!("unexpected {other}")),
        });
        let mut client = Some(OpenList::connect(&fake_settings(&url, false), 1).unwrap());
        fs::remove_file(&manifest).unwrap();
        assert_eq!(process(&root, &dir, true, 1, &mut client).unwrap(), 0);
        assert_eq!(
            *log.lock().unwrap(),
            [
                "POST /api/auth/login",
                "POST /api/fs/list /radar/2612/1206/images"
            ]
        );
        assert_eq!(fs::read_to_string(&manifest).unwrap(), text);
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_are_refused_only_with_materials_only() {
        for (tag, toml, refused) in [
            ("links", "[offsite]\nmaterials_only = true\n", true),
            ("plain", "", false),
        ] {
            let root = archive_repo(tag, toml);
            let images = root.join("docs/2612/1206/images");
            std::os::unix::fs::symlink(images.join("a.png"), images.join("b.png")).unwrap();
            let got = ignored_files(&root, "2612", "1206");
            assert_eq!(got.is_err(), refused, "{tag}");
            let _ = fs::remove_dir_all(&root);
        }
    }

    #[test]
    fn a_nested_pinned_root_is_not_doubled_on_the_wire() {
        let (url, log) = fake(|line| match line {
            "POST /api/auth/login" => ok(json!({ "token": "t" })),
            "GET /api/me" => ok(json!({ "base_path": "/team" })),
            "POST /api/fs/list" => ok(json!({ "content": null })),
            _ => ok(Value::Null),
        });
        let mut s = fake_settings(&url, true);
        s.pinned = Some(Pinned {
            rules: OffsiteRules {
                pinned_root: "/team/radar".into(),
                ..radar_rules()
            },
            account: Some("/team".into()),
        });
        check_remote(&s).unwrap();
        let client = OpenList::connect(&s, 1).unwrap();
        client
            .put(&format!("{}/2612/a.png", client.root), b"x")
            .unwrap();
        let log = log.lock().unwrap();
        assert!(
            log.contains(&"POST /api/fs/list /radar".to_string()),
            "{log:?}"
        );
        assert!(
            log.contains(&"PUT /api/fs/put /radar/2612/a.png".to_string()),
            "{log:?}"
        );
    }

    #[test]
    fn an_issue_in_another_repository_uses_that_repository() {
        // The tests run inside AI-Barking, whose rules would write
        // `offsite.tsv` on a bare listing.
        let root = archive_repo(
            "elsewhere",
            "[offsite]\nverified_manifest = true\n[publish]\nsteps = [\"outputs\"]\n",
        );
        let dir = root.join("docs/2612/1206");
        assert_eq!(run(&[dir.display().to_string()]), ExitCode::SUCCESS);
        assert!(dir.join("sources/offsite-local.tsv").is_file());
        assert!(!dir.join("sources/offsite.tsv").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_reply_without_a_listing_is_an_error() {
        for data in [
            Value::Null,
            json!({}),
            json!([]),
            json!({ "content": "none" }),
        ] {
            let sent = data.clone();
            let (url, _) = fake(move |line| match line {
                "POST /api/auth/login" => ok(json!({ "token": "t" })),
                _ => ok(sent.clone()),
            });
            let err = check_remote(&fake_settings(&url, false)).unwrap_err();
            assert!(err.contains("data.content"), "{data}: {err}");
        }
    }

    #[test]
    fn remote_errors_show_no_server_account_or_path() {
        // A server that echoes everything back.
        let echo = "user=svc-user pass=s3cr3t-pw tok=tok-123456 dir=/radar/2612 base=/team/home";
        let (url, _) = fake(move |line| match line {
            "POST /api/auth/login" => ok(json!({ "token": "tok-123456" })),
            "GET /api/me" => ok(json!({ "base_path": "/team/home" })),
            _ => (200, json!({ "code": 500, "message": echo }).to_string()),
        });
        let mut s = fake_settings(&url, true);
        s.username = "svc-user".into();
        s.password = "s3cr3t-pw".into();
        s.pinned.as_mut().unwrap().account = Some("/team/home".into());
        let client = OpenList::connect(&s, 1).unwrap();
        let host = url.trim_start_matches("http://");
        let listed = client.list("/radar/2612").unwrap_err();
        let put = client.put("/radar/2612/a.png", b"x").unwrap_err();
        for err in [listed, put, check_remote(&s).unwrap_err()] {
            for secret in [
                "svc-user",
                "s3cr3t-pw",
                "tok-123456",
                "radar",
                "team/home",
                host,
            ] {
                assert!(!err.contains(secret), "{secret}: {err}");
            }
            assert!(err.contains("code 500"), "{err}");
        }
        assert_eq!(client.shown("/radar/2612/1206"), "2612/1206");
        // Client-side errors carry the URL; so does a refused root.
        s.base = "http://127.0.0.1:1".into();
        let err = check_remote(&s).unwrap_err();
        assert!(!err.contains("127.0.0.1"), "{err}");
        let err = settings("https://h", "/elsewhere", true).err().unwrap();
        assert!(
            !err.contains("radar") && !err.contains("elsewhere"),
            "{err}"
        );
    }

    #[test]
    fn upload_refuses_credential_names_and_a_shrunken_manifest() {
        // No client and no settings: reaching the network would fail with
        // another message.
        for (tag, toml) in [
            ("guard", ""),
            (
                "guard-verified",
                "[offsite]\nverified_manifest = true\n[publish]\nsteps = [\"outputs\"]\n",
            ),
        ] {
            let root = archive_repo(tag, toml);
            fs::write(root.join(".gitignore"), "*.png\n*.json\n").unwrap();
            let dir = root.join("docs/2612/1206");
            let manifest = dir.join("sources/offsite.tsv");
            fs::create_dir_all(dir.join("sources")).unwrap();
            let secret = dir.join("sources/cookies.json");
            fs::write(&secret, b"{}").unwrap();
            let err = process(&root, &dir, true, 1, &mut None).unwrap_err();
            assert!(err.contains("凭据") && !manifest.exists(), "{err}");
            fs::remove_file(&secret).unwrap();

            let old = "# openlist: size-verified\nimages/a.png\t5\tx\nimages/gone.png\t7\ty\n";
            fs::write(&manifest, old).unwrap();
            let err = process(&root, &dir, true, 1, &mut None).unwrap_err();
            assert!(err.contains("images/gone.png"), "{err}");
            assert_eq!(fs::read_to_string(&manifest).unwrap(), old);
            // Nothing left locally is the same loss.
            fs::remove_file(dir.join("images/a.png")).unwrap();
            let err = process(&root, &dir, true, 1, &mut None).unwrap_err();
            assert!(err.contains("有 2 个"), "{err}");
            assert_eq!(fs::read_to_string(&manifest).unwrap(), old);
            let _ = fs::remove_dir_all(&root);
        }
    }

    #[cfg(unix)]
    #[test]
    fn upload_refuses_a_backslash_in_a_name() {
        let root = archive_repo("backslash", "");
        let dir = root.join("docs/2612/1206");
        fs::write(dir.join("images/a\\b.png"), b"1").unwrap();
        let err = process(&root, &dir, true, 1, &mut None).unwrap_err();
        assert!(err.contains("反斜杠"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn listing_keeps_files_only() {
        let content = json!([
            { "name": "a.png", "size": 5, "is_dir": false },
            { "name": "sub", "size": 0, "is_dir": true },
            { "name": "b c.pdf", "size": 7, "is_dir": false },
        ]);
        let m = file_sizes("/R/x", &content);
        assert_eq!(m.len(), 2);
        assert_eq!(m["/R/x/a.png"], 5);
        assert_eq!(m["/R/x/b c.pdf"], 7);
        assert!(file_sizes("/R/x", &Value::Null).is_empty());
    }
}
