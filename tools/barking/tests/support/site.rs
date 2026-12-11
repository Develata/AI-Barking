use std::io::{self, BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub const PAGES: [(&str, &[u8]); 3] = [
    ("article.html", include_bytes!("../fixtures/article.html")),
    (
        "visibility.html",
        include_bytes!("../fixtures/visibility.html"),
    ),
    (
        "unavailable.html",
        include_bytes!("../fixtures/unavailable.html"),
    ),
];

pub struct Site {
    address: SocketAddr,
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Site {
    pub fn start() -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let address = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let done = Arc::clone(&stop);
        let handle = thread::spawn(move || {
            thread::scope(|scope| {
                for connection in listener.incoming() {
                    let stream = connection.unwrap();
                    if done.load(Ordering::Acquire) {
                        break;
                    }
                    // Chrome may open a speculative connection without sending a request.
                    scope.spawn(move || {
                        let _ = serve(stream);
                    });
                }
            });
        });
        Self {
            address,
            stop,
            handle: Some(handle),
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://{}/{path}", self.address)
    }
}

impl Drop for Site {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        let _ = TcpStream::connect(self.address);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

fn serve(mut stream: TcpStream) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut reader = BufReader::new(&stream);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    for header in reader.lines() {
        if header?.is_empty() {
            break;
        }
    }
    let path = request
        .split_ascii_whitespace()
        .nth(1)
        .unwrap_or("")
        .trim_start_matches('/');
    let path = path.split('?').next().unwrap();
    let (status, body) = match PAGES.iter().find(|(name, _)| *name == path) {
        Some(("unavailable.html", body)) => ("403 Forbidden", *body),
        Some((_, body)) => ("200 OK", *body),
        None => ("404 Not Found", &b"Missing fixture"[..]),
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)
}
