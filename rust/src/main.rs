mod chunk;
mod diagram;
mod doc;
mod files;
mod highlight;
mod html;
mod literal;
mod page;
mod render;
mod server;

use files::Target;
use std::io::Write;
use std::process::{Command, ExitCode, Stdio};

const HELP: &str = "\
Preview local .mdx and .md files and folders.

Usage:
  mdxview [file-or-folder ...] [options]
  mdxview --html <file>

Options:
  -p, --port <number>   Port to listen on (default: 4173, or the next free one)
  -H, --host <host>     Address to listen on (default: 127.0.0.1)
      --mdx-only        In a folder, list only .mdx files
      --shallow         In a folder, leave out its subfolders
      --root <folder>   Folder that links and images may reach
      --no-open         Don't open the browser
      --html            Write one file as a finished page to standard output
  -v, --version         Show the version
  -h, --help            Show this help";

struct Options {
    targets: Vec<String>,
    port: u16,
    host: String,
    root: Option<String>,
    mdx_only: bool,
    shallow: bool,
    open: bool,
    html: bool,
}

fn options() -> Result<Option<Options>, String> {
    let mut o = Options { targets: Vec::new(), port: 4173, host: "127.0.0.1".into(), root: None, mdx_only: false, shallow: false, open: true, html: false };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name.to_string(), Some(value.to_string())),
            _ => (arg.clone(), None),
        };
        let mut value = || inline.clone().or_else(|| args.next()).ok_or_else(|| format!("{name} needs a value"));
        match name.as_str() {
            "-p" | "--port" => {
                let port = value()?;
                o.port = port.parse().ok().filter(|p| *p > 0).ok_or_else(|| format!("invalid port \"{port}\""))?;
            }
            "-H" | "--host" => o.host = value()?,
            "--root" => o.root = Some(value()?),
            "--mdx-only" => o.mdx_only = true,
            "--shallow" => o.shallow = true,
            "--no-open" => o.open = false,
            "--html" => o.html = true,
            "-h" | "--help" => {
                println!("mdxview v{}\n{HELP}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "-v" | "--version" => {
                println!("{}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "--" => o.targets.extend(args.by_ref()),
            _ if arg.starts_with('-') && arg.len() > 1 => return Err(format!("unknown option {arg}")),
            _ => o.targets.push(arg),
        }
    }
    Ok(Some(o))
}

fn main() -> ExitCode {
    match options().and_then(|o| o.map_or(Ok(()), run)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("mdxview: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(o: Options) -> Result<(), String> {
    let target = Target::find(&o.targets, o.root.as_deref(), o.mdx_only, o.shallow)?;
    if o.html {
        return write_html(&target);
    }
    let listener = server::listen(&o.host, o.port)?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let shown_host = if o.host == "0.0.0.0" || o.host == "::" { "localhost" } else { &o.host };
    let server = server::Server::new(target, &o.host);
    let query = server.first().map(|f| format!("?file={}", html::encode_uri(&f))).unwrap_or_default();
    let url = format!("http://{}:{port}/{query}", if shown_host.contains(':') { format!("[{shown_host}]") } else { shown_host.to_string() });

    let target = server.target();
    let mode = match (&target.dir, target.files.len()) {
        (Some(dir), _) => format!("folder {}{}{}", dir.display(), if o.mdx_only { ", .mdx only" } else { "" }, if o.shallow { ", no subfolders" } else { "" }),
        (None, 1) => target.files[0].clone(),
        (None, n) => format!("{n} files"),
    };
    println!("\n  mdxview v{}\n  URL:     {url}\n  Showing: {mode}\n  Links:   {}\n  Press Ctrl+C to stop.\n", env!("CARGO_PKG_VERSION"), target.root.display());
    let _ = std::io::stdout().flush();
    if o.open {
        open_browser(&url);
    }
    server.run(listener);
    Ok(())
}

fn write_html(target: &Target) -> Result<(), String> {
    let [path] = target.files.as_slice() else { return Err("--html takes one file".into()) };
    let file = files::inside(&target.root, path).unwrap();
    let source = std::fs::read(&file).map(|b| String::from_utf8_lossy(&b).into_owned()).map_err(|e| format!("cannot open {path}: {e}"))?;
    let settings = files::settings();
    let page = page::Page { path: Some(path), source: Ok(source), tree: &[], single: true, settings: &settings, served: false };
    std::io::stdout().write_all(page::write(&page).as_bytes()).map_err(|e| e.to_string())
}

fn open_browser(url: &str) {
    let command = if cfg!(target_os = "macos") { "open" } else if cfg!(windows) { "explorer" } else { "xdg-open" };
    let child = Command::new(command).arg(url).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    if let Ok(mut child) = child {
        std::thread::spawn(move || child.wait());
    }
}
