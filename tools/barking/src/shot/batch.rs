//! Capture the frozen quote list. A unique visible text block is required
//! for each crop. The regular page and block actions own pixels and provenance.

use super::{Bg, BlockCrop, Ctx, DEFAULT_PAD, PageShot, Render};
use crate::page::Block;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    shot: Vec<Shot>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Shot {
    out: String,
    url: String,
    find: String,
    height: Option<u32>,
    #[serde(default)]
    skip: u32,
}

fn select(blocks: &[Block], needle: &str) -> Result<u32, String> {
    let needle = super::normalized_spacing(needle);
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let matches = |text: &str| {
        text.match_indices(&needle).any(|(at, _)| {
            let end = at + needle.len();
            !(needle.starts_with(word) && text[..at].ends_with(word)
                || needle.ends_with(word) && text[end..].starts_with(word))
        })
    };
    let mut hits = blocks
        .iter()
        .filter(|b| b.id > 0 && matches(&super::normalized_spacing(&b.text)));
    let first = hits
        .next()
        .ok_or("当前视口无命中，请核对现页、摘句或滚动位置")?;
    if hits.next().is_some() {
        return Err("摘句命中多个块，请补足原句或手工选择块号".into());
    }
    if first.clipped {
        return Err("命中块在视口边缘截断，请调整 height 或 skip".into());
    }
    if blocks.iter().any(|b| {
        b.id == 0 && first.x0 < b.x1 && b.x0 < first.x1 && first.y0 < b.y1 && b.y0 < first.y1
    }) {
        return Err("命中块与浮层重叠，请查看中间图".into());
    }
    Ok(first.id)
}

fn capture_page(ctx: &Ctx, shot: &Shot, name: &str) -> Result<Vec<Block>, String> {
    let page = PageShot {
        r: Render {
            url: shot.url.clone(),
            name: name.to_string(),
            width: 700,
            height: shot.height.unwrap_or(1600),
            scale: 2.0,
            chrome_args: Vec::new(),
        },
        skip: shot.skip,
    };
    super::do_page(ctx, &page, false)
}

fn crop(ctx: &Ctx, shot: &Shot, name: &str, blocks: &[Block]) -> Result<(), String> {
    let id = select(blocks, &shot.find)?;
    super::do_block(
        ctx,
        &BlockCrop {
            name: name.to_string(),
            out: shot.out.clone(),
            parts: vec![(id, id)],
            pad: DEFAULT_PAD,
            gap: DEFAULT_PAD,
            bg: Bg::Auto,
            url: shot.url.clone(),
        },
    )
}

fn public_url(root: &Path, url: &str) -> Result<(), String> {
    if url.split_once("://").is_some_and(|(scheme, _)| {
        scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")
    }) && super::log_url(root, url) == url
    {
        return Ok(());
    }
    Err("仓库内清单只收可公开保存的网址。含身份参数或本机路径时请使用库外临时清单".into())
}

/// The committed bytes include comments and old, commented-out URLs.
fn public_source<'a>(
    root: &Path,
    text: &str,
    urls: impl Iterator<Item = &'a str>,
) -> Result<(), String> {
    for url in urls {
        public_url(root, url)?;
    }
    for token in
        text.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '`' | '<' | '>'))
    {
        for (end, _) in token.match_indices("://") {
            let scheme = token[..end]
                .rsplit(|c: char| !c.is_ascii_alphabetic())
                .next()
                .unwrap_or("");
            if ["http", "https", "file"]
                .iter()
                .any(|s| scheme.eq_ignore_ascii_case(s))
            {
                public_url(root, &token[end - scheme.len()..])?;
            }
        }
    }
    Ok(())
}

/// A rejected list can still be lying in sources/ when ship is invoked.
/// Identify TOML by content: historical manifests also use .md.
pub(crate) fn check_archived_list(root: &Path, path: &Path) -> Result<(), String> {
    let bytes = fs::read(path).map_err(super::io_err(path))?;
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return Ok(());
    };
    if !text.contains('[') {
        return Ok(());
    }
    let doc = match toml::from_str::<toml::Table>(text) {
        Ok(doc) => doc,
        Err(_)
            if text
                .lines()
                .map(str::trim)
                .find(|l| !l.is_empty() && !l.starts_with('#'))
                .is_some_and(|l| l.starts_with("[[shot]]")) =>
        {
            return public_source(root, text, std::iter::empty());
        }
        Err(_) => return Ok(()),
    };
    if let Some(shots) = doc.get("shot").and_then(toml::Value::as_array) {
        return public_source(
            root,
            text,
            shots.iter().filter_map(|s| s.get("url")?.as_str()),
        );
    }
    Ok(())
}

pub(super) fn run(ctx: &Ctx, list: &Path, sheet: &Path) -> Result<(), String> {
    let path = list.canonicalize().map_err(super::io_err(list))?;
    let root = ctx
        .issue
        .root
        .canonicalize()
        .map_err(super::io_err(&ctx.issue.root))?;
    let in_repo = path.starts_with(&root);
    let text = fs::read_to_string(list).map_err(super::io_err(list))?;
    let list: List = toml::from_str(&text).map_err(|e: toml::de::Error| {
        let at = e.span().map(|span| span.start).unwrap_or(0);
        let line = text.as_bytes()[..at].iter().filter(|b| **b == b'\n').count() + 1;
        format!("截图清单第 {line} 行附近无法解析，请检查 [[shot]]、url、find、out 及可选的 height、skip")
    })?;
    if in_repo {
        public_source(&root, &text, list.shot.iter().map(|s| s.url.as_str()))?;
    }
    if list.shot.is_empty() {
        return Err("清单至少需要一项 [[shot]]".into());
    }
    if sheet.extension().and_then(|s| s.to_str()) != Some("png") || sheet.exists() {
        return Err(format!("联系表需要新的 .png 路径：{}", sheet.display()));
    }
    let parent = sheet
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = parent.canonicalize().map_err(super::io_err(parent))?;
    if !parent.is_dir() {
        return Err(format!("联系表目录不存在：{}", parent.display()));
    }
    let sheet_in_images = ctx.issue.images().canonicalize().is_ok_and(|p| p == parent);
    let mut names = BTreeSet::new();
    for shot in &list.shot {
        super::check_out(&shot.out)?;
        super::check_render_url(&shot.url)?;
        if shot.find.trim().is_empty() || shot.height == Some(0) {
            return Err(format!("{} 需要非空摘句和正数 height", shot.out));
        }
        if !names.insert(shot.out.to_ascii_lowercase()) {
            return Err(format!("清单输出名重复：{}", shot.out));
        }
        if sheet_in_images
            && sheet
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case(&shot.out))
        {
            return Err(format!("联系表与裁图同名：{}", shot.out));
        }
        ctx.check_free(&shot.out)?;
    }
    let mut images = Vec::new();
    let mut failures = Vec::new();
    let same_view = |a: &Shot, b: &Shot| {
        a.url == b.url && a.height.unwrap_or(1600) == b.height.unwrap_or(1600) && a.skip == b.skip
    };
    for (i, group) in list.shot.chunk_by(same_view).enumerate() {
        let name = format!("batch-{}-{}", std::process::id(), i + 1);
        let blocks = capture_page(ctx, &group[0], &name);
        for shot in group {
            let result = blocks
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|b| crop(ctx, shot, &name, b));
            match result {
                Ok(()) => images.push(ctx.issue.images().join(&shot.out)),
                Err(e) => {
                    eprintln!("{}：{e}", shot.out);
                    failures.push(shot.out.as_str());
                }
            }
        }
    }
    if !images.is_empty() {
        crate::sheet::contact_sheet(sheet, images).map_err(|e| {
            format!(
                "联系表失败：{e}。已成功的裁图已保留，可单独用 barking sheet 拼图。截图失败项：{}",
                failures.join("、")
            )
        })?;
    }
    if !failures.is_empty() {
        return Err(format!(
            "以下条目未生成，请只重跑这些条目：{}",
            failures.join("、")
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archived_lists_check_urls_including_comments_regardless_of_extension() {
        let path =
            std::env::temp_dir().join(format!("barking-shot-list-{}.md", std::process::id()));
        let root = path.parent().unwrap();
        let public = "[[shot]]\nurl = 'https://news.example/story?id=2'\n";
        fs::write(&path, public).unwrap();
        assert!(check_archived_list(root, &path).is_ok());
        for private in [
            "https://example.org/?token=test-private",
            "FILE:///Users/test/private",
        ] {
            fs::write(&path, format!("# previous URL={private}\n{public}")).unwrap();
            let error = check_archived_list(root, &path).unwrap_err();
            assert!(error.contains("库外临时清单") && !error.contains(private));
        }
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn requires_a_unique_complete_unobstructed_quote() {
        let block = Block {
            id: 1,
            x0: 5,
            y0: 5,
            x1: 40,
            y1: 60,
            tag: "p".into(),
            clipped: false,
            text: "原 文".into(),
        };
        let one = std::slice::from_ref(&block);
        assert_eq!(select(one, "原文").unwrap(), 1);
        assert!(select(one, "另一个词").is_err());
        let units = Block {
            text: "Throughput: 110 Mb/s".into(),
            ..block.clone()
        };
        assert!(select(std::slice::from_ref(&units), "110 MB/s").is_err());
        assert!(select(std::slice::from_ref(&units), "10 Mb/s").is_err());
        assert!(select(&[units], "110 Mb/s").is_ok());
        let second = Block {
            id: 2,
            ..block.clone()
        };
        assert!(select(&[block.clone(), second], "原文").is_err());
        let cut = Block {
            clipped: true,
            ..block.clone()
        };
        assert!(select(&[cut], "原文").is_err());
        let overlay = Block {
            id: 0,
            text: String::new(),
            ..block.clone()
        };
        assert!(select(&[block, overlay], "原文").is_err());
    }
}
