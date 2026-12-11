//! A minimal Chrome DevTools Protocol client, enough for `barking shot page`
//! to load a page once and take both its pixels and its text geometry from
//! that one load.
//!
//! Chrome is started headless with `--remote-debugging-port=0` in a throwaway
//! profile; it picks a free port and writes it to `DevToolsActivePort` in
//! that profile. We connect to the browser endpoint over a plain WebSocket on
//! 127.0.0.1 (no TLS, no proxy) and attach to the page target in flattened
//! session mode. The WebSocket client is written here, about a hundred lines,
//! so the engine gains no dependency (Radar builds it with `--frozen`).
//!
//! Limits, accepted: while a capture runs, any local process could connect to
//! that port (the profile is empty and discarded afterwards); the server's
//! `Sec-WebSocket-Accept` is not verified, since the peer is the Chrome child
//! we just started.

use std::collections::VecDeque;
use std::fs;
use std::io::{self, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// Upper bound on one incoming message (a full-page screenshot arrives as one
/// base64 string).
const MAX_MESSAGE: usize = 768 << 20;

// ---------------------------------------------------------------------------
// WebSocket (RFC 6455), client side, text frames only

struct Ws {
    reader: BufReader<TcpStream>,
    writer: TcpStream,
    /// No read or write may run past this, however slowly bytes trickle in.
    deadline: Instant,
}

fn timeout_kind(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
    )
}

fn remaining(until: Instant) -> Result<Duration, String> {
    let left = until.saturating_duration_since(Instant::now());
    if left.is_zero() {
        Err("等待 Chrome 超时".into())
    } else {
        Ok(left)
    }
}

impl Ws {
    fn connect(port: u16, path: &str, until: Instant) -> Result<Ws, String> {
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
        let stream = TcpStream::connect_timeout(&addr, remaining(until)?)
            .map_err(|e| format!("连不上 Chrome 调试端口 {port}：{e}"))?;
        let _ = stream.set_nodelay(true);
        let writer = stream.try_clone().map_err(|e| e.to_string())?;
        let mut ws = Ws {
            reader: BufReader::new(stream),
            writer,
            deadline: until,
        };
        // A fresh 16-byte nonce per connection, as RFC 6455 asks.
        let nonce: Vec<u8> = (0..4).flat_map(|_| random4()).collect();
        let req = format!(
            "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {}\r\nSec-WebSocket-Version: 13\r\n\r\n",
            base64_encode(&nonce)
        );
        ws.write(req.as_bytes())
            .map_err(|e| format!("WebSocket 握手：{e}"))?;
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            if head.len() > 16 << 10 {
                return Err("WebSocket 握手：响应头过长".into());
            }
            let mut b = [0u8; 1];
            ws.read(&mut b, until)
                .map_err(|e| format!("WebSocket 握手：{e}"))?;
            head.push(b[0]);
        }
        let status = String::from_utf8_lossy(&head);
        let first = status.lines().next().unwrap_or_default();
        if first.split_whitespace().nth(1) != Some("101") {
            return Err(format!("WebSocket 握手被拒：{first}"));
        }
        Ok(ws)
    }

    fn set_timeout(&self, until: Instant) -> Result<(), String> {
        self.reader
            .get_ref()
            .set_read_timeout(Some(remaining(until)?))
            .map_err(|e| e.to_string())
    }

    fn send_frame(&mut self, opcode: u8, payload: &[u8]) -> Result<(), String> {
        let mut f = Vec::with_capacity(payload.len() + 14);
        f.push(0x80 | opcode);
        let n = payload.len();
        if n < 126 {
            f.push(0x80 | n as u8);
        } else if n <= 0xFFFF {
            f.push(0x80 | 126);
            f.extend_from_slice(&(n as u16).to_be_bytes());
        } else {
            f.push(0x80 | 127);
            f.extend_from_slice(&(n as u64).to_be_bytes());
        }
        let key = random4();
        f.extend_from_slice(&key);
        f.extend(payload.iter().enumerate().map(|(i, b)| b ^ key[i % 4]));
        self.write(&f)
            .map_err(|e| format!("向 Chrome 发送失败：{e}"))
    }

    /// `write_all` with the deadline re-applied before every write call.
    fn write(&mut self, mut buf: &[u8]) -> Result<(), String> {
        while !buf.is_empty() {
            self.writer
                .set_write_timeout(Some(remaining(self.deadline)?))
                .map_err(|e| e.to_string())?;
            match self.writer.write(buf) {
                Ok(0) => return Err("连接已断开".into()),
                Ok(n) => buf = &buf[n..],
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) if timeout_kind(&e) => return Err("等待 Chrome 超时".into()),
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(())
    }

    fn send_text(&mut self, text: &str) -> Result<(), String> {
        self.send_frame(0x1, text.as_bytes())
    }

    /// The next text message. `Ok(None)` when `wait_until` passes before the
    /// first byte of a message arrives; once a message has begun, the whole of
    /// it must arrive before `hard_until`.
    fn recv(&mut self, wait_until: Instant, hard_until: Instant) -> Result<Option<String>, String> {
        let hard_until = hard_until.min(self.deadline);
        let mut msg: Vec<u8> = Vec::new();
        // A data message split into frames: text, then continuations.
        let mut in_message = false;
        let mut started = false;
        loop {
            let mut h = [0u8; 2];
            if started {
                self.read(&mut h, hard_until)?;
            } else {
                // Waiting for a message to begin is allowed to time out; the
                // timeout is set again before every read call.
                loop {
                    let wait = wait_until.min(hard_until);
                    // Past the wait, no new message is begun, even if
                    // control frames keep arriving.
                    if remaining(wait).is_err() {
                        if Instant::now() >= hard_until {
                            return Err("等待 Chrome 超时".into());
                        }
                        return Ok(None);
                    }
                    if self
                        .reader
                        .get_ref()
                        .set_read_timeout(Some(remaining(wait).unwrap_or(Duration::from_millis(1))))
                        .is_err()
                    {
                        return Err("无法设置读取超时".into());
                    }
                    match self.reader.read(&mut h[..1]) {
                        Ok(0) => return Err("Chrome 断开了调试连接".into()),
                        Ok(_) => break,
                        Err(e)
                            if e.kind() == io::ErrorKind::Interrupted
                                && remaining(wait).is_ok() => {}
                        Err(e) if timeout_kind(&e) || e.kind() == io::ErrorKind::Interrupted => {
                            if Instant::now() >= hard_until {
                                return Err("等待 Chrome 超时".into());
                            }
                            return Ok(None);
                        }
                        Err(e) => return Err(format!("读取 Chrome 消息失败：{e}")),
                    }
                }
                started = true;
                self.read(&mut h[1..], hard_until)?;
            }
            if h[0] & 0x70 != 0 {
                return Err("Chrome 的帧带了未协商的扩展位（协议错误）".into());
            }
            let fin = h[0] & 0x80 != 0;
            let opcode = h[0] & 0x0F;
            if h[1] & 0x80 != 0 {
                return Err("Chrome 发来带掩码的帧（协议错误）".into());
            }
            let len = match h[1] & 0x7F {
                126 => {
                    let mut b = [0u8; 2];
                    self.read(&mut b, hard_until)?;
                    u64::from(u16::from_be_bytes(b))
                }
                127 => {
                    let mut b = [0u8; 8];
                    self.read(&mut b, hard_until)?;
                    u64::from_be_bytes(b)
                }
                n => u64::from(n),
            };
            let len = usize::try_from(len)
                .ok()
                .filter(|&n| n <= MAX_MESSAGE)
                .ok_or("Chrome 的消息过大")?;
            if opcode >= 0x8 && (!fin || len > 125) {
                return Err("Chrome 发来分片或过长的控制帧（协议错误）".into());
            }
            let mut payload = vec![0u8; len];
            self.read(&mut payload, hard_until)?;
            match opcode {
                0x0 | 0x1 => {
                    if (opcode == 0x1) == in_message {
                        return Err("Chrome 的消息分片顺序不对（协议错误）".into());
                    }
                    in_message = !fin;
                    if msg.len() + payload.len() > MAX_MESSAGE {
                        return Err("Chrome 的消息过大".into());
                    }
                    msg.extend_from_slice(&payload);
                    if fin {
                        return String::from_utf8(msg)
                            .map(Some)
                            .map_err(|_| "Chrome 的消息不是 UTF-8".into());
                    }
                }
                0x8 => return Err("Chrome 关闭了调试连接".into()),
                0x9 => self.send_frame(0xA, &payload)?,
                0xA => {}
                other => return Err(format!("Chrome 发来不支持的帧类型 {other}")),
            }
            // A ping or pong between messages: the next message has not begun.
            if !in_message && msg.is_empty() {
                started = false;
            }
        }
    }

    /// `read_exact` with the deadline re-applied before every read call, so
    /// a slow trickle of bytes cannot stretch it.
    fn read(&mut self, buf: &mut [u8], until: Instant) -> Result<(), String> {
        let mut filled = 0;
        while filled < buf.len() {
            self.set_timeout(until)?;
            match self.reader.read(&mut buf[filled..]) {
                Ok(0) => return Err("Chrome 断开了调试连接".into()),
                Ok(n) => filled += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) if timeout_kind(&e) => return Err("等待 Chrome 超时".into()),
                Err(e) => return Err(format!("读取 Chrome 消息失败：{e}")),
            }
        }
        Ok(())
    }
}

/// Four bytes from the standard library's per-process random hash keys (no
/// dependency): unpredictable enough for WebSocket masks and nonces.
fn random4() -> [u8; 4] {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    h.write_u128(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos()),
    );
    (h.finish() as u32).to_le_bytes()
}

fn base64_encode(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for k in 0..4 {
            if k <= c.len() {
                out.push(char::from(A[(n >> (18 - 6 * k)) as usize & 63]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Base64 (standard alphabet), decoding only

pub(crate) fn base64_decode(s: &str) -> Result<Vec<u8>, String> {
    fn val(c: u8) -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    }
    let bytes = s.as_bytes();
    let body = bytes
        .strip_suffix(b"==")
        .or_else(|| bytes.strip_suffix(b"="))
        .unwrap_or(bytes);
    if !bytes.len().is_multiple_of(4) || body.len() % 4 == 1 {
        return Err("base64 长度不对".into());
    }
    let mut out = Vec::with_capacity(body.len() / 4 * 3 + 2);
    for chunk in body.chunks(4) {
        let mut acc = 0u32;
        for &c in chunk {
            acc = (acc << 6) | val(c).ok_or("base64 含非法字符")?;
        }
        match chunk.len() {
            4 => out.extend_from_slice(&[(acc >> 16) as u8, (acc >> 8) as u8, acc as u8]),
            3 => {
                acc <<= 6;
                out.extend_from_slice(&[(acc >> 16) as u8, (acc >> 8) as u8]);
            }
            2 => {
                acc <<= 12;
                out.push((acc >> 16) as u8);
            }
            _ => unreachable!("length checked above"),
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Chrome with a DevTools session on one page

pub(crate) struct Page {
    child: Child,
    profile: PathBuf,
    ws: Ws,
    session: String,
    next_id: u64,
    events: VecDeque<Value>,
    /// Current operation deadline, shared with the socket.
    deadline: Instant,
}

impl Drop for Page {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.profile);
    }
}

/// Starts headless Chrome on `about:blank` with a `w`×`h` CSS px window and
/// attaches to its page. `extra` are the caller's checked `--chrome-arg`s;
/// Chrome's stderr goes to `log`.
pub(crate) fn launch(
    chrome: &Path,
    profile: &Path,
    extra: &[String],
    (w, h): (u32, u32),
    log: &Path,
    deadline: Instant,
) -> Result<Page, String> {
    let _ = fs::remove_dir_all(profile);
    fs::create_dir_all(profile).map_err(|e| format!("{}: {e}", profile.display()))?;
    // From here on every early return removes the profile (and, once it is
    // spawned, kills Chrome).
    let mut guard = Guard {
        child: None,
        profile: Some(profile.to_path_buf()),
    };
    let log_file = fs::File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
    let mut args = vec![
        "--headless=new".to_string(),
        format!("--user-data-dir={}", profile.display()),
        "--disable-gpu".to_string(),
        "--hide-scrollbars".to_string(),
        "--lang=en-US".to_string(),
        "--remote-debugging-port=0".to_string(),
        format!("--window-size={w},{h}"),
    ];
    args.extend(extra.iter().cloned());
    args.push("about:blank".to_string());
    guard.child = Some(
        Command::new(chrome)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(log_file))
            .spawn()
            .map_err(|e| format!("无法运行 {}: {e}", chrome.display()))?,
    );
    let port_file = profile.join("DevToolsActivePort");
    let start_by = deadline.min(Instant::now() + Duration::from_secs(60));
    let (port, path) = loop {
        if let Ok(text) = fs::read_to_string(&port_file) {
            let mut rows = text.lines();
            if let (Some(p), Some(path)) = (rows.next(), rows.next())
                && let Ok(port) = p.trim().parse::<u16>()
                && path.starts_with('/')
            {
                break (port, path.trim().to_string());
            }
        }
        if let Some(c) = guard.child.as_mut()
            && let Ok(Some(status)) = c.try_wait()
        {
            return Err(format!(
                "Chrome 启动后退出（{status}），日志 {}：{}",
                log.display(),
                tail(log)
            ));
        }
        if Instant::now() >= start_by {
            return Err(format!("Chrome 没有打开调试端口（日志 {}）", log.display()));
        }
        thread::sleep(Duration::from_millis(100));
    };
    let ws = Ws::connect(port, &path, deadline)?;
    let mut page = Page {
        child: guard.child.take().ok_or("Chrome 进程丢失")?,
        profile: guard.profile.take().unwrap_or_default(),
        ws,
        session: String::new(),
        next_id: 0,
        events: VecDeque::new(),
        deadline,
    };
    drop(guard);
    let targets = page.call_browser("Target.getTargets", json!({}))?;
    let target = targets["targetInfos"]
        .as_array()
        .and_then(|ts| {
            ts.iter()
                .find(|t| t["type"] == "page" && t["url"] == "about:blank")
        })
        .and_then(|t| t["targetId"].as_str())
        .map(str::to_string);
    let target = match target {
        Some(t) => t,
        None => {
            page.call_browser("Target.createTarget", json!({"url": "about:blank"}))?["targetId"]
                .as_str()
                .ok_or("Chrome 没有给出页面")?
                .to_string()
        }
    };
    let attached = page.call_browser(
        "Target.attachToTarget",
        json!({"targetId": target, "flatten": true}),
    )?;
    page.session = attached["sessionId"]
        .as_str()
        .ok_or("Chrome 没有给出会话")?
        .to_string();
    Ok(page)
}

/// Kills Chrome and removes the profile if `launch` fails before `Page`
/// takes them over.
struct Guard {
    child: Option<Child>,
    profile: Option<PathBuf>,
}

impl Drop for Guard {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        if let Some(p) = self.profile.take() {
            let _ = fs::remove_dir_all(p);
        }
    }
}

fn tail(log: &Path) -> String {
    let text = fs::read_to_string(log).unwrap_or_default();
    let lines: Vec<&str> = text.lines().rev().take(5).collect();
    lines.into_iter().rev().collect::<Vec<_>>().join(" / ")
}

impl Page {
    fn send(&mut self, method: &str, params: Value, session: bool) -> Result<u64, String> {
        self.next_id += 1;
        let id = self.next_id;
        let mut msg = json!({"id": id, "method": method, "params": params});
        if session {
            msg["sessionId"] = json!(self.session);
        }
        self.ws.send_text(&msg.to_string())?;
        Ok(id)
    }

    fn reply(&mut self, id: u64, method: &str) -> Result<Value, String> {
        loop {
            let Some(text) = self.ws.recv(self.deadline, self.deadline)? else {
                return Err(format!("{method}：等待 Chrome 超时"));
            };
            let v: Value =
                serde_json::from_str(&text).map_err(|e| format!("Chrome 的消息不是 JSON：{e}"))?;
            if v["id"].as_u64() == Some(id) {
                if let Some(e) = v.get("error") {
                    return Err(format!(
                        "{method} 失败：{}",
                        e["message"].as_str().unwrap_or("未知错误")
                    ));
                }
                return Ok(v["result"].clone());
            }
            if v["method"] == "Page.lifecycleEvent" && v["params"]["name"] == "load" {
                self.events.push_back(v);
            }
        }
    }

    fn call_browser(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.send(method, params, false)?;
        self.reply(id, method)
    }

    pub(crate) fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.send(method, params, true)?;
        self.reply(id, method)
    }

    // A prior document or child frame in a reused tab can fire load after a new navigation.
    fn wait_load(&mut self, nav: &Value, until: Instant) -> Result<bool, String> {
        let loaded = |v: &Value| {
            v["method"] == "Page.lifecycleEvent"
                && v["sessionId"] == self.session
                && v["params"]["name"] == "load"
                && v["params"]["loaderId"] == nav["loaderId"]
                && v["params"]["frameId"] == nav["frameId"]
        };
        if self.events.iter().any(loaded) {
            return Ok(true);
        }
        loop {
            if Instant::now() >= until.min(self.deadline) {
                return Ok(false);
            }
            match self.ws.recv(until, self.deadline)? {
                None => return Ok(false),
                Some(text) => {
                    let v: Value = serde_json::from_str(&text)
                        .map_err(|e| format!("Chrome 的消息不是 JSON：{e}"))?;
                    if loaded(&v) {
                        return Ok(true);
                    }
                }
            }
        }
    }

    /// Evaluates `expr` (awaiting a promise) and returns its JSON value.
    pub(crate) fn eval(&mut self, expr: &str) -> Result<Value, String> {
        let r = self.call(
            "Runtime.evaluate",
            json!({"expression": expr, "returnByValue": true, "awaitPromise": true}),
        )?;
        if let Some(ex) = r.get("exceptionDetails") {
            let msg = ex["exception"]["description"]
                .as_str()
                .or_else(|| ex["text"].as_str())
                .unwrap_or("未知异常");
            return Err(format!(
                "页面脚本出错：{}",
                msg.lines().next().unwrap_or(msg)
            ));
        }
        Ok(r["result"]["value"].clone())
    }

    pub(crate) fn deadline(&self) -> Instant {
        self.deadline
    }

    pub(crate) fn set_deadline(&mut self, deadline: Instant) {
        self.deadline = deadline;
        self.ws.deadline = deadline;
    }

    pub(crate) fn viewport(&mut self, width: u32, height: u32, scale: f64) -> Result<(), String> {
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width": width, "height": height, "deviceScaleFactor": scale, "mobile": false}),
        )?;
        Ok(())
    }

    /// Some evidence sites never finish loading. The caller decides whether
    /// a partial load is acceptable for the kind of screenshot being made.
    pub(crate) fn navigate(&mut self, url: &str) -> Result<bool, String> {
        self.call("Page.enable", json!({}))?;
        self.call("Page.setLifecycleEventsEnabled", json!({"enabled": true}))?;
        self.events.clear();
        let nav = self.call("Page.navigate", json!({"url": url}))?;
        if let Some(e) = nav["errorText"].as_str().filter(|e| !e.is_empty()) {
            return Err(format!("页面打不开：{e}"));
        }
        if nav["isDownload"] == true {
            return Ok(false);
        }
        // Same-document navigation has no new loader or load event.
        if nav["loaderId"].is_null() {
            return Ok(true);
        }
        self.wait_load(&nav, Instant::now() + Duration::from_secs(30))
    }

    /// Keep the base64 payload until the caller has verified its page is stable.
    pub(crate) fn screenshot_data(&mut self) -> Result<String, String> {
        let mut frame = self.call(
            "Page.captureScreenshot",
            json!({"format": "png", "fromSurface": true}),
        )?;
        match frame.get_mut("data").map(Value::take) {
            Some(Value::String(data)) => Ok(data),
            _ => Err("Chrome 没有返回截图".into()),
        }
    }

    /// Asks Chrome to quit; `Drop` kills it if it does not.
    pub(crate) fn close(mut self) {
        let _ = self.send("Browser.close", json!({}), false);
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            if let Ok(Some(_)) = self.child.try_wait() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn base64_round_trips_known_values() {
        assert_eq!(base64_decode("").unwrap(), b"");
        assert_eq!(base64_decode("Zg==").unwrap(), b"f");
        assert_eq!(base64_decode("Zm8=").unwrap(), b"fo");
        assert_eq!(base64_decode("Zm9v").unwrap(), b"foo");
        assert_eq!(base64_decode("Zm9vYmFy").unwrap(), b"foobar");
        assert_eq!(base64_decode("+/8=").unwrap(), [0xFB, 0xFF]);
        assert!(base64_decode("Zm9").is_err());
        assert!(base64_decode("Zm9*").is_err());
        for v in [&b""[..], b"f", b"fo", b"foo", b"foobar", &[0xFB, 0xFF]] {
            assert_eq!(base64_decode(&base64_encode(v)).unwrap(), v);
        }
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_ne!(random4(), random4());
    }

    /// A fake server: answers the handshake, then sends a fragmented text
    /// message with a ping in between and a 64-bit-length frame, and checks
    /// the client's masked frame.
    #[test]
    fn websocket_client_handles_fragments_pings_and_long_frames() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let big = "x".repeat(70_000);
        let big2 = big.clone();
        let server = thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut head = Vec::new();
            let mut b = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                s.read_exact(&mut b).unwrap();
                head.push(b[0]);
            }
            assert!(String::from_utf8_lossy(&head).starts_with("GET /devtools/x HTTP/1.1"));
            s.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\r\n")
                .unwrap();
            // Client frame: masked text "hi".
            let mut h = [0u8; 2];
            s.read_exact(&mut h).unwrap();
            assert_eq!(h[0], 0x81);
            assert_eq!(h[1], 0x80 | 2);
            let mut key = [0u8; 4];
            s.read_exact(&mut key).unwrap();
            let mut p = [0u8; 2];
            s.read_exact(&mut p).unwrap();
            let text: Vec<u8> = p.iter().enumerate().map(|(i, c)| c ^ key[i % 4]).collect();
            assert_eq!(text, b"hi");
            // "he" (not final), ping, "llo" (final continuation).
            s.write_all(&[0x01, 2, b'h', b'e']).unwrap();
            s.write_all(&[0x89, 1, b'p']).unwrap();
            s.write_all(&[0x80, 3, b'l', b'l', b'o']).unwrap();
            // The client must answer the ping with a masked pong.
            let mut h = [0u8; 2];
            s.read_exact(&mut h).unwrap();
            assert_eq!(h, [0x8A, 0x80 | 1]);
            let mut rest = [0u8; 5];
            s.read_exact(&mut rest).unwrap();
            // A 64-bit-length frame.
            let mut f = vec![0x81, 127];
            f.extend_from_slice(&(big2.len() as u64).to_be_bytes());
            f.extend_from_slice(big2.as_bytes());
            s.write_all(&f).unwrap();
            thread::sleep(Duration::from_millis(300));
        });
        let until = Instant::now() + Duration::from_secs(10);
        let mut ws = Ws::connect(port, "/devtools/x", until).unwrap();
        ws.send_text("hi").unwrap();
        assert_eq!(ws.recv(until, until).unwrap().as_deref(), Some("hello"));
        assert_eq!(ws.recv(until, until).unwrap(), Some(big));
        // Nothing more: a short wait times out without an error.
        let soon = Instant::now() + Duration::from_millis(100);
        assert_eq!(ws.recv(soon, until).unwrap(), None);
        server.join().unwrap();
    }

    #[test]
    fn a_refused_handshake_is_an_error() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut buf = [0u8; 512];
            let _ = s.read(&mut buf);
            s.write_all(b"HTTP/1.1 403 Forbidden\r\n\r\n").unwrap();
        });
        let until = Instant::now() + Duration::from_secs(5);
        let err = Ws::connect(port, "/x", until).err().unwrap();
        assert!(err.contains("403"), "{err}");
        server.join().unwrap();
    }
}
