//! `barking offsite`: files that stay out of git are recorded in
//! `sources/offsite.tsv` and, with `--upload`, copied to OpenList under
//! `<OPENLIST_ROOT>/<YYMM>/<MMDD>/`: every image under `images/` and the PDFs,
//! page archives, screenshots and media under `sources/` (patterns in
//! `.gitignore`). Files are uploaded individually, several at a time, never
//! zipped. Workflow: docs/workflow/publish.md.
//!
//! An upload also carries `doc_<MMDD>_publish.txt`, as a copy to read there:
//! git stays its archive, so it has no row in `offsite.tsv`. `--text-only`
//! sends nothing else.
//!
//! `[offsite]` in `barking.toml` can pin the archive directory, make
//! `offsite.tsv` mean "uploaded and verified" and narrow what is archived.
//! `--check-remote` logs in and lists the archive directory without uploading.

use crate::repo::exclusive_temp;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::config::{Config, OffsiteRules};

pub(crate) const MANIFEST: &str = "offsite.tsv";
const MANIFEST_HEADER: &str = "# 存于 OpenList 的文件（见 docs/workflow/publish.md；1002 期起图片与原件不入 Git，更早期次的图片与原件已于历史改写时移出 Git，仍在网盘）。列：相对期次目录的路径	字节数	SHA-256";
const USAGE: &str = "用法：barking offsite <期次目录>... [--upload [--text-only] [--jobs N]]，或 barking offsite --check-remote";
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

/// One git-ignored file of an issue, or its publish text. Owned strings: entries are few and are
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
    text_only: bool,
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
    // The rules and the account are those of the repository holding each
    // issue, wherever the command is run from.
    let mut targets = Vec::new();
    for d in &opts.dirs {
        let found = crate::config::locate(Path::new(d)).and_then(|root| match root {
            Some(r) => Ok(r),
            None => crate::repo_root().map_err(|e| e.to_string()),
        });
        match found {
            Ok(root) => targets.push((d, root)),
            Err(e) => {
                eprintln!("error: {e}");
                return ExitCode::from(2);
            }
        }
    }
    let failed = if opts.upload {
        upload_all(&targets, opts.text_only, opts.jobs)
    } else {
        let mut failed = 0;
        for (d, root) in &targets {
            println!("== {d}");
            if let Err(e) = process(root, Path::new(d), false, opts.jobs, &mut None) {
                println!("error: {e}");
                failed += 1;
            }
        }
        failed
    };
    println!("-- {failed} 个失败");
    if failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Uploads several issues. Every upload set is checked, and every remote
/// directory listed, before anything is written or sent: one bad issue stops
/// them all. Returns the number of failures.
fn upload_all(targets: &[(&String, PathBuf)], text_only: bool, jobs: usize) -> usize {
    let refused = |d: &str, e: String| println!("== {d}\nerror: {e}");
    let mut prepared: Vec<(&&String, Target)> = Vec::new();
    let mut failed = 0;
    for (d, root) in targets {
        let found = if text_only {
            prepare_text(root, Path::new(d))
        } else {
            prepare(root, Path::new(d), true)
        };
        match found {
            // The same issue named twice (say, relative and absolute) would
            // be planned twice from one listing and sent twice.
            Ok(t) if prepared.iter().any(|(_, p)| p.same_issue(&t)) => {
                println!("== {d}\nnote: 与前面的期次相同，跳过");
            }
            Ok(t) => prepared.push((d, t)),
            Err(e) => {
                refused(d, e);
                failed += 1;
            }
        }
    }
    if failed > 0 {
        return failed;
    }
    // Every account's settings, offline, before the first login: a second
    // repository's missing password must not surface after the first one
    // has already been listed.
    for (d, target) in prepared.iter().filter(|(_, t)| !t.is_empty()) {
        if let Err(e) = target
            .probe()
            .and_then(|()| Settings::load(&target.config).map(drop))
        {
            refused(d, e);
            return 1;
        }
    }
    // Logged in on first use; one account per repository.
    let mut clients: Vec<(PathBuf, OpenList)> = Vec::new();
    let mut plans = Vec::new();
    for (d, target) in prepared {
        if target.is_empty() {
            plans.push((d, target, None));
            continue;
        }
        let known = clients.iter().position(|(r, _)| *r == target.root);
        let listed = known.map_or_else(
            || {
                let settings = Settings::load(&target.config)?;
                clients.push((target.root.clone(), OpenList::connect(&settings, jobs)?));
                Ok(clients.len() - 1)
            },
            Ok,
        );
        let listed =
            listed.and_then(|c: usize| list_target(&clients[c].1, &target).map(|l| (c, l)));
        match listed {
            Ok(l) => plans.push((d, target, Some(l))),
            Err(e) => {
                refused(d, e);
                return 1;
            }
        }
    }
    for (d, target, listed) in plans {
        println!("== {d}");
        let done = match listed {
            None => {
                println!("没有不入库的原件");
                Ok(0)
            }
            Some((c, listing)) => transfer(&clients[c].1, &target, listing, jobs),
        };
        match done {
            Ok(n) => failed += n,
            Err(e) => {
                println!("error: {e}");
                failed += 1;
            }
        }
    }
    failed
}

fn parse_args(args: &[String]) -> Result<Opts, String> {
    let mut opts = Opts {
        dirs: Vec::new(),
        upload: false,
        text_only: false,
        jobs: DEFAULT_JOBS,
    };
    let mut jobs_given = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--upload" => opts.upload = true,
            "--text-only" => opts.text_only = true,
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
    if opts.text_only && !opts.upload {
        return Err("--text-only 只用于 --upload".into());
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

/// One issue of an `offsite` run, checked and not yet touched.
pub(crate) struct Target {
    root: PathBuf,
    config: Arc<Config>,
    issue: PathBuf,
    yymm: String,
    mmdd: String,
    /// The files `offsite.tsv` lists.
    entries: Vec<Entry>,
    /// `doc_<MMDD>_publish.txt`: sent with an upload, never listed.
    text: Option<Entry>,
}

/// Enumerates and checks without writing or connecting. With `upload`, the
/// checks of [`check_upload_set`]; without, only that the manifest this run
/// would rewrite can be read and written.
pub(crate) fn prepare(root: &Path, dir: &Path, upload: bool) -> Result<Target, String> {
    let (yymm, mmdd) = issue_key(root, dir)?;
    let config = crate::config::for_dir(root)?;
    let entries = ignored_files(root, &yymm, &mmdd)?;
    let issue = root.join("docs").join(&yymm).join(&mmdd);
    if upload {
        check_upload_set(&issue, &entries)?;
        if !entries.is_empty() {
            manifest_target(&issue, MANIFEST)?;
        }
    } else if !entries.is_empty() {
        check_writable(&entries)?;
        if !config.offsite().verified_manifest {
            read_manifest(&issue.join("sources").join(MANIFEST))?;
        }
    }
    let text = if upload && !config.offsite().materials_only {
        publish_text(&issue, &mmdd)?
    } else {
        None
    };
    Ok(Target {
        root: root.to_path_buf(),
        config,
        issue,
        yymm,
        mmdd,
        entries,
        text,
    })
}

/// `--text-only`: the publish text alone. Neither the originals nor the
/// manifest are looked at, so it works where the originals are not on this
/// machine (older issues, a text fixed after the upload).
fn prepare_text(root: &Path, dir: &Path) -> Result<Target, String> {
    let (yymm, mmdd) = issue_key(root, dir)?;
    let config = crate::config::for_dir(root)?;
    if config.offsite().materials_only {
        return Err("本仓库的 [offsite] materials_only 只归档素材，不传正文".into());
    }
    let issue = root.join("docs").join(&yymm).join(&mmdd);
    let text = publish_text(&issue, &mmdd)?.ok_or(format!("没有 doc_{mmdd}_publish.txt"))?;
    Ok(Target {
        root: root.to_path_buf(),
        config,
        issue,
        yymm,
        mmdd,
        entries: Vec::new(),
        text: Some(text),
    })
}

/// The issue's publish text; `None` while it has none.
fn publish_text(issue: &Path, mmdd: &str) -> Result<Option<Entry>, String> {
    let rel = format!("doc_{mmdd}_publish.txt");
    let abs = issue.join(&rel);
    match fs::symlink_metadata(&abs) {
        Ok(meta) if meta.is_file() => {}
        Ok(_) => return Err(format!("{rel} 不是普通文件，不上传")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{rel}: {e}")),
    }
    let bytes = fs::read(&abs).map_err(|e| format!("{rel}: {e}"))?;
    Ok(Some(Entry {
        rel,
        abs,
        size: bytes.len() as u64,
        sha256: sha256_hex(&bytes),
    }))
}

impl Target {
    /// Everything an upload sends: the listed files, then the publish text.
    fn sent(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter().chain(&self.text)
    }

    fn is_empty(&self) -> bool {
        self.sent().next().is_none()
    }

    /// What `ship` must know before it fetches, writes or commits: the
    /// account settings (offline) and, with `online` (a real run, not a
    /// rehearsal), that the manifest directory takes a file and that the
    /// account logs in and lists every remote directory of this upload.
    pub(crate) fn preflight(&self, online: bool) -> Result<(), String> {
        if self.is_empty() {
            return Ok(());
        }
        let settings = Settings::load(&self.config)?;
        if online {
            self.probe()?;
            let ol = OpenList::connect(&settings, 1)?;
            list_target(&ol, self)?;
        }
        Ok(())
    }

    /// Before any request of a real upload: the manifest can be written.
    fn probe(&self) -> Result<(), String> {
        if self.entries.is_empty() {
            Ok(())
        } else {
            check_manifest_dir(&self.issue)
        }
    }

    fn same_issue(&self, other: &Target) -> bool {
        let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        self.yymm == other.yymm
            && self.mmdd == other.mmdd
            && canon(&self.root) == canon(&other.root)
    }
}

/// What the remote holds for one target.
struct Listing {
    /// (remote path, local size), index-aligned with [`Target::sent`].
    files: Vec<(String, u64)>,
    sizes: HashMap<String, u64>,
    /// Directories the remote does not have yet.
    absent: BTreeSet<String>,
}

/// One listing per remote directory instead of one lookup per file. Only "not
/// found" means a directory to create; any other failure stops the upload,
/// since what is there cannot be known.
fn list_target(ol: &OpenList, t: &Target) -> Result<Listing, String> {
    let files: Vec<(String, u64)> = t
        .sent()
        .map(|e| {
            let path = format!("{}/{}/{}/{}", ol.root, t.yymm, t.mmdd, e.rel);
            (path, e.size)
        })
        .collect();
    let (sizes, absent) = ol
        .snapshot(parents(&files, 0..files.len()))
        .map_err(|(d, e)| format!("列不出远端 {}：{e}；未上传任何文件", ol.shown(&d)))?;
    Ok(Listing {
        files,
        sizes,
        absent,
    })
}

/// Lists, or uploads, one issue. Returns the number of files that failed to
/// upload.
pub(crate) fn process(
    root: &Path,
    dir: &Path,
    upload: bool,
    jobs: usize,
    client: &mut Option<OpenList>,
) -> Result<usize, String> {
    let target = prepare(root, dir, upload)?;
    if upload {
        target.probe()?;
    }
    if target.is_empty() {
        println!("没有不入库的原件");
        return Ok(0);
    }
    if !upload {
        if target.config.offsite().verified_manifest {
            write_state(&target.issue, LOCAL_MANIFEST, UNVERIFIED, &target.entries)?;
        } else {
            write_manifest(&target.issue, &target.entries)?;
        }
        return Ok(0);
    }
    if client.is_none() {
        *client = Some(OpenList::connect(&Settings::load(&target.config)?, jobs)?);
    }
    let Some(ol) = client.as_ref() else {
        unreachable!("client was just set")
    };
    let listing = list_target(ol, &target)?;
    transfer(ol, &target, listing, jobs)
}

fn transfer(ol: &OpenList, t: &Target, listing: Listing, jobs: usize) -> Result<usize, String> {
    let Listing {
        files,
        sizes: remote,
        absent: missing,
    } = listing;
    let (listed, issue) = (&t.entries, &t.issue);
    let entries: Vec<&Entry> = t.sent().collect();
    let verified = t.config.offsite().verified_manifest;
    // Fingerprints of the last verified upload: a file that changed without
    // changing size must be sent again.
    let previous = if listed.is_empty() {
        HashMap::new()
    } else if verified {
        // Before anything is sent: the manifest must be writable afterwards.
        checked_manifest_path(issue, MANIFEST)?;
        verified_fingerprints(issue)?
    } else {
        write_manifest(issue, listed)?;
        HashMap::new()
    };

    let mut todo = unmatched(&files, &remote, 0..listed.len());
    if verified {
        todo.extend((0..listed.len()).filter(|&i| {
            let e = &entries[i];
            remote.get(&files[i].0) == Some(&files[i].1)
                && previous
                    .get(&e.rel)
                    .is_none_or(|(size, sha)| *size != e.size || *sha != e.sha256)
        }));
    }
    // The text always goes: replacing one Chinese character with another
    // keeps the size, and no manifest row would tell.
    todo.extend(listed.len()..files.len());
    let skipped = files.len() - todo.len();
    let same = if verified {
        "且本地指纹未变"
    } else {
        "大小一致"
    };
    if todo.is_empty() {
        if verified {
            println!("远端已有全部 {skipped} 个文件，{same}");
            write_state(issue, MANIFEST, VERIFIED, listed)?;
        } else {
            println!("远端已有全部 {skipped} 个文件，{same}，跳过");
        }
        return Ok(0);
    }
    for d in &missing {
        println!("note: 远端还没有 {}，该目录的文件全部上传", ol.shown(d));
    }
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
        let r = put_with_retry(ol, entries[i], &files[i].0, verified);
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
    if verified && failed == 0 && !listed.is_empty() {
        write_state(issue, MANIFEST, VERIFIED, listed)?;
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
fn verify(ol: &OpenList, entries: &[&Entry], files: &[(String, u64)], sent: Vec<usize>) -> usize {
    let mut pending = sent;
    let mut round = 0;
    let (remote, absent) = loop {
        match ol.snapshot(parents(files, pending.iter().copied())) {
            Ok((remote, absent)) => {
                pending = unmatched(files, &remote, pending);
                // Only an absent file is worth waiting for; a wrong size
                // stays wrong.
                if round == VERIFY_RETRIES
                    || pending.iter().all(|&i| remote.contains_key(&files[i].0))
                {
                    break (remote, absent);
                }
            }
            Err((d, e)) if round == VERIFY_RETRIES => {
                println!("error: 核对时列不出 {}：{e}", ol.shown(&d));
                return pending.len();
            }
            Err(_) => {}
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
        for d in absent {
            println!("note: 核对时远端没有 {}", ol.shown(&d));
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

/// Names an `offsite.tsv` row cannot hold.
fn check_writable(entries: &[Entry]) -> Result<(), String> {
    // A leading `#` would be read back as a comment and the row lost.
    let bad: Vec<String> = entries
        .iter()
        .filter(|e| e.rel.contains(['\t', '\n', '\r']) || e.rel.starts_with('#'))
        .map(|e| e.rel.escape_debug().to_string())
        .collect();
    if bad.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "文件名含制表符、换行或以 # 开头，清单记不下，先改名：{}",
            bad.join("、")
        ))
    }
}

/// Names that must not be recorded or sent.
pub(crate) fn check_names(entries: &[Entry]) -> Result<(), String> {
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
    check_writable(entries)
}

/// Checks on what an upload is about to send and record, made before the
/// manifest is rewritten and before any request: once a file has left the
/// machine, a later gate cannot take it back.
fn check_upload_set(issue: &Path, entries: &[Entry]) -> Result<(), String> {
    check_names(entries)?;
    let old = read_manifest(&issue.join("sources").join(MANIFEST))?;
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
    let path = manifest_target(issue, name)?;
    let sources = issue.join("sources");
    if !sources.exists() {
        fs::create_dir(&sources).map_err(|e| format!("{}: {e}", sources.display()))?;
    }
    Ok(path)
}

/// [`checked_manifest_path`] without creating anything.
fn manifest_target(issue: &Path, name: &str) -> Result<PathBuf, String> {
    let sources = issue.join("sources");
    match fs::symlink_metadata(&sources) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err("sources 必须是普通目录".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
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
    write_when_different(path, text, what, |p, t| fs::write(p, t))
}

fn write_when_different(
    path: &Path,
    text: &str,
    what: &str,
    write: fn(&Path, &str) -> std::io::Result<()>,
) -> Result<(), String> {
    let current = fs::read_to_string(path)
        .unwrap_or_default()
        .replace("\r\n", "\n");
    if current == text {
        println!("{} 未变（{what}）", path.display());
    } else {
        write(path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("写入 {}（{what}）", path.display());
    }
    Ok(())
}

/// `(issue-relative path, bytes, sha256)`.
pub(crate) type Row = (String, u64, String);

/// Rows of an `offsite.tsv`. Any other line is an error: a row skipped here
/// would be dropped by the next rewrite, and with it the only proof of what
/// was archived.
pub(crate) fn parse_manifest(text: &str) -> Result<Vec<Row>, String> {
    let row = |l: &str| match l.split('\t').collect::<Vec<_>>()[..] {
        [path, size, sha]
            if !path.is_empty()
                && sha.len() == 64
                && sha.bytes().all(|b| b.is_ascii_hexdigit()) =>
        {
            size.parse()
                .ok()
                .map(|n| (path.to_string(), n, sha.to_string()))
        }
        _ => None,
    };
    let mut rows = Vec::new();
    for (i, l) in text.lines().enumerate() {
        if l.trim().is_empty() {
            continue;
        }
        if l.starts_with('#') {
            // A comment shaped like a row is a row an older writer let
            // through: skipping it would drop it on the next rewrite.
            if row(l).is_some() {
                return Err(format!(
                    "第 {} 行是以 # 开头的路径，会被当成注释；先改名并手动修正该行",
                    i + 1
                ));
            }
            continue;
        }
        rows.push(
            row(l).ok_or_else(|| format!("第 {} 行不是“路径<TAB>字节数<TAB>SHA-256”", i + 1))?,
        );
    }
    Ok(rows)
}

/// The manifest at `path`; none yet is no rows.
pub(crate) fn read_manifest(path: &Path) -> Result<Vec<Row>, String> {
    match fs::read_to_string(path) {
        Ok(text) => parse_manifest(&text).map_err(|e| format!("{}: {e}", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// The text [`write_manifest`] would write, for checks made without writing.
pub(crate) fn manifest_text(entries: &[Entry]) -> String {
    let mut text = format!("{MANIFEST_HEADER}\n");
    for e in entries {
        text.push_str(&format!("{}\t{}\t{}\n", e.rel, e.size, e.sha256));
    }
    text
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
    check_writable(entries)?;
    for e in entries {
        text.push_str(&format!("{}\t{}\t{}\n", e.rel, e.size, e.sha256));
    }
    let what = format!("{} 个文件", entries.len());
    write_when_different(path, &text, &what, |p, s| {
        crate::repo::replace_bytes(p, s.as_bytes())
    })
}

/// Before any request: the manifests this upload will write can be created in
/// their directory (a missing `sources/` is checked at the issue directory,
/// where it would be made). Probes with a temporary file of its own.
fn check_manifest_dir(issue: &Path) -> Result<(), String> {
    let sources = issue.join("sources");
    let dir = if sources.exists() {
        sources
    } else {
        issue.to_path_buf()
    };
    exclusive_temp(&dir.join(MANIFEST))
        .and_then(|(temp, file)| {
            drop(file);
            fs::remove_file(&temp)
        })
        .map_err(|e| format!("{} 不可写（{e}）：传完也记不下清单，未上传", dir.display()))
}

/// `(size, sha256)` per path of the last verified `offsite.tsv`; empty when it
/// is absent or was not written by a verified upload.
fn verified_fingerprints(issue: &Path) -> Result<HashMap<String, (u64, String)>, String> {
    let path = issue.join("sources").join(MANIFEST);
    let text = fs::read_to_string(&path).unwrap_or_default();
    if text.lines().next() != Some(VERIFIED) {
        return Ok(HashMap::new());
    }
    Ok(read_manifest(&path)?
        .into_iter()
        .map(|(path, size, sha)| (path, (size, sha)))
        .collect())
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
}

/// Why a request failed, in this program's own words. The server's `message`
/// and the client library's error text can both carry the address, the
/// account or the archive path, so neither is ever printed.
#[derive(Debug, PartialEq)]
enum Remote {
    /// The server's explicit "object not found".
    NotFound,
    Http(u16),
    Api(i64),
    Transport(String),
    Malformed(&'static str),
}

impl std::fmt::Display for Remote {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Remote::NotFound => f.write_str("远端不存在"),
            Remote::Http(status) => write!(f, "HTTP {status}"),
            Remote::Api(code) => {
                let kind = match code {
                    401 => "（认证失败）",
                    403 => "（无权限）",
                    _ => "",
                };
                write!(f, "接口返回 code {code}{kind}")
            }
            Remote::Transport(kind) => write!(f, "请求失败：{kind}"),
            Remote::Malformed(what) => write!(f, "响应{what}"),
        }
    }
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
    let valid =
        base == "/" || (crate::config::is_plain_path(base) && !base.split('/').any(foreign));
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
    client.list(dir).map(|_| ()).map_err(|e| e.to_string())
}

impl OpenList {
    fn connect(settings: &Settings, jobs: usize) -> Result<Self, String> {
        let base = settings.base.clone();
        // `api` reads the status itself, then the JSON `code`.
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
        let v = api(agent
            .post(format!("{base}/api/auth/login").as_str())
            .send_json(json!({ "username": settings.username, "password": settings.password })))
        .map_err(|e| format!("OpenList 登录失败：{e}"))?;
        let token = v["data"]["token"]
            .as_str()
            .ok_or("OpenList 登录响应缺少 token")?
            .to_string();
        let root = match &settings.pinned {
            None => settings.root.clone(),
            Some(p) => {
                let me = api(agent
                    .get(format!("{base}/api/me").as_str())
                    .header("Authorization", token.as_str())
                    .call())
                .map_err(|e| format!("无法核对 OpenList 账号基本路径：{e}"))?;
                let base_path = me["data"]["base_path"]
                    .as_str()
                    .ok_or("OpenList 未返回账号基本路径，拒绝上传")?;
                archive_root(base_path, p.account.as_deref(), &p.rules)?
            }
        };
        Ok(Self {
            agent,
            base,
            token,
            root,
        })
    }

    /// `dir` as messages may name it: below the archive root.
    fn shown<'a>(&self, dir: &'a str) -> &'a str {
        dir.strip_prefix(&self.root)
            .unwrap_or(dir)
            .trim_start_matches('/')
    }

    /// Remote file sizes under `dirs` keyed by full path, and the directories
    /// the remote does not have. Any other failure is returned with its
    /// directory.
    #[allow(clippy::type_complexity)]
    fn snapshot<'a>(
        &self,
        dirs: impl IntoIterator<Item = &'a str>,
    ) -> Result<(HashMap<String, u64>, BTreeSet<String>), (String, Remote)> {
        let mut sizes = HashMap::new();
        let mut absent = BTreeSet::new();
        for d in dirs {
            match self.list(d) {
                Ok(m) => sizes.extend(m),
                Err(Remote::NotFound) => {
                    absent.insert(d.to_string());
                }
                Err(e) => return Err((d.to_string(), e)),
            }
        }
        Ok((sizes, absent))
    }

    /// Sizes of the files directly under `dir`. `per_page: 0` means all
    /// entries (`model.PageReq.Validate`); no `refresh`, so this reads
    /// OpenList's directory cache, which a put updates.
    fn list(&self, dir: &str) -> Result<HashMap<String, u64>, Remote> {
        let v = api(self
            .agent
            .post(format!("{}/api/fs/list", self.base).as_str())
            .header("Authorization", self.token.as_str())
            .send_json(json!({ "path": dir, "password": "", "page": 1, "per_page": 0 })))?;
        // An empty directory is `"content": null`; a reply without the field
        // says nothing about the directory.
        let content = v["data"]
            .as_object()
            .and_then(|d| d.get("content"))
            .filter(|c| c.is_null() || c.is_array())
            .ok_or(Remote::Malformed("缺少 data.content 或类型不对"))?;
        file_sizes(dir, content)
    }

    fn put(&self, path: &str, body: &[u8]) -> Result<(), Remote> {
        api(self
            .agent
            .put(format!("{}/api/fs/put", self.base).as_str())
            .header("Authorization", self.token.as_str())
            .header("File-Path", encode_path(path).as_str())
            .header("As-Task", "false")
            .content_type("application/octet-stream")
            .send(body))
        .map(|_| ())
    }
}

/// Files (not subdirectories) of an `fs/list` `content` array, keyed by full
/// path; `null` content is an empty directory. An entry without a plain name,
/// a type and a size makes the whole listing unusable.
fn file_sizes(dir: &str, content: &Value) -> Result<HashMap<String, u64>, Remote> {
    let mut sizes = HashMap::new();
    for o in content.as_array().into_iter().flatten() {
        let name = o["name"]
            .as_str()
            .filter(|n| !n.is_empty() && !n.contains('/'));
        match (name, o["is_dir"].as_bool(), o["size"].as_u64()) {
            (Some(name), Some(false), Some(size)) => {
                sizes.insert(format!("{dir}/{name}"), size);
            }
            (Some(_), Some(true), Some(_)) => {}
            _ => return Err(Remote::Malformed("里有缺少名称、类型或大小的条目")),
        }
    }
    Ok(sizes)
}

/// OpenList answers HTTP 200 with `{"code": ..., "message": ..., "data": ...}`,
/// errors included.
fn api(r: Result<ureq::http::Response<ureq::Body>, ureq::Error>) -> Result<Value, Remote> {
    let mut resp = r.map_err(|e| Remote::Transport(transport_kind(&e)))?;
    let status = resp.status();
    if !status.is_success() {
        return Err(Remote::Http(status.as_u16()));
    }
    let v: Value = resp
        .body_mut()
        .read_json()
        .map_err(|_| Remote::Malformed("不是 JSON"))?;
    // `fs/list` of a missing path is `common.ErrorResp(c, err, 500)` with the
    // storage's "object not found"; the same words under any other code (an
    // auth or permission failure) or none are not a missing directory.
    match v["code"].as_i64() {
        Some(200) => Ok(v),
        Some(500)
            if v["message"]
                .as_str()
                .is_some_and(|m| m.contains("object not found")) =>
        {
            Err(Remote::NotFound)
        }
        Some(code) => Err(Remote::Api(code)),
        None => Err(Remote::Malformed("缺少 code")),
    }
}

fn transport_kind(e: &ureq::Error) -> String {
    match e {
        ureq::Error::Timeout(_) => "超时".into(),
        ureq::Error::HostNotFound => "域名解析失败".into(),
        ureq::Error::ConnectionFailed => "连接失败".into(),
        ureq::Error::Io(e) => format!("网络错误（{:?}）", e.kind()),
        ureq::Error::BadUri(_) => "地址无效".into(),
        ureq::Error::TooManyRedirects => "重定向过多".into(),
        _ => "其它网络错误".into(),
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
        assert!(args(&["d", "--upload", "--text-only"]).unwrap().text_only);
        for bad in [
            &["d", "--upload", "--jobs", "0"][..],
            &["d", "--upload", "--jobs=17"],
            &["d", "--upload", "--jobs", "x"],
            &["d", "--upload", "--jobs"],
            &["d", "--jobs", "2"],
            &["d", "--text-only"],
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

    fn listed(name: &str, size: u64) -> Value {
        json!({ "content": [{ "name": name, "size": size, "is_dir": false }] })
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
        let listing = |size: u64| ok(listed("a.png", size));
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
            "POST /api/fs/list" => ok(listed("a.png", 5)),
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

    #[test]
    fn the_publish_text_goes_with_every_upload_and_stays_unlisted() {
        let root = archive_repo("text", "");
        let dir = root.join("docs/2612/1206");
        let manifest = dir.join("sources/offsite.tsv");
        fs::create_dir_all(dir.join("sources")).unwrap();
        fs::write(dir.join("doc_1206_publish.txt"), "吠").unwrap();
        // The remote has both files at their local size.
        let (url, log) = fake(|line| match line {
            "POST /api/auth/login" => ok(json!({ "token": "t" })),
            "POST /api/fs/list" => ok(json!({ "content": [
                { "name": "a.png", "size": 5, "is_dir": false },
                { "name": "doc_1206_publish.txt", "size": 3, "is_dir": false },
            ] })),
            _ => ok(Value::Null),
        });
        let puts = || {
            let mut log = log.lock().unwrap();
            let puts: Vec<String> = log.drain(..).filter(|l| l.starts_with("PUT")).collect();
            puts
        };
        let text = "PUT /api/fs/put /radar/2612/1206/doc_1206_publish.txt";
        let mut client = Some(OpenList::connect(&fake_settings(&url, false), 1).unwrap());
        assert_eq!(process(&root, &dir, true, 1, &mut client).unwrap(), 0);
        assert_eq!(puts(), [text]);
        let listed = fs::read_to_string(&manifest).unwrap();
        assert!(listed.contains("images/a.png") && !listed.contains("doc_1206"));

        // Text only: an original missing here neither stops it nor leaves the
        // manifest.
        fs::remove_file(dir.join("images/a.png")).unwrap();
        assert!(prepare(&root, &dir, true).is_err());
        let target = prepare_text(&root, &dir).unwrap();
        let ol = client.as_ref().unwrap();
        let listing = list_target(ol, &target).unwrap();
        assert_eq!(transfer(ol, &target, listing, 1).unwrap(), 0);
        assert_eq!(puts(), [text]);
        assert_eq!(fs::read_to_string(&manifest).unwrap(), listed);

        fs::remove_file(dir.join("doc_1206_publish.txt")).unwrap();
        assert!(prepare_text(&root, &dir).is_err());
        let _ = fs::remove_dir_all(&root);

        // A repository that archives materials only never sends the text.
        let root = archive_repo("text-materials", "[offsite]\nmaterials_only = true\n");
        let dir = root.join("docs/2612/1206");
        fs::write(dir.join("doc_1206_publish.txt"), "吠").unwrap();
        assert!(prepare(&root, &dir, true).unwrap().text.is_none());
        assert!(prepare_text(&root, &dir).is_err());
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
    fn remote_errors_never_echo_the_server() {
        // A server that echoes everything back, short values included.
        let echo = "user=u pass=p tok=tk dir=/radar/2612 base=/team/home";
        let (url, _) = fake(move |line| match line {
            "POST /api/auth/login" => ok(json!({ "token": "tk" })),
            "GET /api/me" => ok(json!({ "base_path": "/" })),
            _ => (200, json!({ "code": 500, "message": echo }).to_string()),
        });
        let mut s = fake_settings(&url, true);
        let client = OpenList::connect(&s, 1).unwrap();
        let listed = client.list("/radar/2612").unwrap_err();
        assert_eq!(listed, Remote::Api(500));
        assert_eq!(client.put("/radar/2612/a.png", b"x"), Err(Remote::Api(500)));
        assert_eq!(check_remote(&s).unwrap_err(), "接口返回 code 500");
        assert_eq!(client.shown("/radar/2612/1206"), "2612/1206");
        // Client-side errors carry the URL; so did a refused root.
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
    fn only_an_explicit_not_found_is_a_new_directory() {
        for (reply, expected) in [
            (
                (
                    200,
                    json!({ "code": 500, "message": "object not found" }).to_string(),
                ),
                Remote::NotFound,
            ),
            // An HTTP failure never counts, whatever the body claims.
            (
                (
                    500,
                    json!({ "code": 200, "data": { "content": null } }).to_string(),
                ),
                Remote::Http(500),
            ),
            (
                (
                    404,
                    json!({ "code": 500, "message": "object not found" }).to_string(),
                ),
                Remote::Http(404),
            ),
            ((200, json!({ "code": 403 }).to_string()), Remote::Api(403)),
            // The words alone, under a refusal or without a code, are not it.
            (
                (
                    200,
                    json!({ "code": 403, "message": "object not found" }).to_string(),
                ),
                Remote::Api(403),
            ),
            (
                (200, json!({ "message": "object not found" }).to_string()),
                Remote::Malformed("缺少 code"),
            ),
        ] {
            let sent = reply.clone();
            let (url, _) = fake(move |line| match line {
                "POST /api/auth/login" => ok(json!({ "token": "t" })),
                _ => sent.clone(),
            });
            let client = OpenList::connect(&fake_settings(&url, false), 1).unwrap();
            assert_eq!(client.list("/radar").unwrap_err(), expected, "{reply:?}");
        }
    }

    #[test]
    fn a_listing_failure_stops_the_upload() {
        let root = archive_repo("unlisted", "");
        let dir = root.join("docs/2612/1206");
        fs::create_dir_all(dir.join("sources")).unwrap();
        let (url, log) = fake(|line| match line {
            "POST /api/auth/login" => ok(json!({ "token": "t" })),
            _ => (200, json!({ "code": 403, "message": "denied" }).to_string()),
        });
        let mut client = Some(OpenList::connect(&fake_settings(&url, false), 1).unwrap());
        let err = process(&root, &dir, true, 1, &mut client).unwrap_err();
        assert!(err.contains("未上传任何文件"), "{err}");
        assert!(!log.lock().unwrap().iter().any(|l| l.starts_with("PUT")));
        assert!(!dir.join("sources/offsite.tsv").exists());
        let _ = fs::remove_dir_all(&root);
    }

    const RADAR_TOML: &str = "[offsite]\nverified_manifest = true\nmaterials_only = true\n[publish]\nsteps = [\"outputs\"]\n";

    #[test]
    fn an_unwritable_verified_manifest_is_refused_before_any_request() {
        let root = archive_repo("manifest-dir", RADAR_TOML);
        let dir = root.join("docs/2612/1206");
        fs::create_dir_all(dir.join("sources/offsite.tsv")).unwrap();
        let err = prepare(&root, &dir, true).err().unwrap();
        assert!(err.contains("offsite.tsv"), "{err}");
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_read_only_sources_dir_stops_the_upload_before_any_request() {
        use std::os::unix::fs::PermissionsExt;
        let root = archive_repo("ro-sources", RADAR_TOML);
        let dir = root.join("docs/2612/1206");
        let sources = dir.join("sources");
        fs::create_dir_all(&sources).unwrap();
        fs::set_permissions(&sources, fs::Permissions::from_mode(0o555)).unwrap();
        // Root ignores permissions; nothing to test then.
        let probe = fs::write(sources.join("probe"), "");
        if probe.is_err() {
            let (url, log) = fake(|line| match line {
                "POST /api/auth/login" => ok(json!({ "token": "t" })),
                _ => ok(Value::Null),
            });
            let mut client = Some(OpenList::connect(&fake_settings(&url, false), 1).unwrap());
            log.lock().unwrap().clear();
            let err = process(&root, &dir, true, 1, &mut client).unwrap_err();
            assert!(err.contains("不可写"), "{err}");
            assert!(log.lock().unwrap().is_empty(), "{:?}", log.lock().unwrap());
            assert_eq!(fs::read_dir(&sources).unwrap().count(), 0);
        }
        fs::set_permissions(&sources, fs::Permissions::from_mode(0o755)).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn the_same_issue_twice_is_uploaded_once() {
        let root = archive_repo("twice", "");
        let dir = root.join("docs/2612/1206");
        fs::create_dir_all(dir.join("sources")).unwrap();
        let a = prepare(&root, &dir, true).unwrap();
        let rel = root.join("docs/2612/../2612/1206");
        let b = prepare(&root, &rel, true).unwrap();
        assert!(a.same_issue(&b));
        let other = root.join("docs/2612/1207");
        fs::create_dir_all(&other).unwrap();
        assert!(!a.same_issue(&prepare(&root, &other, true).unwrap()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_leftover_temp_file_is_never_reused() {
        let d = std::env::temp_dir().join(format!("barking-temp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let path = d.join("offsite.tsv");
        let first = d.join(format!(".offsite.tsv.{}.0.tmp", std::process::id()));
        fs::write(&first, "keep").unwrap();
        crate::repo::replace_bytes(&path, b"new\n").unwrap();
        assert_eq!(fs::read_to_string(&first).unwrap(), "keep");
        assert_eq!(fs::read_to_string(&path).unwrap(), "new\n");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn one_refused_issue_stops_a_whole_upload() {
        // The settings point nowhere: reaching the network would say so.
        let root = archive_repo("several", "");
        let second = root.join("docs/2612/1207");
        fs::create_dir_all(second.join("sources")).unwrap();
        fs::write(second.join("sources/offsite.tsv"), "broken\n").unwrap();
        fs::write(second.join("a.png"), b"1").unwrap();
        let first = root.join("docs/2612/1206");
        fs::create_dir_all(first.join("sources")).unwrap();
        let args = [
            first.display().to_string(),
            second.display().to_string(),
            "--upload".to_string(),
        ];
        assert_eq!(run(&args), ExitCode::FAILURE);
        assert!(!first.join("sources/offsite.tsv").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn manifest_rows_are_strict_and_replaced_whole() {
        let sha = "0".repeat(64);
        let good = format!("# h\n\nimages/a b.png\t5\t{sha}\r\n");
        assert_eq!(
            parse_manifest(&good).unwrap(),
            [("images/a b.png".to_string(), 5, sha.clone())]
        );
        for bad in [
            format!("images/a.png\tfive\t{sha}\n"),
            "images/a.png\t5\n".to_string(),
            "images/a.png\t5\tshort\n".to_string(),
            format!("images/a.png\t5\t{sha}\textra\n"),
            format!("\t5\t{sha}\n"),
        ] {
            assert!(parse_manifest(&bad).is_err(), "{bad:?}");
        }
        // A listing never rewrites a manifest it cannot read.
        let root = archive_repo("broken", "");
        let dir = root.join("docs/2612/1206");
        fs::create_dir_all(dir.join("sources")).unwrap();
        let manifest = dir.join("sources/offsite.tsv");
        fs::write(&manifest, "images/old.png\tfive\tx\n").unwrap();
        let err = process(&root, &dir, false, 1, &mut None).unwrap_err();
        assert!(err.contains("第 1 行"), "{err}");
        assert_eq!(
            fs::read_to_string(&manifest).unwrap(),
            "images/old.png\tfive\tx\n"
        );
        fs::remove_file(&manifest).unwrap();
        process(&root, &dir, false, 1, &mut None).unwrap();
        let left: Vec<_> = fs::read_dir(dir.join("sources"))
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left, ["offsite.tsv"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(unix)]
    #[test]
    fn a_name_the_manifest_cannot_hold_is_refused() {
        let root = archive_repo("tab", "");
        let dir = root.join("docs/2612/1206");
        fs::create_dir_all(dir.join("sources")).unwrap();
        fs::write(dir.join("images/a\tb.png"), b"1").unwrap();
        for upload in [false, true] {
            let err = process(&root, &dir, upload, 1, &mut None).unwrap_err();
            assert!(err.contains("制表符"), "{err}");
            assert!(!dir.join("sources/offsite.tsv").exists());
        }
        // A leading `#` would be written and then read back as a comment.
        fs::remove_file(dir.join("images/a\tb.png")).unwrap();
        fs::create_dir_all(dir.join("#archive")).unwrap();
        fs::write(dir.join("#archive/a.png"), b"1").unwrap();
        for upload in [false, true] {
            let err = process(&root, &dir, upload, 1, &mut None).unwrap_err();
            assert!(err.contains("以 # 开头"), "{err}");
            assert!(!dir.join("sources/offsite.tsv").exists());
        }
        let sha = "0".repeat(64);
        let err = parse_manifest(&format!("# h\n#archive/a.png\t1\t{sha}\n")).unwrap_err();
        assert!(err.contains("第 2 行"), "{err}");
        let _ = fs::remove_dir_all(&root);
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

            let old = "# openlist: size-verified\nimages/a.png\t5\taaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nimages/gone.png\t7\tbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\n";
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
        let m = file_sizes("/R/x", &content).unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!(m["/R/x/a.png"], 5);
        assert_eq!(m["/R/x/b c.pdf"], 7);
        assert!(file_sizes("/R/x", &Value::Null).unwrap().is_empty());
        for bad in [
            json!([{}]),
            json!([{ "name": "a", "size": 1 }]),
            json!([{ "name": "a", "is_dir": false }]),
            json!([{ "name": "sub", "is_dir": true }]),
            json!([{ "name": "a/b", "size": 1, "is_dir": false }]),
        ] {
            assert!(file_sizes("/R/x", &bad).is_err(), "{bad}");
        }
    }
}
