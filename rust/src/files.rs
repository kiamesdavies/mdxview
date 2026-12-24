//! Finds the documents to show, and keeps the reader's settings.

use crate::diagram::write_whole;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

const IGNORED: [&str; 14] = [
    "node_modules", ".git", "target", "dist", "build", "out", ".next", ".nuxt", ".astro", ".cache", ".turbo", ".venv", "__pycache__", "coverage",
];
const MAX_DEPTH: usize = 6;
const MAX_FILES: usize = 2000;

#[derive(Debug, PartialEq)]
pub enum Entry {
    File { name: String, path: String },
    Dir { name: String, path: String, children: Vec<Entry> },
}

/// What was asked for on the command line.
#[derive(Debug)]
pub struct Target {
    /// Links and images can reach any file below this folder.
    pub root: PathBuf,
    /// The folder to list, or `None` when files were named.
    pub dir: Option<PathBuf>,
    /// The named files, relative to `root`.
    pub files: Vec<String>,
    pub mdx_only: bool,
    pub shallow: bool,
}

pub fn extension(path: &str) -> String {
    Path::new(path).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

pub fn is_doc(path: &str, mdx_only: bool) -> bool {
    let ext = extension(path);
    ext == "mdx" || (!mdx_only && (ext == "md" || ext == "markdown"))
}

/// A path below `root`, with forward slashes.
pub fn relative(root: &Path, path: &Path) -> Option<String> {
    let rest = path.strip_prefix(root).ok()?;
    Some(rest.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"))
}

/// Finds `path` below `root`. Refuses anything that would leave it.
pub fn inside(root: &Path, path: &str) -> Option<PathBuf> {
    let mut full = root.to_path_buf();
    let mut depth = 0usize;
    for part in Path::new(path.trim_start_matches('/')).components() {
        match part {
            Component::Normal(name) => {
                full.push(name);
                depth += 1;
            }
            Component::ParentDir => {
                depth = depth.checked_sub(1)?;
                full.pop();
            }
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(full)
}

fn git_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors().take(5).find(|d| d.join(".git").exists()).map(Path::to_path_buf)
}

impl Target {
    pub fn find(inputs: &[String], root: Option<&str>, mdx_only: bool, shallow: bool) -> Result<Target, String> {
        let here = vec![".".to_string()];
        let inputs = if inputs.is_empty() { &here } else { inputs };
        let mut paths = Vec::new();
        for input in inputs {
            let path = Path::new(input);
            // Resolve the folder but not the file, so a linked file stays where it was named.
            let full = match (path.is_dir(), path.file_name()) {
                (true, _) => path.canonicalize(),
                (false, Some(name)) if path.is_file() => {
                    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
                    parent.canonicalize().map(|p| p.join(name))
                }
                _ => return Err(format!("no such file or folder: {input}")),
            };
            paths.push(full.map_err(|e| format!("cannot open {input}: {e}"))?);
        }
        let explicit = root.map(|r| Path::new(r).canonicalize().map_err(|e| format!("cannot open {r}: {e}"))).transpose()?;

        if let [dir] = paths.as_slice() {
            if dir.is_dir() {
                let root = explicit.or_else(|| git_root(dir)).filter(|r| dir.starts_with(r)).unwrap_or_else(|| dir.clone());
                return Ok(Target { root, dir: Some(dir.clone()), files: Vec::new(), mdx_only, shallow });
            }
        }
        if let Some(dir) = paths.iter().find(|p| p.is_dir()) {
            return Err(format!("name one folder, or any number of files (got the folder {})", dir.display()));
        }
        let mut shared = paths[0].parent().unwrap().to_path_buf();
        while !paths.iter().all(|p| p.starts_with(&shared)) {
            shared.pop();
        }
        let root = explicit.or_else(|| git_root(&shared)).unwrap_or(shared);
        let files = paths
            .iter()
            .map(|p| relative(&root, p).ok_or_else(|| format!("{} is outside {}", p.display(), root.display())))
            .collect::<Result<_, _>>()?;
        Ok(Target { root, dir: None, files, mdx_only, shallow })
    }

    /// The files for the sidebar, folders first.
    pub fn tree(&self) -> Vec<Entry> {
        let Some(dir) = &self.dir else {
            return self.files.iter().map(|path| Entry::File { name: path.rsplit('/').next().unwrap().to_string(), path: path.clone() }).collect();
        };
        let mut count = 0;
        self.walk(dir, if self.shallow { MAX_DEPTH } else { 0 }, &mut count)
    }

    fn walk(&self, dir: &Path, depth: usize, count: &mut usize) -> Vec<Entry> {
        let (mut dirs, mut files) = (Vec::new(), Vec::new());
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if *count >= MAX_FILES || (name.starts_with('.') && name != ".agents") || IGNORED.contains(&name.as_str()) {
                continue;
            }
            let (Ok(kind), Some(path)) = (entry.file_type(), relative(&self.root, &entry.path())) else { continue };
            if kind.is_dir() && depth < MAX_DEPTH {
                let children = self.walk(&entry.path(), depth + 1, count);
                if !children.is_empty() {
                    dirs.push((name.to_lowercase(), Entry::Dir { name, path, children }));
                }
            } else if kind.is_file() && is_doc(&name, self.mdx_only) {
                *count += 1;
                let lower = name.to_lowercase();
                files.push(((!lower.starts_with("readme."), lower), Entry::File { name, path }));
            }
        }
        dirs.sort_by(|a, b| a.0.cmp(&b.0));
        files.sort_by(|a, b| a.0.cmp(&b.0));
        dirs.into_iter().map(|d| d.1).chain(files.into_iter().map(|f| f.1)).collect()
    }
}

pub fn first_doc(tree: &[Entry]) -> Option<&str> {
    tree.iter().find_map(|entry| match entry {
        Entry::File { path, .. } => Some(path.as_str()),
        Entry::Dir { children, .. } => first_doc(children),
    })
}

/* ── Settings ─────────────────────────────────────────────────────────── */

pub const ACCENTS: [&str; 5] = ["cyan", "purple", "blue", "orange", "green"];

fn settings_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("MDXVIEW_SETTINGS_PATH") {
        return Some(path.into());
    }
    let config = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };
    Some(config.join("mdxview/settings.json"))
}

/// Keeps the known settings that have a sensible value.
fn clean(input: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    for (key, value) in input.as_object().into_iter().flatten() {
        let keep = match key.as_str() {
            "theme" => matches!(value.as_str(), Some("light" | "dark")),
            "accent" => value.as_str().is_some_and(|v| ACCENTS.contains(&v)),
            "wide" | "showFrontmatter" | "sidebarOpen" => value.is_boolean(),
            _ => false,
        };
        if keep {
            out.insert(key.clone(), value.clone());
        } else if let ("syncedTabs", Some(tabs)) = (key.as_str(), value.as_object()) {
            let tabs: Map<_, _> = tabs.iter().filter(|(_, v)| v.is_string()).take(100).map(|(k, v)| (k.clone(), v.clone())).collect();
            out.insert(key.clone(), Value::Object(tabs));
        }
    }
    out
}

/// The reader's choices, shared with every other `mdxview`.
#[derive(Default)]
pub struct Settings {
    pub theme: Option<String>,
    pub accent: Option<String>,
    pub wide: bool,
    pub show_frontmatter: bool,
    pub sidebar_open: Option<bool>,
    pub tabs: BTreeMap<String, String>,
}

fn stored() -> Map<String, Value> {
    let text = settings_path().and_then(|p| fs::read_to_string(p).ok()).unwrap_or_default();
    clean(&serde_json::from_str(&text).unwrap_or(Value::Null))
}

pub fn settings() -> Settings {
    let map = stored();
    let text = |key: &str| map.get(key).and_then(Value::as_str).map(String::from);
    let flag = |key: &str| map.get(key).and_then(Value::as_bool);
    let tabs = map.get("syncedTabs").and_then(Value::as_object).into_iter().flatten();
    Settings {
        theme: text("theme"),
        accent: text("accent"),
        wide: flag("wide").unwrap_or(false),
        show_frontmatter: flag("showFrontmatter").unwrap_or(false),
        sidebar_open: flag("sidebarOpen"),
        tabs: tabs.filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect(),
    }
}

/// Adds the changed settings to the stored ones. A tab choice changes only its
/// own key, so two open windows don't undo each other.
pub fn save_settings(change: &Value) -> std::io::Result<()> {
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _turn = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut map = stored();
    for (key, value) in clean(change) {
        match (map.get_mut(&key), value) {
            (Some(Value::Object(old)), Value::Object(new)) => old.extend(new),
            (_, value) => { map.insert(key, value); }
        }
    }
    let path = settings_path().ok_or_else(|| std::io::Error::other("no home folder"))?;
    write_whole(&path, format!("{:#}\n", json!(map)).as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_refused_when_it_leaves_the_root() {
        let root = Path::new("/repo");
        assert_eq!(inside(root, "docs/../a.md"), Some(PathBuf::from("/repo/a.md")));
        assert_eq!(inside(root, "/docs/a.md"), Some(PathBuf::from("/repo/docs/a.md")));
        for path in ["../secret", "docs/../../secret", "a/b/../../../secret"] {
            assert_eq!(inside(root, path), None, "{path}");
        }
    }

    #[test]
    fn settings_are_dropped_when_unknown_or_malformed() {
        let map = clean(&json!({ "theme": "neon", "accent": "blue", "wide": "yes", "extra": 1, "syncedTabs": { "os": "mac", "n": 2 } }));
        assert_eq!(Value::Object(map), json!({ "accent": "blue", "syncedTabs": { "os": "mac" } }));
    }

    #[test]
    fn folders_come_first_and_the_readme_leads_when_listing() {
        let dir = std::env::temp_dir().join(format!("mdxview-tree-{}", std::process::id()));
        for file in ["b.mdx", "README.md", "a.md", "note.txt", "sub/c.mdx", "node_modules/x.md", ".hidden/y.md"] {
            write_whole(&dir.join(file), b"x").unwrap();
        }
        let target = Target::find(&[dir.to_string_lossy().into_owned()], None, false, false).unwrap();
        let names = |tree: &[Entry]| tree.iter().map(|e| match e { Entry::File { name, .. } | Entry::Dir { name, .. } => name.clone() }).collect::<Vec<_>>();
        assert_eq!(names(&target.tree()), ["sub", "README.md", "a.md", "b.mdx"]);
        assert_eq!(first_doc(&target.tree()), Some("sub/c.mdx"));
        let shallow = Target { mdx_only: true, shallow: true, ..target };
        assert_eq!(names(&shallow.tree()), ["b.mdx"]);
        fs::remove_dir_all(&dir).unwrap();
    }
}
