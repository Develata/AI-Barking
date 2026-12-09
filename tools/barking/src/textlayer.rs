//! Text layers: the exact text and word boxes of a screenshot, taken from the
//! page itself (DOM geometry for `shot page`, the PDF text layer for
//! `shot pdf`) instead of read back by OCR.
//!
//! A scratch render keeps its words in a `<name>.words.tsv` sidecar. Every
//! crop, block or stack that `barking shot` writes to `images/<out>.png`
//! from sources that all have words gets a layer file
//! `sources/text-layer/<out stem>.tsv`: the words that lie wholly inside the
//! output, in its pixels. `barking card` locates a note's quote in that layer
//! when it is there and still matches the image, and falls back to Tesseract
//! otherwise.
//!
//! The layer is bound to the image's decoded pixels (normalised to 8-bit
//! RGBA), not to its file bytes, so oxipng's lossless recompression at
//! publish time keeps it valid while any other change to the image (a
//! re-crop, a hand edit) makes it stale. A stale layer is never used.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::card::Word;

/// Directory under `sources/` holding the layer files.
pub(crate) const DIR: &str = "text-layer";
const HEADER: &str = "# barking text layer 1";
/// Confidence given to text-layer words: they are not guesses.
const CONF: f32 = 100.0;

/// Wide characters that sit next to each other without spaces: CJK
/// ideographs, kana, hangul, CJK punctuation and full-width forms.
pub(crate) fn wide(c: char) -> bool {
    matches!(c,
        '\u{2E80}'..='\u{9FFF}'
        | '\u{A960}'..='\u{A97F}'
        | '\u{AC00}'..='\u{D7FF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{FE30}'..='\u{FE4F}'
        | '\u{FF00}'..='\u{FFEF}')
}

/// `(width, height, sha256)` of the image's pixels as 8-bit RGBA.
pub(crate) fn pixel_digest(path: &Path) -> Result<(u32, u32, String), String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let limits = png::Limits { bytes: 1 << 30 };
    let mut dec = png::Decoder::new_with_limits(io::Cursor::new(&bytes), limits);
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec
        .read_info()
        .map_err(|e| format!("{} 不是可读的 PNG：{e}", path.display()))?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| format!("{} 太大", path.display()))?;
    let mut data = vec![0u8; size];
    let info = reader
        .next_frame(&mut data)
        .map_err(|e| format!("{} 解码失败：{e}", path.display()))?;
    data.truncate(info.buffer_size());
    let mut h = Sha256::new();
    h.update(info.width.to_le_bytes());
    h.update(info.height.to_le_bytes());
    let px = |rgba: [u8; 4], h: &mut Sha256| h.update(rgba);
    use png::ColorType::*;
    match info.color_type {
        Grayscale => data.iter().for_each(|&g| px([g, g, g, 255], &mut h)),
        GrayscaleAlpha => data
            .as_chunks::<2>()
            .0
            .iter()
            .for_each(|p| px([p[0], p[0], p[0], p[1]], &mut h)),
        Rgb => data
            .as_chunks::<3>()
            .0
            .iter()
            .for_each(|p| px([p[0], p[1], p[2], 255], &mut h)),
        Rgba => h.update(&data),
        Indexed => return Err(format!("{} 解码后仍是调色板", path.display())),
    }
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Ok((info.width, info.height, hex))
}

/// One row per word: `left top right bottom block par line text`, tab
/// separated, in pixels of the image the layer belongs to.
pub(crate) fn rows_tsv(words: &[Word]) -> String {
    let mut out = String::new();
    for w in words {
        let (b, p, l) = w.line;
        let text = w.text.replace(['\t', '\n', '\r'], " ");
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{b}\t{p}\t{l}\t{text}\n",
            w.left, w.top, w.right, w.bottom
        ));
    }
    out
}

fn parse_row(row: &str) -> Option<Word> {
    let f: Vec<&str> = row.splitn(8, '\t').collect();
    if f.len() != 8 || f[7].is_empty() {
        return None;
    }
    let n = |i: usize| f[i].parse::<u32>().ok();
    let (left, top, right, bottom) = (n(0)?, n(1)?, n(2)?, n(3)?);
    if right <= left || bottom <= top {
        return None;
    }
    Some(Word {
        text: f[7].to_string(),
        left,
        top,
        right,
        bottom,
        conf: CONF,
        line: (n(4)?, n(5)?, n(6)?),
    })
}

/// Parses rows written by [`rows_tsv`]; lines starting with `#` are comments.
pub(crate) fn parse_rows(text: &str) -> Result<Vec<Word>, String> {
    let mut out = Vec::new();
    for (i, row) in text.lines().enumerate() {
        if row.is_empty() || row.starts_with('#') {
            continue;
        }
        out.push(parse_row(row).ok_or_else(|| {
            format!(
                "第 {} 行不是 left<TAB>top<TAB>right<TAB>bottom<TAB>块<TAB>段<TAB>行<TAB>文字",
                i + 1
            )
        })?);
    }
    Ok(out)
}

/// The words lying wholly inside `[x0, x1) × [y0, y1)`, moved by the crop's
/// origin and then by `(dx, dy)` (a part's place in a stack). A word the edge
/// cuts is left out: its glyphs are not all in the image.
pub(crate) fn inside(
    words: &[Word],
    (x0, y0, x1, y1): (u32, u32, u32, u32),
    (dx, dy): (u32, u32),
) -> Vec<Word> {
    words
        .iter()
        .filter(|w| w.left >= x0 && w.top >= y0 && w.right <= x1 && w.bottom <= y1)
        .map(|w| Word {
            left: w.left - x0 + dx,
            top: w.top - y0 + dy,
            right: w.right - x0 + dx,
            bottom: w.bottom - y0 + dy,
            ..w.clone()
        })
        .collect()
}

/// `sources/text-layer/<stem>.tsv` for image `images/<name>` of `issue_dir`.
pub(crate) fn layer_path(issue_dir: &Path, image_name: &str) -> PathBuf {
    let stem = Path::new(image_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(image_name);
    issue_dir
        .join("sources")
        .join(DIR)
        .join(format!("{stem}.tsv"))
}

/// Writes the layer of `image` (already written) with `words`, bound to its
/// pixels; `source` says where the words came from. An empty `words` writes
/// nothing and removes a stale layer of the same name.
pub(crate) fn write(
    issue_dir: &Path,
    image: &Path,
    words: &[Word],
    source: &str,
) -> Result<Option<PathBuf>, String> {
    let name = image
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("输出文件名不是 UTF-8")?;
    let path = layer_path(issue_dir, name);
    if words.is_empty() {
        remove(issue_dir, name, false)?;
        return Ok(None);
    }
    let (w, h, digest) = pixel_digest(image)?;
    let mut text = format!(
        "{HEADER}\npixels\t{w}\t{h}\t{digest}\nsource\t{}\n",
        source.replace(['\t', '\n', '\r'], " ")
    );
    text.push_str(&rows_tsv(words));
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let tmp = path.with_extension(format!("tsv.writing-{}", std::process::id()));
    fs::write(&tmp, text)
        .and_then(|()| fs::rename(&tmp, &path))
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("{}: {e}", path.display())
        })?;
    Ok(Some(path))
}

/// Removes the layer of `images/<image_name>`, if any: a new image of that
/// name made without words must not inherit an old one's.
///
/// A layer folder that is not a folder is an error (`card` would report the
/// layer as broken), except when `lenient`: withdrawing an image, where no
/// layer can be there anyway.
pub(crate) fn remove(issue_dir: &Path, image_name: &str, lenient: bool) -> Result<(), String> {
    let p = layer_path(issue_dir, image_name);
    match fs::remove_file(&p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotADirectory && !lenient => Err(format!(
            "{}: {e}（sources/text-layer 不是文件夹）",
            p.display()
        )),
        // Not there, or its folder is not a folder: there is no layer.
        Err(e)
            if !matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            Err(format!("{}: {e}", p.display()))
        }
        _ => Ok(()),
    }
}

/// A layer that matches its image.
pub(crate) struct Layer {
    pub(crate) words: Vec<Word>,
    /// SHA-256 of the layer file, for the card cache.
    pub(crate) file_hash: String,
}

/// Why a layer file was not used.
#[derive(Debug, PartialEq)]
pub(crate) enum Unused {
    /// There is none.
    Absent,
    /// It belongs to other pixels (the image was replaced or edited).
    Stale,
}

/// The layer of base image `raw` (`<issue>/images/<name>.png`). `Err` for a
/// layer file that cannot be read or parsed: a broken layer is reported, not
/// silently replaced by OCR.
pub(crate) fn for_raw(raw: &Path) -> Result<Result<Layer, Unused>, String> {
    let (Some(images), Some(name)) = (raw.parent(), raw.file_name().and_then(|n| n.to_str()))
    else {
        return Ok(Err(Unused::Absent));
    };
    let Some(issue_dir) = images.parent() else {
        return Ok(Err(Unused::Absent));
    };
    let path = layer_path(issue_dir, name);
    let bytes = match fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Err(Unused::Absent)),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let text =
        String::from_utf8(bytes.clone()).map_err(|_| format!("{} 不是 UTF-8", path.display()))?;
    let mut rows = text.lines();
    if rows.next() != Some(HEADER) {
        return Err(format!("{} 首行应为「{HEADER}」", path.display()));
    }
    let bound = rows
        .next()
        .and_then(|r| {
            let f: Vec<&str> = r.split('\t').collect();
            match f.as_slice() {
                ["pixels", w, h, d]
                    if d.len() == 64 && d.bytes().all(|b| b.is_ascii_hexdigit()) =>
                {
                    Some((
                        w.parse::<u32>().ok()?,
                        h.parse::<u32>().ok()?,
                        d.to_ascii_lowercase(),
                    ))
                }
                _ => None,
            }
        })
        .ok_or_else(|| {
            format!(
                "{} 第 2 行应为 pixels<TAB>宽<TAB>高<TAB>sha256",
                path.display()
            )
        })?;
    if !rows.next().is_some_and(|r| r.starts_with("source\t")) {
        return Err(format!("{} 第 3 行应为 source<TAB>来源", path.display()));
    }
    let body: Vec<&str> = rows.collect();
    let words = parse_rows(&body.join("\n")).map_err(|e| format!("{}: 正文{e}", path.display()))?;
    // `write` never makes an empty layer; one is a truncated file.
    if words.is_empty() {
        return Err(format!("{} 没有词（文件不完整？）", path.display()));
    }
    if pixel_digest(raw)? != bound {
        return Ok(Err(Unused::Stale));
    }
    if let Some(w) = words
        .iter()
        .find(|w| w.right > bound.0 || w.bottom > bound.1)
    {
        return Err(format!(
            "{}: 词「{}」超出图像 {}×{}",
            path.display(),
            w.text,
            bound.0,
            bound.1
        ));
    }
    let file_hash: String = Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(Ok(Layer { words, file_hash }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, l: u32, t: u32, r: u32, b: u32, line: u32) -> Word {
        Word {
            text: text.into(),
            left: l,
            top: t,
            right: r,
            bottom: b,
            conf: CONF,
            line: (1, 0, line),
        }
    }

    fn write_png(path: &Path, w: u32, h: u32, ct: png::ColorType, data: &[u8]) {
        let file = fs::File::create(path).unwrap();
        let mut enc = png::Encoder::new(file, w, h);
        enc.set_color(ct);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(data).unwrap();
    }

    fn tmp(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("barking-textlayer-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("images")).unwrap();
        d
    }

    #[test]
    fn rows_round_trip() {
        let ws = vec![word("坚", 1, 2, 3, 4, 0), word("hello,", 5, 2, 30, 4, 0)];
        assert_eq!(parse_rows(&rows_tsv(&ws)).unwrap(), ws);
        assert!(parse_rows("1\t2\t3\n").is_err());
        assert!(
            parse_rows("5\t2\t3\t4\t0\t0\t0\tx\n").is_err(),
            "right <= left"
        );
    }

    #[test]
    fn inside_keeps_whole_words_and_moves_them() {
        let ws = vec![
            word("a", 10, 10, 20, 20, 0),
            word("cut", 95, 10, 110, 20, 0),
            word("b", 30, 50, 40, 60, 1),
        ];
        let got = inside(&ws, (5, 5, 100, 100), (0, 7));
        assert_eq!(
            got,
            vec![word("a", 5, 12, 15, 22, 0), word("b", 25, 52, 35, 62, 1)]
        );
    }

    #[test]
    fn the_digest_ignores_encoding_but_not_pixels() {
        let d = tmp("digest");
        let (a, b, c) = (d.join("a.png"), d.join("b.png"), d.join("c.png"));
        // The same two pixels as RGB and as RGBA with opaque alpha.
        write_png(&a, 2, 1, png::ColorType::Rgb, &[1, 2, 3, 4, 5, 6]);
        write_png(
            &b,
            2,
            1,
            png::ColorType::Rgba,
            &[1, 2, 3, 255, 4, 5, 6, 255],
        );
        write_png(&c, 2, 1, png::ColorType::Rgb, &[1, 2, 3, 4, 5, 7]);
        assert_eq!(pixel_digest(&a).unwrap(), pixel_digest(&b).unwrap());
        assert_ne!(pixel_digest(&a).unwrap(), pixel_digest(&c).unwrap());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_layer_is_used_only_for_its_own_pixels() {
        let d = tmp("bind");
        let raw = d.join("images/x-raw.png");
        write_png(&raw, 4, 2, png::ColorType::Rgb, &[9; 24]);
        assert_eq!(for_raw(&raw).unwrap().err(), Some(Unused::Absent));
        let ws = vec![word("hi", 0, 0, 3, 2, 0)];
        let path = write(&d, &raw, &ws, "test").unwrap().unwrap();
        assert_eq!(path, d.join("sources/text-layer/x-raw.tsv"));
        let layer = for_raw(&raw).unwrap().ok().unwrap();
        assert_eq!(layer.words, ws);
        // Same file name, other pixels: stale, never used.
        fs::remove_file(&raw).unwrap();
        write_png(&raw, 4, 2, png::ColorType::Rgb, &[8; 24]);
        assert_eq!(for_raw(&raw).unwrap().err(), Some(Unused::Stale));
        // A new image without words removes the old layer.
        write(&d, &raw, &[], "test").unwrap();
        assert!(!path.exists());
        // A broken layer is an error, not a silent fallback.
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "# barking text layer 1\nnonsense\n").unwrap();
        assert!(for_raw(&raw).is_err());
        // A malformed digest is broken, not stale; a layer cut after its
        // header is broken, not an empty valid layer.
        let (w, h, dg) = pixel_digest(&raw).unwrap();
        let bad = "z".repeat(64);
        fs::write(
            &path,
            format!("{HEADER}\npixels\t{w}\t{h}\t{bad}\nsource\tt\n0\t0\t1\t1\t0\t0\t0\ta\n"),
        )
        .unwrap();
        assert!(for_raw(&raw).err().unwrap().contains("第 2 行"));
        fs::write(
            &path,
            format!("{HEADER}\npixels\t{w}\t{h}\t{dg}\nsource\tt\n"),
        )
        .unwrap();
        assert!(for_raw(&raw).err().unwrap().contains("没有词"));
        // The same digest in upper case is the same digest.
        let up = dg.to_ascii_uppercase();
        fs::write(
            &path,
            format!("{HEADER}\npixels\t{w}\t{h}\t{up}\nsource\tt\n0\t0\t1\t1\t0\t0\t0\ta\n"),
        )
        .unwrap();
        assert!(for_raw(&raw).unwrap().is_ok());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_word_outside_the_image_is_refused() {
        let d = tmp("outside");
        let raw = d.join("images/y.png");
        write_png(&raw, 4, 2, png::ColorType::Rgb, &[9; 24]);
        write(&d, &raw, &[word("far", 0, 0, 9, 2, 0)], "test").unwrap();
        assert!(for_raw(&raw).err().unwrap().contains("超出图像"));
        let _ = fs::remove_dir_all(&d);
    }
}
