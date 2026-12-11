//! `barking shot page`: one page load gives the screenshot, the word boxes of
//! every visible text and a catalogue of the page's blocks (paragraphs,
//! headings, list items, tables, figures, images), all in the screenshot's
//! pixels.
//!
//! The probe script only reads the page: computed styles, element boxes and
//! `Range.getClientRects()`. It never hides banners, removes elements or
//! scrolls beyond what `--skip` asks; what is captured is what a visitor with
//! this window sees. Geometry and pixels come from the same load: the probe
//! runs before and after the capture and the two results must agree, or the
//! page was still moving and the capture is retried (then refused).

use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::card::Word;
use crate::cdp;

/// What the probe returns; see `PROBE`.
const PROBE: &str = r#"(() => {
  const WIDE = '⺀-鿿ꥠ-꥿가-퟿豈-﫿︰-﹏＀-￯';
  const TOK = new RegExp('[' + WIDE + ']|[^\\s' + WIDE + ']+', 'g');
  const vw = innerWidth, vh = innerHeight;
  const styles = new Map();
  const cs = e => { let s = styles.get(e); if (!s) { s = getComputedStyle(e); styles.set(e, s); } return s; };
  const isInline = d => d.startsWith('inline') || d === 'contents' || d.startsWith('ruby');
  const SKIP = new Set(['SCRIPT', 'STYLE', 'NOSCRIPT', 'TEMPLATE', 'TITLE', 'OPTION', 'SELECT', 'TEXTAREA']);
  const ATOM = new Set(['TABLE', 'FIGURE', 'PRE']);
  const root = document.body || document.documentElement;
  const ownerIdx = new Map(), owners = [], words = [];
  const ownerOf = el => {
    let e = el;
    while (e !== root && e.parentElement && isInline(cs(e).display)) e = e.parentElement;
    return e;
  };
  // Visually hidden text has boxes but no pixels and must not become words:
  // an element or any ancestor fully transparent (opacity does not
  // inherit, so each ancestor is checked), or clipped away (the "sr-only"
  // pattern: a 1 px box that clips its overflow, `clip: rect(0 0 0 0)`,
  // `clip-path: inset(50%)`).
  const hiddenMemo = new Map();
  const clippedAway = el => {
    if (!el) return false;
    let v = hiddenMemo.get(el);
    if (v !== undefined) return v;
    const st = cs(el);
    if (el === root || el === document.documentElement) {
      v = parseFloat(st.opacity) === 0 || clippedAway(el.parentElement);
      hiddenMemo.set(el, v);
      return v;
    }
    const r = el.getBoundingClientRect();
    v = parseFloat(st.opacity) === 0 ||
      (st.clip && st.clip !== 'auto') ||
      (st.clipPath && /inset\(\s*50%/.test(st.clipPath)) ||
      (st.overflow !== 'visible' && (r.width <= 1 || r.height <= 1)) ||
      clippedAway(el.parentElement);
    hiddenMemo.set(el, v);
    return v;
  };
  // The box an element's content is clipped to by its ancestors' overflow
  // (per axis), as [l, t, r, b]: each clipping ancestor's padding box (the
  // edge `overflow` clips at). Conservative: every ancestor's clip applies,
  // even to fixed or absolutely positioned content that may escape it; that
  // can drop shown words, never keep hidden ones.
  const INF = [-Infinity, -Infinity, Infinity, Infinity];
  const clipMemo = new Map();
  const clipBox = el => {
    if (!el || el === root || el === document.documentElement) return INF;
    let c = clipMemo.get(el);
    if (c) return c;
    const st = cs(el);
    c = clipBox(el.parentElement);
    // `overflow` does not apply to inline boxes.
    const cx = st.overflowX !== 'visible', cy = st.overflowY !== 'visible';
    if ((cx || cy) && st.display !== 'inline') {
      const r = el.getBoundingClientRect();
      const l = r.left + el.clientLeft, t = r.top + el.clientTop;
      const b = [l, t, l + el.clientWidth, t + el.clientHeight];
      c = [cx ? Math.max(c[0], b[0]) : c[0], cy ? Math.max(c[1], b[1]) : c[1],
           cx ? Math.min(c[2], b[2]) : c[2], cy ? Math.min(c[3], b[3]) : c[3]];
    }
    clipMemo.set(el, c);
    return c;
  };
  // A box counts as shown if it lies inside the clip across (whole width:
  // a word cut at the side keeps only its visible characters, see below)
  // and its vertical centre is inside: an inline box is often taller than a
  // tight line, so requiring its whole height would drop visible headings.
  const inClip = (r, c) => {
    const y = (r.top + r.bottom) / 2;
    return r.left >= c[0] - 1 && r.right <= c[2] + 1 && y >= c[1] && y <= c[3];
  };
  const range = document.createRange();
  const visible = r => r.width > 0 && r.height > 0;
  // How a word joins the one before it (field 6), for rebuilding search
  // text: 1 whitespace before it in the source, 0 none, 2 a later piece of
  // the same token (never a space). A gap in pixels says nothing about a
  // space; text that yields no words (display: none) passes its whitespace on.
  let prevWs = true;
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    const p = n.parentElement;
    if (!p || SKIP.has(p.tagName.toUpperCase()) || p.closest('svg')) continue;
    const st = cs(p);
    if (st.visibility !== 'visible' || parseFloat(st.opacity) === 0 || clippedAway(p)) continue;
    const t = n.data;
    if (!/\S/.test(t)) { prevWs = true; continue; }
    const clip = clipBox(p);
    const own = ownerOf(p);
    let oi = ownerIdx.get(own);
    if (oi === undefined) { oi = owners.length; ownerIdx.set(own, oi); owners.push(own); }
    TOK.lastIndex = 0;
    const before = words.length;
    for (let m; (m = TOK.exec(t)); ) {
      const gap = m.index > 0 ? /\s/.test(t[m.index - 1]) : prevWs;
      range.setStart(n, m.index); range.setEnd(n, m.index + m[0].length);
      // Decided on all of the token's boxes, before clipping: a token whose
      // boxes are not one whole, shown box is split character by character,
      // so a clipped piece never lends its text to a shown one.
      const rs = Array.from(range.getClientRects()).filter(visible);
      if (rs.length === 0) continue;
      if (rs.length === 1 && inClip(rs[0], clip)) { const r = rs[0]; words.push([m[0], r.left, r.top, r.right, r.bottom, oi, gap ? 1 : 0]); continue; }
      // A token the line wraps, cut by a clip, or split by a ligature: one
      // word per shown piece.
      let cur = null, first = true;
      for (let i = 0; i < m[0].length; ) {
        const len = m[0].codePointAt(i) > 0xFFFF ? 2 : 1;
        range.setStart(n, m.index + i); range.setEnd(n, m.index + i + len);
        const r = Array.from(range.getClientRects()).find(r => visible(r) && inClip(r, clip));
        const ch = m[0].slice(i, i + len);
        i += len;
        if (!r) continue;
        if (cur && Math.abs(r.top - cur[2]) < Math.max(1, (cur[4] - cur[2]) / 2) && r.left >= cur[3] - 1) {
          cur[0] += ch; cur[3] = Math.max(cur[3], r.right);
          cur[2] = Math.min(cur[2], r.top); cur[4] = Math.max(cur[4], r.bottom);
        } else {
          if (cur) words.push(cur);
          cur = [ch, r.left, r.top, r.right, r.bottom, oi, first ? (gap ? 1 : 0) : 2];
          first = false;
        }
      }
      if (cur) words.push(cur);
    }
    prevWs = words.length > before ? /\s$/.test(t) : prevWs || /\s/.test(t);
    if (words.length > 400000) throw new Error('页面文字过多（超过 40 万个词）');
  }
  const atomOf = el => {
    let top = el;
    for (let e = el; e && e !== root; e = e.parentElement) if (ATOM.has(e.tagName.toUpperCase())) top = e;
    return top;
  };
  // A text block is cropped to its own text, not to its element box: a
  // floating share bar or a wide container may cover the box's margins.
  const ownerBox = owners.map(() => null);
  for (const w of words) {
    const b = ownerBox[w[5]];
    ownerBox[w[5]] = b ? [Math.min(b[0], w[1]), Math.min(b[1], w[2]), Math.max(b[2], w[3]), Math.max(b[3], w[4])] : [w[1], w[2], w[3], w[4]];
  }
  const cand = new Set(owners.map(atomOf));
  for (const m of root.querySelectorAll('img,svg,canvas,video,iframe,object,embed')) {
    if (m.parentElement && m.parentElement.closest('svg')) continue;
    const r = m.getBoundingClientRect();
    if (r.width * r.height < 1024 || cs(m).visibility !== 'visible' || clippedAway(m)) continue;
    cand.add(atomOf(m));
  }
  // The root itself is a block only for text it owns directly.
  const list = Array.from(cand).filter(e => e !== document.documentElement && (e !== root || ownerIdx.has(root)));
  // Owners inside each table / figure / pre, in one pass.
  const byAtom = new Map();
  owners.forEach((o, i) => {
    const a = atomOf(o);
    if (a !== o) { let l = byAtom.get(a); if (!l) byAtom.set(a, l = []); l.push(i); }
  });
  list.sort((a, b) => a === b ? 0 : (a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1));
  const blocks = [];
  for (const e of list) {
    if (clippedAway(e)) continue;
    const er = e.getBoundingClientRect();
    const oi = ownerIdx.get(e);
    const tight = oi !== undefined && !ATOM.has(e.tagName.toUpperCase()) && ownerBox[oi];
    const r = tight ? { left: tight[0], top: tight[1], right: tight[2], bottom: tight[3], width: tight[2] - tight[0], height: tight[3] - tight[1] } : er;
    if (!visible(r) || r.bottom <= 0 || r.top >= vh || r.right <= 0 || r.left >= vw) continue;
    // Its words: its own, or for a table / figure / pre everything inside.
    // The label is only a fallback for blocks without words (images).
    const mine = ATOM.has(e.tagName.toUpperCase()) ? (byAtom.get(e) || []).slice() : [];
    if (oi !== undefined) mine.push(oi);
    const label = (e.getAttribute('alt') || e.getAttribute('aria-label') || '').replace(/\s+/g, ' ').trim();
    blocks.push([e.tagName.toLowerCase(), r.left, r.top, r.right, r.bottom, label, mine]);
  }
  // Fixed and sticky elements float over whatever lies under them; a crop
  // that overlaps one is reported.
  const overlays = [];
  for (const e of root.querySelectorAll('*')) {
    const pos = cs(e).position;
    if (pos !== 'fixed' && pos !== 'sticky') continue;
    if (e.parentElement && overlays.some(o => o[6].contains(e))) continue;
    const r = e.getBoundingClientRect();
    if (!visible(r) || cs(e).visibility !== 'visible' || r.bottom <= 0 || r.top >= vh) continue;
    const label = (e.innerText || e.getAttribute('aria-label') || '').replace(/\s+/g, ' ').trim().slice(0, 30);
    overlays.push([pos + ':' + e.tagName.toLowerCase(), r.left, r.top, r.right, r.bottom, label, e]);
  }
  const sh = Math.max(document.documentElement.scrollHeight, root.scrollHeight);
  return { vw, vh, sy: scrollY, sh, words, blocks, overlays: overlays.map(o => o.slice(0, 6)) };
})()"#;

/// One entry of the block catalogue, in screenshot pixels.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Block {
    /// 1-based, in document order.
    pub(crate) id: u32,
    pub(crate) x0: u32,
    pub(crate) y0: u32,
    pub(crate) x1: u32,
    pub(crate) y1: u32,
    pub(crate) tag: String,
    /// Only partly inside the screenshot.
    pub(crate) clipped: bool,
    pub(crate) text: String,
}

pub(crate) struct Opts<'a> {
    /// Interactive block listings can also identify artwork by its alt text.
    /// Automated quote selection must match text actually laid out on the page.
    pub(crate) include_labels: bool,
    pub(crate) url: &'a str,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) scale: f64,
    pub(crate) skip: u32,
    pub(crate) chrome_args: &'a [String],
}

pub(crate) struct Capture {
    pub(crate) png: Vec<u8>,
    pub(crate) words: Vec<Word>,
    pub(crate) blocks: Vec<Block>,
    /// The page's full height and where the screenshot starts, in CSS px.
    pub(crate) page_height: f64,
    pub(crate) scroll_y: f64,
    pub(crate) notes: Vec<String>,
}

const LOAD_WAIT: Duration = Duration::from_secs(30);
const SETTLE: Duration = Duration::from_millis(1500);
const ATTEMPTS: usize = 3;

/// Loads `o.url` in headless Chrome and captures it (see the module docs).
pub(crate) fn capture(
    chrome: &std::path::Path,
    work: &std::path::Path,
    o: &Opts,
    log: &std::path::Path,
    deadline: Instant,
) -> Result<Capture, String> {
    let profile = work.join(format!("profile-{}", std::process::id()));
    let mut page = cdp::launch(
        chrome,
        &profile,
        o.chrome_args,
        (o.width, o.height),
        log,
        deadline,
    )?;
    let result = run(&mut page, o);
    page.close();
    result
}

fn run(page: &mut cdp::Page, o: &Opts) -> Result<Capture, String> {
    let mut notes = Vec::new();
    page.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": o.width, "height": o.height, "deviceScaleFactor": o.scale, "mobile": false}),
    )?;
    // Light, as most visitors see a page; headless Chrome otherwise follows
    // the host's dark mode.
    page.call(
        "Emulation.setEmulatedMedia",
        json!({"features": [{"name": "prefers-color-scheme", "value": "light"}]}),
    )?;
    page.call("Page.enable", json!({}))?;
    let nav = page.call("Page.navigate", json!({"url": o.url}))?;
    if let Some(e) = nav["errorText"].as_str().filter(|e| !e.is_empty()) {
        return Err(format!("页面打不开：{e}"));
    }
    if !page.wait_event("Page.loadEventFired", Instant::now() + LOAD_WAIT)? {
        notes.push("注意：30 秒内页面没有触发 load，按当前状态截图".to_string());
    }
    thread::sleep(SETTLE);
    page.eval("document.fonts ? document.fonts.ready.then(() => true) : true")?;
    if o.skip > 0 {
        page.eval(&format!(
            "new Promise(r => {{ window.scrollTo(0, {}); requestAnimationFrame(() => requestAnimationFrame(() => r(true))); }})",
            o.skip
        ))?;
        thread::sleep(Duration::from_millis(500));
    }
    for attempt in 0..ATTEMPTS {
        if Instant::now() >= page.deadline() {
            break;
        }
        let before = page.eval(PROBE)?;
        let shot = page.call(
            "Page.captureScreenshot",
            json!({"format": "png", "fromSurface": true}),
        )?;
        let after = page.eval(PROBE)?;
        if before != after {
            if attempt + 1 < ATTEMPTS {
                thread::sleep(SETTLE);
            }
            continue;
        }
        let data = shot["data"].as_str().ok_or("Chrome 没有返回截图")?;
        let png = cdp::base64_decode(data)?;
        let size = png_dims(&png)?;
        return convert(&before, png, size, o, notes);
    }
    Err(format!(
        "页面在截图前后仍在变化（试了 {ATTEMPTS} 次）：可能有轮播、动画或懒加载；换个 --height / --skip，或改用 render 后按像素框裁切"
    ))
}

fn png_dims(png: &[u8]) -> Result<(u32, u32), String> {
    if png.len() < 24 || &png[..8] != b"\x89PNG\r\n\x1a\n" || &png[12..16] != b"IHDR" {
        return Err("Chrome 返回的截图不是 PNG".into());
    }
    let w = u32::from_be_bytes([png[16], png[17], png[18], png[19]]);
    let h = u32::from_be_bytes([png[20], png[21], png[22], png[23]]);
    Ok((w, h))
}

/// Pixel box of a CSS rect: widened to whole pixels, then clamped to the
/// image. `None` when nothing of it is inside.
fn to_px(r: [f64; 4], (sx, sy): (f64, f64), (w, h): (u32, u32)) -> Option<([u32; 4], bool)> {
    let raw = [
        (r[0] * sx).floor(),
        (r[1] * sy).floor(),
        (r[2] * sx).ceil(),
        (r[3] * sy).ceil(),
    ];
    let c = [
        raw[0].clamp(0.0, f64::from(w)),
        raw[1].clamp(0.0, f64::from(h)),
        raw[2].clamp(0.0, f64::from(w)),
        raw[3].clamp(0.0, f64::from(h)),
    ];
    if c[2] <= c[0] || c[3] <= c[1] {
        return None;
    }
    let clipped = c != raw;
    Some((
        [c[0] as u32, c[1] as u32, c[2] as u32, c[3] as u32],
        clipped,
    ))
}

fn rect_of(v: &Value) -> Option<[f64; 4]> {
    Some([
        v[1].as_f64()?,
        v[2].as_f64()?,
        v[3].as_f64()?,
        v[4].as_f64()?,
    ])
}

fn convert(
    probe: &Value,
    png: Vec<u8>,
    size: (u32, u32),
    o: &Opts,
    mut notes: Vec<String>,
) -> Result<Capture, String> {
    let vw = probe["vw"]
        .as_f64()
        .filter(|&v| v > 0.0)
        .ok_or("探针没有给出视口宽度")?;
    let vh = probe["vh"]
        .as_f64()
        .filter(|&v| v > 0.0)
        .ok_or("探针没有给出视口高度")?;
    let scale = (f64::from(size.0) / vw, f64::from(size.1) / vh);
    if (scale.0 - o.scale).abs() > 0.01 || (scale.1 - o.scale).abs() > 0.01 {
        notes.push(format!(
            "注意：截图 {}×{} px 与视口 {vw}×{vh} CSS px × DPR {} 不符，按实际比例换算坐标",
            size.0, size.1, o.scale
        ));
    }
    // Words cut by the screenshot's edge are left out: their glyphs are not
    // all in the image.
    let mut raw: Vec<(String, [u32; 4], u32)> = Vec::new();
    // How each kept word joins the previous one (probe field 6).
    let mut join: Vec<u64> = Vec::new();
    for w in probe["words"].as_array().ok_or("探针没有给出文字")? {
        let (Some(text), Some(r), Some(owner)) = (w[0].as_str(), rect_of(w), w[5].as_u64()) else {
            return Err("探针的文字记录格式不对".into());
        };
        if let Some((b, false)) = to_px(r, scale, size) {
            raw.push((text.to_string(), b, owner as u32));
            join.push(w[6].as_u64().unwrap_or(1));
        }
    }
    let words = assign_lines(raw);
    let mut by_owner: std::collections::HashMap<u32, Vec<usize>> = std::collections::HashMap::new();
    for (k, w) in words.iter().enumerate() {
        by_owner.entry(w.line.0).or_default().push(k);
    }
    let mut blocks = Vec::new();
    for (i, b) in probe["blocks"]
        .as_array()
        .ok_or("探针没有给出块目录")?
        .iter()
        .enumerate()
    {
        let (Some(tag), Some(r), Some(label), Some(mine)) =
            (b[0].as_str(), rect_of(b), b[5].as_str(), b[6].as_array())
        else {
            return Err("探针的块记录格式不对".into());
        };
        if let Some(([x0, y0, x1, y1], clipped)) = to_px(r, scale, size) {
            // Searchable text: the block's own words that are in the image,
            // in full and in document order (`blocks --find` must find what
            // the crop will show), with a space where the source had one.
            let mut idx: Vec<usize> = mine
                .iter()
                .filter_map(|v| v.as_u64())
                .filter_map(|o| by_owner.get(&(o as u32)))
                .flatten()
                .copied()
                .collect();
            idx.sort_unstable();
            // A space where the source had whitespace, and between words
            // of different elements or lines (table cells, `<br>`, list
            // items), where the source often has none; never inside a
            // token the line wrapped.
            let mut text = String::new();
            let mut prev: Option<usize> = None;
            for &k in &idx {
                let split = prev.is_some_and(|p| {
                    join[k] == 1 || (join[k] != 2 && words[p].line != words[k].line)
                });
                if split {
                    text.push(' ');
                }
                text.push_str(&words[k].text);
                prev = Some(k);
            }
            let text = if text.is_empty() && o.include_labels {
                label.to_string()
            } else {
                text
            };
            blocks.push(Block {
                id: i as u32 + 1,
                x0,
                y0,
                x1,
                y1,
                tag: tag.to_string(),
                clipped,
                text: text.to_string(),
            });
        }
    }
    // Renumber densely after dropping blocks wholly outside.
    for (i, b) in blocks.iter_mut().enumerate() {
        b.id = i as u32 + 1;
    }
    // Floating elements ride along as id 0, after the numbered blocks.
    for o in probe["overlays"].as_array().map_or(&[][..], |v| v) {
        let (Some(tag), Some(r), Some(text)) = (o[0].as_str(), rect_of(o), o[5].as_str()) else {
            return Err("探针的浮动元素记录格式不对".into());
        };
        if let Some(([x0, y0, x1, y1], clipped)) = to_px(r, scale, size) {
            blocks.push(Block {
                id: 0,
                x0,
                y0,
                x1,
                y1,
                tag: tag.to_string(),
                clipped,
                text: text.to_string(),
            });
        }
    }
    Ok(Capture {
        png,
        words,
        blocks,
        page_height: probe["sh"].as_f64().unwrap_or(0.0),
        scroll_y: probe["sy"].as_f64().unwrap_or(0.0),
        notes,
    })
}

/// Splits each block owner's words (in document order) into visual lines: a
/// word starts a new line unless it overlaps the current line vertically by
/// at least half the smaller height. The line key is `(owner, 0, n)`, so
/// text side by side in different blocks (a sidebar) never shares a line.
fn assign_lines(raw: Vec<(String, [u32; 4], u32)>) -> Vec<Word> {
    use std::collections::HashMap;
    // owner -> (line number, current line's top and bottom)
    let mut state: HashMap<u32, (u32, u32, u32)> = HashMap::new();
    let mut out = Vec::with_capacity(raw.len());
    for (text, [l, t, r, b], owner) in raw {
        let line = match state.get_mut(&owner) {
            None => {
                state.insert(owner, (0, t, b));
                0
            }
            Some((n, top, bottom)) => {
                let overlap = b.min(*bottom).saturating_sub(t.max(*top));
                let min_h = (b - t).min(*bottom - *top).max(1);
                if overlap * 2 >= min_h {
                    *top = (*top).min(t);
                    *bottom = (*bottom).max(b);
                } else {
                    *n += 1;
                    *top = t;
                    *bottom = b;
                }
                *n
            }
        };
        out.push(Word {
            text,
            left: l,
            top: t,
            right: r,
            bottom: b,
            conf: 100.0,
            line: (owner, 0, line),
        });
    }
    out
}

/// Text lines of `words` as `(y0, y1, text)`, top to bottom. Words are joined
/// with a space only where there is a visible gap, so CJK text reads as it is
/// written and `crop --start/--end` anchors match it without spaces.
pub(crate) fn lines(words: &[Word]) -> Vec<(u32, u32, String)> {
    use std::collections::BTreeMap;
    let mut groups: BTreeMap<(u32, u32, u32), Vec<&Word>> = BTreeMap::new();
    for w in words {
        groups.entry(w.line).or_default().push(w);
    }
    let mut out: Vec<(u32, u32, String)> = groups
        .into_values()
        .map(|mut ws| {
            ws.sort_by_key(|w| w.left);
            let y0 = ws.iter().map(|w| w.top).min().unwrap_or(0);
            let y1 = ws.iter().map(|w| w.bottom).max().unwrap_or(0);
            let mut text = String::new();
            let mut prev: Option<&Word> = None;
            for w in ws {
                if let Some(p) = prev {
                    let gap = w.left.saturating_sub(p.right);
                    let h = (w.bottom - w.top).max(p.bottom - p.top);
                    if gap * 100 > h * 15 {
                        text.push(' ');
                    }
                }
                text.push_str(&w.text);
                prev = Some(w);
            }
            (y0, y1, text)
        })
        .collect();
    out.sort_by_key(|l| (l.0, l.1));
    out
}

/// Sidecar format: `id x0 y0 x1 y1 tag clipped text`, tab separated.
pub(crate) fn blocks_tsv(blocks: &[Block]) -> String {
    let mut out = String::new();
    for b in blocks {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            b.id,
            b.x0,
            b.y0,
            b.x1,
            b.y1,
            b.tag.replace(['\t', '\n', '\r'], " "),
            u8::from(b.clipped),
            b.text.replace(['\t', '\n', '\r'], " ")
        ));
    }
    out
}

pub(crate) fn parse_blocks_tsv(text: &str) -> Result<Vec<Block>, String> {
    let mut out = Vec::new();
    for (i, row) in text.lines().enumerate().filter(|(_, r)| !r.is_empty()) {
        let f: Vec<&str> = row.splitn(8, '\t').collect();
        let parsed = (|| {
            let n = |k: usize| f.get(k)?.parse::<u32>().ok();
            Some(Block {
                id: n(0)?,
                x0: n(1)?,
                y0: n(2)?,
                x1: n(3)?,
                y1: n(4)?,
                tag: f.get(5)?.to_string(),
                clipped: *f.get(6)? == "1",
                text: f.get(7).map_or(String::new(), |s| s.to_string()),
            })
        })();
        out.push(parsed.ok_or_else(|| format!("第 {} 行不是块记录", i + 1))?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(text: &str, l: u32, t: u32, r: u32, b: u32, owner: u32) -> (String, [u32; 4], u32) {
        (text.to_string(), [l, t, r, b], owner)
    }

    #[test]
    fn lines_split_by_owner_and_by_height() {
        let words = assign_lines(vec![
            w("坚", 0, 0, 20, 20, 0),
            w("持", 20, 0, 40, 20, 0),
            // A sidebar word at the same height, in another block.
            w("微信", 500, 2, 540, 22, 1),
            w("立", 0, 30, 20, 50, 0),
            w("Hello", 0, 60, 50, 80, 2),
            w("world", 55, 60, 105, 80, 2),
        ]);
        let keys: Vec<_> = words.iter().map(|w| w.line).collect();
        assert_eq!(
            keys,
            [
                (0, 0, 0),
                (0, 0, 0),
                (1, 0, 0),
                (0, 0, 1),
                (2, 0, 0),
                (2, 0, 0)
            ]
        );
        let ls = lines(&words);
        assert_eq!(
            ls,
            [
                (0, 20, "坚持".to_string()),
                (2, 22, "微信".to_string()),
                (30, 50, "立".to_string()),
                (60, 80, "Hello world".to_string()),
            ]
        );
    }

    #[test]
    fn pixel_boxes_widen_and_clip() {
        assert_eq!(
            to_px([1.2, 2.5, 3.1, 4.0], (2.0, 2.0), (100, 100)),
            Some(([2, 5, 7, 8], false))
        );
        assert_eq!(
            to_px([-5.0, 10.0, 20.0, 60.0], (2.0, 2.0), (100, 100)),
            Some(([0, 20, 40, 100], true))
        );
        assert_eq!(to_px([0.0, 60.0, 10.0, 70.0], (2.0, 2.0), (100, 100)), None);
    }

    #[test]
    fn convert_drops_cut_words_and_renumbers_blocks() {
        let probe = json!({
            "vw": 50.0, "vh": 50.0, "sy": 0.0, "sh": 300.0,
            "words": [["a", 1.0, 1.0, 5.0, 5.0, 0], ["cut", 1.0, 48.0, 9.0, 55.0, 0]],
            "blocks": [["p", 0.0, -100.0, 50.0, -10.0, "", [1]], ["p", 0.0, 0.0, 50.0, 60.0, "", [0]],
                       ["img", 0.0, 20.0, 50.0, 40.0, "logo", []]],
        });
        let o = Opts {
            url: "https://example.com/",
            width: 50,
            height: 50,
            scale: 2.0,
            skip: 0,
            chrome_args: &[],
            include_labels: true,
        };
        let c = convert(&probe, vec![], (100, 100), &o, vec![]).unwrap();
        assert_eq!(c.words.len(), 1);
        assert_eq!((c.words[0].left, c.words[0].bottom), (2, 10));
        assert_eq!(c.blocks.len(), 2);
        assert_eq!(c.blocks[0].id, 1);
        assert!(c.blocks[0].clipped);
        // Text is the block's own words in the image (not "cut"), in full;
        // a block without words falls back to its label.
        assert_eq!(c.blocks[0].text, "a");
        assert_eq!((c.blocks[1].id, c.blocks[1].text.as_str()), (2, "logo"));
        assert_eq!(parse_blocks_tsv(&blocks_tsv(&c.blocks)).unwrap(), c.blocks);
    }
}
