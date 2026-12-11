//! `barking sheet`: tile several PNGs into one labelled contact sheet, so an
//! executor (or reviewer) checks a batch of crops or cards with one image
//! read instead of one read per file. Each image keeps its aspect ratio
//! inside its cell; the label is `#N 文件名` so findings can cite it.
//! Rendering uses the headless Chrome capture shared with `barking shot page`.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use crate::card::{file_url, find_chrome, png_size};
use crate::cdp;

const USAGE: &str = "用法：barking sheet <输出.png> <图片.png>... [--cols N] [--width 像素]\n  把多张 PNG 拼成带编号的联系表；过高时自动分成 输出-1.png、输出-2.png …";
const DEFAULT_COLS: u32 = 3;
const DEFAULT_WIDTH: u32 = 1800;
const LABEL_H: u32 = 44;
const GAP: u32 = 12;
/// Chrome screenshots get unreliable past this height; split above it.
const MAX_SHEET_H: u32 = 12_000;

struct Opts {
    out: PathBuf,
    images: Vec<PathBuf>,
    cols: u32,
    width: u32,
}

fn parse_args(args: &[String]) -> Result<Opts, String> {
    let (mut cols, mut width) = (DEFAULT_COLS, DEFAULT_WIDTH);
    let mut paths = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--cols" | "--width" => {
                let v: u32 = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .filter(|v| *v > 0)
                    .ok_or_else(|| format!("{a} 需要正整数"))?;
                if a == "--cols" {
                    cols = v.min(8);
                } else {
                    width = v.clamp(400, 4000);
                }
            }
            f if f.starts_with("--") => return Err(format!("未知选项 {f}")),
            p => paths.push(PathBuf::from(p)),
        }
    }
    if paths.len() < 2 {
        return Err("需要输出路径和至少一张图片".into());
    }
    let out = paths.remove(0);
    if out.extension().and_then(|e| e.to_str()) != Some("png") {
        return Err("输出须为 .png".into());
    }
    Ok(Opts {
        out,
        images: paths,
        cols,
        width,
    })
}

/// One placed tile: index into the inputs and its box on its sheet.
#[derive(Debug, PartialEq)]
struct Tile {
    idx: usize,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
}

/// Lay `sizes` out in rows of `cols`, each cell `cell_w` wide and as tall as
/// the tallest scaled image of its row; start a new sheet when the next row
/// would pass `max_h`. Returns the sheets as (tiles, height).
fn layout(sizes: &[(u32, u32)], cols: u32, width: u32, max_h: u32) -> Vec<(Vec<Tile>, u32)> {
    let cell_w = (width - GAP * (cols + 1)) / cols;
    let mut sheets = Vec::new();
    let mut tiles = Vec::new();
    let mut y = GAP;
    for (row, chunk) in sizes.chunks(cols as usize).enumerate() {
        let scaled: Vec<u32> = chunk
            .iter()
            .map(|&(w, h)| ((u64::from(h) * u64::from(cell_w)) / u64::from(w.max(1))).max(1) as u32)
            .collect();
        let row_h = scaled
            .iter()
            .copied()
            .max()
            .unwrap_or(1)
            .min(max_h - 2 * GAP - LABEL_H);
        if !tiles.is_empty() && y + LABEL_H + row_h + GAP > max_h {
            sheets.push((std::mem::take(&mut tiles), y));
            y = GAP;
        }
        for (c, _) in chunk.iter().enumerate() {
            tiles.push(Tile {
                idx: row * cols as usize + c,
                x: GAP + c as u32 * (cell_w + GAP),
                y,
                w: cell_w,
                h: row_h,
            });
        }
        y += LABEL_H + row_h + GAP;
    }
    if !tiles.is_empty() {
        sheets.push((tiles, y));
    }
    sheets
}

fn html(tiles: &[Tile], images: &[PathBuf], width: u32, height: u32) -> Result<String, String> {
    let mut s = format!(
        "<!doctype html><meta charset=utf-8><style>body{{margin:0;width:{width}px;height:{height}px;background:#888;position:relative;font:600 26px/44px -apple-system,'PingFang SC','Noto Sans CJK SC',sans-serif}}.l{{position:absolute;color:#fff;background:#222;padding:0 10px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}.c{{position:absolute;background:#fff;display:flex;align-items:flex-start;justify-content:center}}.c img{{max-width:100%;max-height:100%;object-fit:contain}}</style><body>"
    );
    for t in tiles {
        let p = &images[t.idx];
        let name = label(p, images);
        let name = name.replace('&', "&amp;").replace('<', "&lt;");
        let _ = write!(
            s,
            "<div class=l style=\"left:{}px;top:{}px;width:{}px\">#{} {name}</div><div class=c style=\"left:{}px;top:{}px;width:{}px;height:{}px\"><img src=\"{}\"></div>",
            t.x,
            t.y,
            t.w - 20,
            t.idx + 1,
            t.x,
            t.y + LABEL_H,
            t.w,
            t.h,
            file_url(p)?
        );
    }
    s.push_str("</body>");
    Ok(s)
}

/// The file name, prefixed with the nearest 4-digit folder (the issue,
/// e.g. `1205/00-cover.png`) when another input has the same name.
fn label(p: &Path, all: &[PathBuf]) -> String {
    let name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("?")
        .to_string();
    let dup = all
        .iter()
        .filter(|q| q.file_name() == p.file_name())
        .count()
        > 1;
    if !dup {
        return name;
    }
    p.ancestors()
        .skip(1)
        .filter_map(|a| a.file_name().and_then(|n| n.to_str()))
        .find(|c| c.len() == 4 && c.bytes().all(|b| b.is_ascii_digit()))
        .map_or(name.clone(), |mmdd| format!("{mmdd}/{name}"))
}

/// A PNG ends with an IEND chunk (length 0, type, CRC); a truncated file
/// still passes [`png_size`] but renders as a broken-image box.
fn png_complete(bytes: &[u8]) -> bool {
    bytes.len() >= 12 && &bytes[bytes.len() - 8..bytes.len() - 4] == b"IEND"
}

/// Copy `from` to `to`, failing if `to` exists (exclusive create).
fn write_new(from: &Path, to: &Path) -> Result<(), String> {
    let err = |e: std::io::Error| format!("{}: {e}", to.display());
    let mut dst = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)
        .map_err(err)?;
    let mut src = fs::File::open(from).map_err(|e| format!("{}: {e}", from.display()))?;
    std::io::copy(&mut src, &mut dst).map_err(err)?;
    Ok(())
}

fn sheet_path(out: &Path, n: usize, total: usize) -> PathBuf {
    if total == 1 {
        return out.to_path_buf();
    }
    let stem = out.file_stem().and_then(|s| s.to_str()).unwrap_or("sheet");
    out.with_file_name(format!("{stem}-{n}.png"))
}

pub fn run(args: &[String]) -> ExitCode {
    let opts = match parse_args(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match make(&opts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

pub(crate) fn contact_sheet(out: &Path, images: Vec<PathBuf>) -> Result<(), String> {
    make(&Opts {
        out: out.to_owned(),
        images,
        cols: DEFAULT_COLS,
        width: DEFAULT_WIDTH,
    })
}

fn make(o: &Opts) -> Result<(), String> {
    let sizes = o
        .images
        .iter()
        .map(|p| png_size(p).map_err(|e| format!("{}：{e}（只支持 PNG）", p.display())))
        .collect::<Result<Vec<_>, _>>()?;
    for p in &o.images {
        let bytes = fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
        if !png_complete(&bytes) {
            return Err(format!(
                "{} 不完整（没有 IEND 结尾），可能截断了",
                p.display()
            ));
        }
    }
    let work = new_dir(&crate::config::scratch(&format!(
        "sheet-{}",
        std::process::id()
    ))?)?;
    let sheets = layout(
        &sizes,
        o.cols.min(o.images.len() as u32),
        o.width,
        MAX_SHEET_H,
    );
    let total = sheets.len();
    // Every target is checked before the first is written: a sheet never
    // replaces an input or an earlier file, including `out-N.png` leftovers.
    let targets: Vec<PathBuf> = (1..=total).map(|n| sheet_path(&o.out, n, total)).collect();
    if let Some(t) = targets.iter().find(|t| t.exists()) {
        return Err(format!(
            "{} 已存在：换一个输出名，联系表不覆盖文件",
            t.display()
        ));
    }
    let chrome = find_chrome()?;
    for (n, (tiles, height)) in sheets.iter().enumerate() {
        let page = work.join(format!("sheet-{}.html", n + 1));
        fs::write(&page, html(tiles, &o.images, o.width, *height)?)
            .map_err(|e| format!("{}: {e}", page.display()))?;
        let shot = work.join(format!("sheet-{}.png", n + 1));
        let size = (o.width, *height);
        let mut browser = cdp::launch(
            &chrome,
            &work.join("profile"),
            &["--allow-file-access-from-files".into()],
            size,
            &work.join("chrome.log"),
            Instant::now() + Duration::from_secs(120),
        )?;
        let pixels = capture_sheet(&mut browser, &page, size, tiles.len());
        browser.close();
        let pixels =
            pixels.map_err(|e| format!("联系表截图失败：{e}（HTML 留在 {}）", page.display()))?;
        fs::write(&shot, pixels).map_err(|e| format!("{}: {e}", shot.display()))?;
        if png_size(&shot)? != size {
            return Err(format!("联系表截图尺寸与布局不符：{}", shot.display()));
        }
        let out = &targets[n];
        write_new(&shot, out)?;
        let first = tiles.first().map_or(0, |t| t.idx + 1);
        let last = tiles.last().map_or(0, |t| t.idx + 1);
        println!(
            "{}（#{first}–#{last}，{}×{height}）",
            out.display(),
            o.width
        );
    }
    let _ = fs::remove_dir_all(&work);
    Ok(())
}

fn capture_sheet(
    page: &mut cdp::Page,
    html: &Path,
    (width, height): (u32, u32),
    count: usize,
) -> Result<Vec<u8>, String> {
    page.viewport(width, height, 1.0)?;
    if !page.navigate(&file_url(html)?)? {
        return Err("联系表页面未加载完成".into());
    }
    let ready = page.eval("Promise.all([document.fonts.ready, ...Array.from(document.images, img => img.decode())]).then(() => document.images.length)")?;
    if ready.as_u64() != Some(count as u64) {
        return Err("解码的缩略图数量与输入不符".into());
    }
    cdp::base64_decode(&page.screenshot_data()?)
}

/// Creates `wanted`, or `wanted-1`, `wanted-2`, …: the directory is removed
/// recursively afterwards, so it must be one this run made.
fn new_dir(wanted: &Path) -> Result<PathBuf, String> {
    let name = wanted.file_name().unwrap_or_default().to_string_lossy();
    for n in 0..100 {
        let dir = match n {
            0 => wanted.to_path_buf(),
            _ => wanted.with_file_name(format!("{name}-{n}")),
        };
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", dir.display())),
        }
    }
    Err(format!("{}: 同名临时目录太多，先清理", wanted.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_existing_work_dir_is_left_alone() {
        let wanted = std::env::temp_dir().join(format!("barking-newdir-{}", std::process::id()));
        let _ = fs::remove_dir_all(&wanted);
        fs::create_dir(&wanted).unwrap();
        fs::write(wanted.join("keep"), "x").unwrap();
        let made = new_dir(&wanted).unwrap();
        assert_ne!(made, wanted);
        assert!(wanted.join("keep").is_file());
        let _ = fs::remove_dir_all(&wanted);
        let _ = fs::remove_dir_all(&made);
    }

    #[test]
    fn args() {
        let a = |v: &[&str]| parse_args(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        let o = a(&["s.png", "a.png", "b.png", "--cols", "2"]).unwrap();
        assert_eq!((o.images.len(), o.cols, o.width), (2, 2, DEFAULT_WIDTH));
        assert!(a(&["s.png"]).is_err());
        assert!(a(&["s.jpg", "a.png"]).is_err());
        assert!(a(&["s.png", "a.png", "--cols", "0"]).is_err());
    }

    #[test]
    fn rows_take_the_tallest_and_split_when_too_high() {
        // 2 columns, 1000 wide: cell = (1000 - 36) / 2 = 482.
        let sheets = layout(&[(482, 100), (241, 100), (482, 482)], 2, 1000, 5000);
        assert_eq!(sheets.len(), 1);
        let (tiles, h) = &sheets[0];
        assert_eq!(tiles[0].h, 200); // row height = tallest scaled (241→482 doubles 100)
        assert_eq!(tiles[2].y, GAP + LABEL_H + 200 + GAP);
        assert_eq!(*h, tiles[2].y + LABEL_H + 482 + GAP);
        let split = layout(&[(100, 1000); 4], 1, 400, 2000);
        assert!(split.len() > 1);
        assert!(split.iter().all(|(_, h)| *h <= 2000));
        let idx: Vec<usize> = split
            .iter()
            .flat_map(|(t, _)| t.iter().map(|t| t.idx))
            .collect();
        assert_eq!(idx, [0, 1, 2, 3]);
    }

    #[test]
    fn names_of_split_sheets() {
        assert_eq!(
            sheet_path(Path::new("/t/s.png"), 1, 1),
            Path::new("/t/s.png")
        );
        assert_eq!(
            sheet_path(Path::new("/t/s.png"), 2, 3),
            Path::new("/t/s-2.png")
        );
    }

    #[test]
    fn duplicate_names_get_the_issue() {
        let all = vec![
            PathBuf::from("docs/2612/1205/images/publish/00-cover.png"),
            PathBuf::from("/tmp/x/00-cover.png"),
            PathBuf::from("docs/2612/1207/images/a.png"),
        ];
        assert_eq!(label(&all[0], &all), "1205/00-cover.png");
        assert_eq!(label(&all[1], &all), "00-cover.png");
        assert_eq!(label(&all[2], &all), "a.png");
    }

    #[test]
    fn png_end_and_exclusive_write() {
        assert!(png_complete(b"xxxx\0\0\0\0IEND\xaeB`\x82"));
        assert!(!png_complete(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"));
        let dir = std::env::temp_dir().join(format!("barking-sheet-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let (a, b) = (dir.join("a.png"), dir.join("b.png"));
        fs::write(&a, "new").unwrap();
        fs::write(&b, "old").unwrap();
        assert!(write_new(&a, &b).is_err());
        assert_eq!(fs::read_to_string(&b).unwrap(), "old");
        let c = dir.join("c.png");
        write_new(&a, &c).unwrap();
        assert_eq!(fs::read_to_string(&c).unwrap(), "new");
        let _ = fs::remove_dir_all(&dir);
    }
}
