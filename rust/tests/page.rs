//! Runs the built program on the fixtures and checks what a reader would get.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU16, Ordering};
use std::time::Duration;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

/// A folder of its own for each test, removed afterwards.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("mdxview-test-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir.canonicalize().unwrap())
    }

    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mdxview"));
        command.env("MDXVIEW_CACHE_DIR", self.0.join("cache")).env("MDXVIEW_SETTINGS_PATH", self.0.join("settings.json"));
        command
    }

    fn html(&self, fixture: &str) -> String {
        let output = self.command().args(["--html", &format!("{FIXTURES}/{fixture}")]).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        let page = String::from_utf8(output.stdout).unwrap();
        page[page.find("<body").unwrap()..].to_string()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct Server(Child, u16);

impl Server {
    fn start(scratch: &Scratch, target: &Path) -> Server {
        static PORT: AtomicU16 = AtomicU16::new(0);
        let port = 20000 + (std::process::id() % 20000) as u16 + PORT.fetch_add(150, Ordering::Relaxed);
        let mut child = scratch.command().arg(target).args(["--no-open", "--port", &port.to_string()]).stdout(Stdio::piped()).spawn().unwrap();
        let line = BufReader::new(child.stdout.take().unwrap()).lines().map(Result::unwrap).find(|l| l.contains("http://")).unwrap();
        let port = line.split(':').next_back().unwrap().split('/').next().unwrap().parse().unwrap();
        Server(child, port)
    }

    fn open(&self, request: &str) -> TcpStream {
        let mut stream = TcpStream::connect(("127.0.0.1", self.1)).unwrap();
        stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
        stream.write_all(request.replace("HOST", &format!("127.0.0.1:{}", self.1)).as_bytes()).unwrap();
        stream
    }

    fn ask(&self, request: &str) -> String {
        let mut reply = String::new();
        self.open(request).read_to_string(&mut reply).unwrap();
        reply
    }

    fn get(&self, address: &str) -> String {
        self.ask(&format!("GET {address} HTTP/1.1\r\nHost: HOST\r\n\r\n"))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn has(page: &str, parts: &[&str]) {
    for part in parts {
        assert!(page.contains(part), "missing {part}\nin {page}");
    }
}

#[test]
fn components_and_markdown_are_rendered_when_the_file_is_mdx() {
    let page = Scratch::new("guide").html("guide.mdx");
    has(&page, &[
        "sl-aside--caution", "<span>Careful</span>", "a line<br>break, a literal and <code>code</code>",
        "sl-aside--tip", "<span>Read this first</span>",
        "sl-link-button--secondary", "time:out stays whole",
        "<a href=\"https://example.com/ref\" target=\"_blank\" rel=\"noopener noreferrer\" title=\"Title\">reference</a>",
        "<p>On <strong>Mac</strong>.</p>", "role=\"tabpanel\" hidden><p>On <em>Linux</em>.</p>",
        "<details class=\"sl-details\" open>", "<input type=\"checkbox\" checked disabled> done",
        "mv-ec-line mv-ec-line--ins", "mv-ec-line mv-ec-line--del", "<span class=\"mv-ec__title\">a.ts</span>",
        "id=\"part\"", "id=\"part-1\"", "The note.",
        "<span class=\"mv-fm-val\">one, two</span>",
    ]);
    assert!(!page.contains("A comment") && !page.contains("anything"));
}

#[test]
fn a_diagram_is_drawn_once_and_a_bad_one_says_why_when_mermaid() {
    let scratch = Scratch::new("diagram");
    let first = scratch.html("guide.mdx");
    assert_eq!(first.matches("class=\"mv-mmd\"").count(), 1);
    has(&first, &["var(--mv-e0)", "Diagram render error"]);
    assert!(!first.contains("googleapis"));

    // Drawn again only if the source changed: a marked copy on disk must come back.
    let drawing = std::fs::read_dir(scratch.0.join("cache")).unwrap().flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == "svg")).unwrap();
    std::fs::write(&drawing, "<svg class=\"mv-mmd kept\"></svg>").unwrap();
    has(&scratch.html("guide.mdx"), &["mv-mmd kept"]);
}

#[test]
fn nothing_runs_when_a_document_holds_code() {
    let page = Scratch::new("unsafe").html("unsafe.mdx");
    for part in ["alert(", "javascript:", "onclick", "onClick", "onError"] {
        assert!(!page.contains(part), "{part} in {page}");
    }
    has(&page, &["&lt;Unknown&gt; isn't one of mdxview's components (line 9)", "kept", "value={total * 2} needs JavaScript", "(line 7)", "<p>After.</p>"]);
}

#[test]
fn the_fault_is_located_and_the_rest_is_shown_when_mdx_is_broken() {
    let page = Scratch::new("broken").html("broken.mdx");
    has(&page, &["Compile error in", "Card", "Before the fault."]);
}

#[test]
fn markdown_rules_apply_when_the_file_is_md() {
    let page = Scratch::new("plain").html("plain.md");
    has(&page, &["sl-aside--caution", "<span>Warning</span>", "<p>Mind the gap.</p>", "sl-aside--note", "<p>Works in Markdown too.</p>", "indented code", "{braces} and"]);
    assert!(!page.contains("onclick"));
}

#[test]
fn links_stay_in_the_viewer_when_served() {
    let scratch = Scratch::new("links");
    let server = Server::start(&scratch, Path::new(FIXTURES));
    let file = |name: &str| format!("{}{name}", server.get("/").split("?file=").nth(1).unwrap().split("sub%2F").next().unwrap());
    let page = server.get(&format!("/?file={}", file("guide.mdx")));
    has(&page, &[
        &format!("href=\"?file={}#part\"", file("sub%2Fother.mdx")),
        "/__mdxview/raw?path=", "data-sync=\"os\"", "Content-Security-Policy", "mv-tree-file active",
    ]);
}

#[test]
fn other_sites_and_other_folders_are_refused_when_they_ask() {
    let scratch = Scratch::new("refuse");
    let server = Server::start(&scratch, &PathBuf::from(FIXTURES).join("guide.mdx"));
    let refused = |reply: String, code: &str| assert!(reply.starts_with(&format!("HTTP/1.1 {code}")), "{reply}");
    refused(server.ask("GET / HTTP/1.1\r\nHost: evil.example\r\n\r\n"), "403");
    refused(server.ask("GET / HTTP/1.1\r\n\r\n"), "403");
    refused(server.ask("POST /__mdxview/settings HTTP/1.1\r\nHost: HOST\r\nOrigin: http://evil.example\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}"), "403");
    refused(server.ask("POST /__mdxview/settings HTTP/1.1\r\nHost: HOST\r\nContent-Length: 2\r\n\r\n{}"), "415");
    refused(server.get("/__mdxview/raw?path=..%2F..%2F..%2F..%2F..%2F..%2Fetc%2Fhosts"), "403");
    refused(server.get("/?file=Cargo.toml"), "404");
    refused(server.get("/"), "200");
}

#[test]
fn a_choice_is_kept_when_saved() {
    let scratch = Scratch::new("settings");
    let server = Server::start(&scratch, &PathBuf::from(FIXTURES).join("guide.mdx"));
    for body in [r#"{"syncedTabs":{"os":"Linux"}}"#, r#"{"theme":"dark","syncedTabs":{"other":"x"}}"#] {
        server.ask(&format!("POST /__mdxview/settings HTTP/1.1\r\nHost: HOST\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len()));
    }
    has(&server.get("/"), &["data-theme=\"dark\"", "role=\"tabpanel\" hidden><p>On <strong>Mac"]);
}

#[test]
fn every_choice_is_kept_when_several_are_saved_at_once() {
    let scratch = Scratch::new("at-once");
    let server = Server::start(&scratch, &PathBuf::from(FIXTURES).join("guide.mdx"));
    std::thread::scope(|scope| {
        for n in 0..24 {
            let server = &server;
            scope.spawn(move || {
                let body = format!(r#"{{"syncedTabs":{{"key{n}":"x"}}}}"#);
                let reply = server.ask(&format!("POST /__mdxview/settings HTTP/1.1\r\nHost: HOST\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len()));
                assert!(reply.starts_with("HTTP/1.1 204"), "{reply}");
            });
        }
    });
    let saved = std::fs::read_to_string(scratch.0.join("settings.json")).unwrap();
    for n in 0..24 {
        assert!(saved.contains(&format!("\"key{n}\"")), "key{n} lost from {saved}");
    }
}

#[test]
fn the_reader_is_told_when_a_file_is_saved_by_replacing_it() {
    let scratch = Scratch::new("reload");
    let docs = scratch.0.join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::write(docs.join("a.mdx"), "# One").unwrap();
    let server = Server::start(&scratch, &docs);
    server.get("/");
    let mut events = BufReader::new(server.open("GET /__mdxview/events HTTP/1.1\r\nHost: HOST\r\n\r\n")).lines().map(|l| l.unwrap());
    events.find(|l| l.starts_with("retry")).unwrap();
    std::thread::sleep(Duration::from_millis(300)); // The system starts watching a moment after it's asked.

    let mut next = |file: &str| events.find(|l| l.starts_with("data: ") && l.contains(file)).unwrap();
    std::fs::write(docs.join("a.tmp"), "# Two").unwrap();
    std::fs::rename(docs.join("a.tmp"), docs.join("a.mdx")).unwrap();
    assert!(next("a.mdx").contains("\"list\":false"));
    has(&server.get("/"), &["Two"]);
    std::fs::write(docs.join("b.md"), "# New").unwrap();
    assert!(next("b.md").contains("\"list\":true"));
    has(&server.get("/"), &["b.md"]);
}
