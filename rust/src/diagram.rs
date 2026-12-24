//! Draws Mermaid diagrams with a short-lived Node process and keeps the
//! results on disk, so a diagram costs memory only when its source changes.

use crate::html::escape;
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::Duration;

const HELPER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/mermaid-helper.cjs"));
const TIMEOUT: Duration = Duration::from_secs(20);
/// Drawings kept on disk. The oldest go first.
const KEEP: usize = 2000;

pub fn cache_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("MDXVIEW_CACHE_DIR") {
        return Some(dir.into());
    }
    let home = PathBuf::from(std::env::var_os("HOME")?);
    Some(match std::env::var_os("XDG_CACHE_HOME") {
        Some(dir) => PathBuf::from(dir).join("mdxview"),
        None if cfg!(target_os = "macos") => home.join("Library/Caches/mdxview"),
        None => home.join(".cache/mdxview"),
    })
}

/// 128-bit FNV-1a: stable between versions, and wide enough that two sources
/// never share a name.
pub fn hash(parts: &[&[u8]]) -> u128 {
    parts.iter().flat_map(|p| p.iter()).fold(0x6c62272e07bb014262b821756295c58d, |h, b| {
        (h ^ u128::from(*b)).wrapping_mul(0x0000000001000000000000000000013B)
    })
}

/// Puts each drawing into the page at the place kept for it.
pub fn place(html: String, diagrams: Vec<(usize, String)>) -> String {
    if diagrams.is_empty() {
        return html;
    }
    let drawings = draw(&diagrams.iter().map(|(_, code)| code.as_str()).collect::<Vec<_>>());
    let extra: usize = drawings.iter().map(|d| d.as_ref().map_or(200, String::len)).sum();
    let mut out = String::with_capacity(html.len() + extra);
    let mut from = 0;
    for ((at, _), drawing) in diagrams.iter().zip(drawings) {
        out.push_str(&html[from..*at]);
        match drawing {
            Ok(svg) => out.push_str(&svg),
            Err(message) => out.push_str(&format!("<div class=\"mv-diagram-error\"><strong>Diagram render error:</strong> {}</div>", escape(&message))),
        }
        from = *at;
    }
    out.push_str(&html[from..]);
    out
}

fn draw(codes: &[&str]) -> Vec<Result<String, String>> {
    let dir = cache_dir();
    let version = hash(&[HELPER]) as u32;
    let names: Vec<String> = codes.iter().map(|c| format!("{version:08x}-{:032x}", hash(&[c.as_bytes()]))).collect();
    let file = |name: &str| dir.as_ref().map(|d| d.join(format!("{name}.svg")));
    let mut out: Vec<Result<String, String>> = names
        .iter()
        .map(|name| file(name).and_then(|f| fs::read_to_string(f).ok()).ok_or_else(|| "not drawn".to_string()))
        .collect();

    let missing: Vec<usize> = (0..codes.len()).filter(|i| out[*i].is_err()).collect();
    if missing.is_empty() {
        return out;
    }
    let request: Vec<Value> = missing.iter().map(|i| json!({ "id": &names[*i][9..21], "code": codes[*i] })).collect();
    let reply = dir.as_deref().ok_or_else(|| "no folder to keep drawings in".to_string()).and_then(|d| run_helper(d, version, &Value::from(request).to_string()));
    for (n, i) in missing.into_iter().enumerate() {
        out[i] = match &reply {
            Err(message) => Err(message.clone()),
            Ok(drawn) => match drawn[n]["svg"].as_str() {
                Some(svg) => {
                    if let Some(path) = file(&names[i]) {
                        let _ = write_whole(&path, svg.as_bytes());
                    }
                    Ok(svg.to_string())
                }
                None => Err(drawn[n]["error"].as_str().unwrap_or("the helper gave no reason").to_string()),
            },
        };
    }
    out
}

/// Writes beside the target and renames, so no reader sees half a file.
pub fn write_whole(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let partial = path.with_extension(format!("{}-{}.tmp", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
    fs::write(&partial, bytes)?;
    fs::rename(&partial, path).inspect_err(|_| { let _ = fs::remove_file(&partial); })
}

fn run_helper(dir: &Path, version: u32, request: &str) -> Result<Value, String> {
    let script = dir.join(format!("helper-{version:08x}.cjs"));
    if fs::metadata(&script).map_or(true, |m| m.len() != HELPER.len() as u64) {
        write_whole(&script, HELPER).map_err(|e| format!("cannot write {}: {e}", script.display()))?;
        prune(dir);
    }
    let mut child = Command::new("node")
        .arg(&script)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("drawing Mermaid needs Node.js ({e})"))?;
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let request = request.to_string();
    std::thread::spawn(move || stdin.write_all(request.as_bytes()));
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reply = Vec::new();
        let _ = stdout.read_to_end(&mut reply);
        let _ = send.send(reply);
    });
    let reply = receive.recv_timeout(TIMEOUT);
    if reply.is_err() {
        let _ = child.kill();
    }
    let _ = child.wait();
    let reply = reply.map_err(|_| format!("drawing took over {} seconds", TIMEOUT.as_secs()))?;
    serde_json::from_slice(&reply).map_err(|_| "the Mermaid helper stopped without an answer".to_string())
}

/// Removes the oldest drawings, and helpers left by other versions.
fn prune(dir: &Path) {
    let current = format!("{:08x}", hash(&[HELPER]) as u32);
    let mut drawings = Vec::new();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("helper-") && name.ends_with(".cjs") && !name.contains(&current) {
            let _ = fs::remove_file(entry.path());
        } else if name.ends_with(".svg") && name.len() == 45 {
            drawings.push((entry.metadata().and_then(|m| m.modified()).ok(), entry.path()));
        }
    }
    drawings.sort();
    for (_, path) in drawings.iter().take(drawings.len().saturating_sub(KEEP)) {
        let _ = fs::remove_file(path);
    }
}

/// Draws D2 with the `d2` command, when it's installed.
pub fn d2(code: &str, dark: bool, sketch: bool) -> Result<String, String> {
    let mut command = Command::new("d2");
    command.arg(if dark { "--theme=200" } else { "--theme=1" }).arg("--pad=24");
    if sketch {
        command.arg("--sketch");
    }
    let mut child = command
        .args(["-", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("drawing D2 needs the d2 command ({e})"))?;
    let mut stdin = child.stdin.take().unwrap();
    let code = code.to_string();
    std::thread::spawn(move || stdin.write_all(code.as_bytes()));
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}
