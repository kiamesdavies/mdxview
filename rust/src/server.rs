//! A small HTTP server for one reader on this computer. It converts a document
//! when it's asked for and keeps nothing of it afterwards.

use crate::diagram;
use crate::files::{self, extension, first_doc, inside, is_doc, relative, Entry, Target};
use crate::html::decode_uri;
use crate::page::{self, Page};
use notify::{RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MAX_HEAD: u64 = 32 * 1024;
const MAX_BODY: usize = 1024 * 1024;
/// How long to gather file events before reloading. Editors save in several steps.
const SETTLE: Duration = Duration::from_millis(60);

pub struct Server {
    target: Target,
    host: String,
    tree: Mutex<Option<Arc<Vec<Entry>>>>,
    readers: Mutex<Vec<Sender<String>>>,
    watcher: Mutex<Option<RecommendedWatcher>>,
    watched: Mutex<HashSet<PathBuf>>,
}

struct Request {
    method: String,
    path: String,
    query: Vec<(String, String)>,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Request {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    fn param(&self, name: &str) -> Option<&str> {
        self.query.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }
}

struct Reply {
    status: &'static str,
    kind: &'static str,
    extra: &'static str,
    body: Vec<u8>,
}

/// Documents may come from anyone, so the page runs only our own script.
const PAGE_POLICY: &str = "Cache-Control: no-store\r\nContent-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src * data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'\r\n";
const FILE_POLICY: &str = "Cache-Control: no-store\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; img-src data:; sandbox\r\n";
const FOREVER: &str = "Cache-Control: max-age=31536000, immutable\r\n";

fn reply(status: &'static str, kind: &'static str, extra: &'static str, body: impl Into<Vec<u8>>) -> Reply {
    Reply { status, kind, extra, body: body.into() }
}

fn refuse(status: &'static str, message: &str) -> Reply {
    reply(status, "text/plain; charset=utf-8", "Cache-Control: no-store\r\n", message)
}

/// Opens the first free port at or after `port`.
pub fn listen(host: &str, port: u16) -> Result<TcpListener, String> {
    for port in port..=port.saturating_add(100) {
        match TcpListener::bind((host, port)) {
            Ok(listener) => return Ok(listener),
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {}
            Err(e) => return Err(format!("cannot listen on {host}:{port}: {e}")),
        }
    }
    Err(format!("ports {port} to {} are all in use", port.saturating_add(100)))
}

impl Server {
    pub fn new(target: Target, host: &str) -> Arc<Server> {
        Arc::new(Server {
            target,
            host: host.to_lowercase(),
            tree: Mutex::new(None),
            readers: Mutex::new(Vec::new()),
            watcher: Mutex::new(None),
            watched: Mutex::new(HashSet::new()),
        })
    }

    pub fn first(&self) -> Option<String> {
        self.target.files.first().cloned().or_else(|| first_doc(&self.tree()).map(String::from))
    }

    pub fn target(&self) -> &Target {
        &self.target
    }

    fn tree(&self) -> Arc<Vec<Entry>> {
        self.tree.lock().unwrap().get_or_insert_with(|| Arc::new(self.target.tree())).clone()
    }

    pub fn run(self: Arc<Self>, listener: TcpListener) {
        self.clone().watch_files();
        for stream in listener.incoming().flatten() {
            let server = self.clone();
            // The page is ordinary data to us: a fault in one request ends that request.
            let _ = std::thread::Builder::new().spawn(move || server.serve(stream));
        }
    }

    /* ── Live reload ───────────────────────────────────────────────────── */

    fn watch_files(self: Arc<Self>) {
        let (send, events) = channel::<PathBuf>();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            for path in event.into_iter().filter(|e| !e.kind.is_access()).flat_map(|e| e.paths) {
                if is_doc(&path.to_string_lossy(), false) {
                    let _ = send.send(path);
                }
            }
        });
        match watcher {
            Ok(watcher) => *self.watcher.lock().unwrap() = Some(watcher),
            Err(e) => return eprintln!("mdxview: live reload is off: {e}"),
        }
        match &self.target.dir {
            Some(dir) => self.watch(dir, RecursiveMode::Recursive),
            None => self.target.files.iter().filter_map(|f| inside(&self.target.root, f)).for_each(|f| self.watch_beside(&f)),
        }
        std::thread::spawn(move || self.announce(events));
    }

    fn watch(&self, dir: &Path, mode: RecursiveMode) {
        if self.watched.lock().unwrap().insert(dir.to_path_buf()) {
            if let Some(watcher) = self.watcher.lock().unwrap().as_mut() {
                if let Err(e) = watcher.watch(dir, mode) {
                    eprintln!("mdxview: cannot watch {}: {e}", dir.display());
                }
            }
        }
    }

    /// Watches the file's folder, since saving often replaces the file itself.
    fn watch_beside(&self, file: &Path) {
        if self.target.dir.as_ref().is_some_and(|dir| file.starts_with(dir)) {
            return;
        }
        if let Some(dir) = file.parent() {
            self.watch(dir, RecursiveMode::NonRecursive);
        }
    }

    fn announce(&self, events: Receiver<PathBuf>) {
        while let Ok(first) = events.recv() {
            let mut paths = HashSet::from([first]);
            while let Ok(path) = events.recv_timeout(SETTLE) {
                paths.insert(path);
            }
            let list_changed = self.target.dir.is_some() && {
                let new = Arc::new(self.target.tree());
                let mut tree = self.tree.lock().unwrap();
                let changed = tree.as_ref().is_some_and(|old| *old != new);
                *tree = Some(new);
                changed
            };
            let changed: Vec<String> = paths.iter().filter_map(|p| relative(&self.target.root, p)).collect();
            let message = json!({ "paths": changed, "list": list_changed }).to_string();
            self.readers.lock().unwrap().retain(|reader| reader.send(message.clone()).is_ok());
        }
    }

    /// Holds the connection open and sends a line for each change.
    fn stream_events(&self, mut stream: TcpStream) -> std::io::Result<()> {
        let (send, receive) = channel();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\nretry: 1000\n\n")?;
        self.readers.lock().unwrap().push(send);
        loop {
            match receive.recv_timeout(Duration::from_secs(20)) {
                Ok(message) => write!(stream, "data: {message}\n\n")?,
                Err(RecvTimeoutError::Timeout) => stream.write_all(b": still here\n\n")?,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            }
        }
    }

    /* ── Requests ──────────────────────────────────────────────────────── */

    fn serve(&self, stream: TcpStream) {
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(30)));
        let Ok(copy) = stream.try_clone() else { return };
        let Some(request) = read_request(copy) else { return };
        let answer = if !self.is_ours(&request) {
            refuse("403 Forbidden", "This address isn't served here.")
        } else if request.path == "/__mdxview/events" && request.method == "GET" {
            let _ = self.stream_events(stream);
            return;
        } else {
            self.answer(&request)
        };
        let _ = send(stream, answer, request.method == "HEAD");
    }

    /// Refuses other sites: one that points its own name at this computer, or
    /// one that sends a form here from its page.
    fn is_ours(&self, request: &Request) -> bool {
        let Some(host) = request.header("host") else { return false };
        let name = host.rsplit_once(':').filter(|(_, port)| port.bytes().all(|b| b.is_ascii_digit())).map_or(host, |(name, _)| name);
        let name = name.trim_matches(['[', ']']).to_lowercase();
        let known = name == "localhost" || name == self.host || match name.parse::<IpAddr>() {
            Ok(ip) => ip.is_loopback() || self.host == "0.0.0.0" || self.host == "::",
            Err(_) => false,
        };
        known && request.header("origin").is_none_or(|origin| origin.split_once("://").is_some_and(|(_, from)| from == host))
    }

    fn answer(&self, request: &Request) -> Reply {
        match (request.method.as_str(), request.path.as_str()) {
            ("GET" | "HEAD", "/") => self.page(request),
            ("GET", "/__mdxview/page.css") => reply("200 OK", "text/css; charset=utf-8", FOREVER, page::CSS.concat()),
            ("GET", "/__mdxview/page.js") => reply("200 OK", "text/javascript; charset=utf-8", FOREVER, page::JS),
            ("GET", "/__mdxview/raw") => self.file(request, |_| "text/plain; charset=utf-8"),
            ("GET", "/__mdxview/asset") => self.file(request, image_kind),
            ("POST", "/__mdxview/settings") => with_json(request, |change| match files::save_settings(&change) {
                Ok(()) => reply("204 No Content", "text/plain", "", ""),
                Err(e) => refuse("500 Internal Server Error", &e.to_string()),
            }),
            ("POST", "/__mdxview/d2") => with_json(request, |ask| {
                match diagram::d2(ask["code"].as_str().unwrap_or(""), ask["theme"] == "dark", ask["sketch"] == true) {
                    Ok(svg) => reply("200 OK", "image/svg+xml; charset=utf-8", "Cache-Control: no-store\r\n", svg),
                    Err(message) => refuse("500 Internal Server Error", &message),
                }
            }),
            _ => refuse("404 Not Found", "Not found."),
        }
    }

    fn page(&self, request: &Request) -> Reply {
        let tree = self.tree();
        let settings = files::settings();
        let asked = request.param("file").map(String::from).or_else(|| self.first());
        let source = match &asked {
            None => Err("No Markdown or MDX files here yet. This page updates when one appears.".to_string()),
            Some(path) => match inside(&self.target.root, path).filter(|_| is_doc(path, false)) {
                None => Err(format!("mdxview can't open {path}.")),
                Some(file) => {
                    self.watch_beside(&file);
                    fs::read(&file).map(|b| String::from_utf8_lossy(&b).into_owned()).map_err(|e| format!("Cannot open {path}: {e}"))
                }
            },
        };
        let status = if source.is_ok() || asked.is_none() { "200 OK" } else { "404 Not Found" };
        let page = Page { path: asked.as_deref(), source, tree: &tree, single: self.target.files.len() == 1, settings: &settings, served: true };
        reply(status, "text/html; charset=utf-8", PAGE_POLICY, page::write(&page))
    }

    fn file(&self, request: &Request, kind: fn(&str) -> &'static str) -> Reply {
        let path = request.param("path").unwrap_or("");
        let Some(file) = inside(&self.target.root, path) else { return refuse("403 Forbidden", "That path is outside the root folder.") };
        match fs::read(&file) {
            Ok(bytes) => reply("200 OK", kind(path), FILE_POLICY, bytes),
            Err(_) => refuse("404 Not Found", "File not found."),
        }
    }
}

fn with_json(request: &Request, then: impl FnOnce(Value) -> Reply) -> Reply {
    if !request.header("content-type").is_some_and(|t| t.starts_with("application/json")) {
        return refuse("415 Unsupported Media Type", "Send JSON.");
    }
    match serde_json::from_slice(&request.body) {
        Ok(value) => then(value),
        Err(e) => refuse("400 Bad Request", &e.to_string()),
    }
}

fn image_kind(path: &str) -> &'static str {
    match extension(path).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

fn read_request(stream: TcpStream) -> Option<Request> {
    let mut reader = BufReader::new(stream);
    let mut head = Vec::new();
    let mut limited = (&mut reader).take(MAX_HEAD);
    loop {
        let from = head.len();
        if limited.read_until(b'\n', &mut head).ok()? == 0 {
            return None;
        }
        if matches!(&head[from..], b"\r\n" | b"\n") {
            break;
        }
    }
    let head = String::from_utf8(head).ok()?;
    let mut lines = head.lines();
    let mut first = lines.next()?.split(' ');
    let (method, address) = (first.next()?.to_string(), first.next()?);
    let headers: Vec<_> = lines.filter_map(|l| l.split_once(':')).map(|(k, v)| (k.trim().to_lowercase(), v.trim().to_string())).collect();
    let (path, query) = address.split_once('?').unwrap_or((address, ""));
    let query = query.split('&').filter_map(|p| p.split_once('=')).map(|(k, v)| (k.to_string(), decode_uri(&v.replace('+', " ")))).collect();

    let length = headers.iter().find(|(k, _)| k == "content-length").and_then(|(_, v)| v.parse().ok()).unwrap_or(0usize);
    if length > MAX_BODY {
        return None;
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    Some(Request { method, path: path.to_string(), query, headers, body })
}

fn send(mut stream: TcpStream, reply: Reply, head_only: bool) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n{}Connection: close\r\n\r\n",
        reply.status, reply.kind, reply.body.len(), reply.extra
    )?;
    if !head_only {
        stream.write_all(&reply.body)?;
    }
    stream.flush()
}
