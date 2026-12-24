//! The page around a document: top bar, file list, contents and metadata.

use crate::diagram::hash;
use crate::doc::{convert, Doc};
use crate::files::{extension, Entry, Settings, ACCENTS};
use crate::html::{encode_uri, escape};
use crate::render::Context;
use std::fmt::Write;
use std::sync::OnceLock;

pub const CSS: [&str; 2] = [include_str!("../../src/app/styles.css"), include_str!("../assets/page.css")];
pub const JS: &str = include_str!("../assets/page.js");

pub struct Page<'a> {
    /// The document's path from the root, or `None` when there's nothing to show.
    pub path: Option<&'a str>,
    pub source: Result<String, String>,
    pub tree: &'a [Entry],
    /// One named file: the file list starts closed.
    pub single: bool,
    pub settings: &'a Settings,
    /// False writes one file that needs no server.
    pub served: bool,
}

pub fn write(page: &Page) -> String {
    let path = page.path.unwrap_or("");
    let ext = extension(path);
    let context = Context { path, served: page.served, tabs: &page.settings.tabs };
    let doc = page.source.as_ref().ok().map(|src| convert(src, ext == "mdx", &context));
    let title = doc.as_ref().and_then(|d| d.title.clone()).unwrap_or_else(|| path.rsplit('/').next().unwrap().to_string());
    let settings = page.settings;
    let sidebar = page.served && if page.single { false } else { settings.sidebar_open.unwrap_or(true) };
    let toc = doc.as_ref().map(contents).unwrap_or_default();
    let on = |active: bool| if active { " active" } else { "" };

    let mut out = String::with_capacity(doc.as_ref().map_or(0, |d| d.html.len()) + 64 * 1024);
    out.push_str("<!doctype html><html lang=\"en\"");
    if let Some(theme) = &settings.theme {
        let _ = write!(out, " data-theme=\"{theme}\"");
    }
    let _ = write!(
        out,
        " data-accent=\"{}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{} · mdxview</title>",
        settings.accent.as_deref().unwrap_or("cyan"),
        escape(if title.is_empty() { "mdxview" } else { &title }),
    );
    if page.served {
        // Browsers keep both files for good, so their address changes with their content.
        static VERSION: OnceLock<String> = OnceLock::new();
        let version = VERSION.get_or_init(|| format!("{:x}", hash(&[CSS[0].as_bytes(), CSS[1].as_bytes(), JS.as_bytes()])));
        let _ = write!(out, "<link rel=\"icon\" href=\"data:,\"><link rel=\"stylesheet\" href=\"/__mdxview/page.css?v={version}\"><script src=\"/__mdxview/page.js?v={version}\"></script>");
    } else {
        let _ = write!(out, "<style>{}{}</style><script>{JS}</script>", CSS[0], CSS[1]);
    }
    let _ = write!(out, "</head><body data-path=\"{}\"{}><div class=\"mv-shell\"><header class=\"mv-topbar\"><div class=\"mv-topbar-left\">", escape(path), if page.served { " data-live" } else { "" });
    if page.served {
        let _ = write!(out, "<button type=\"button\" class=\"mv-btn{}\" data-toggle=\"sidebar\" title=\"Toggle file sidebar\">Files</button>", on(sidebar));
    }
    out.push_str("<span class=\"mv-brand\"><span class=\"mv-live-dot\"></span>mdxview</span>");
    if !path.is_empty() {
        let _ = write!(out, "<span class=\"mv-breadcrumb\" title=\"{0}\">{0}</span><span class=\"mv-format-pill\">{1}</span>", escape(path), if ext == "mdx" { "mdx" } else { "md" });
    }
    out.push_str("</div><div class=\"mv-topbar-right\"><div class=\"mv-accents\" title=\"Flexoki accent colour\">");
    for accent in ACCENTS {
        let _ = write!(out, "<button type=\"button\" class=\"mv-swatch mv-swatch--{accent}\" data-accent-choice=\"{accent}\" title=\"Flexoki {accent}\" aria-label=\"Flexoki {accent} accent\"></button>");
    }
    out.push_str("</div>");
    let has_metadata = doc.as_ref().is_some_and(|d| !d.frontmatter.is_empty());
    let _ = write!(
        out,
        "<button type=\"button\" class=\"mv-btn{}\" data-toggle=\"metadata\"{}>Metadata</button>",
        on(settings.show_frontmatter),
        if has_metadata { "" } else { " hidden" },
    );
    if page.served {
        out.push_str("<button type=\"button\" class=\"mv-btn\" data-toggle=\"source\">Source</button>");
    }
    let _ = write!(
        out,
        "<button type=\"button\" class=\"mv-btn{}\" data-toggle=\"wide\" title=\"Toggle wide reading layout\">{}</button><button type=\"button\" class=\"mv-btn\" data-toggle=\"theme\">Dark</button></div></header>",
        on(settings.wide),
        if settings.wide { "Standard" } else { "Wide" },
    );

    let _ = write!(out, "<div class=\"mv-layout{}{}\">", if sidebar { "" } else { " no-sidebar" }, if toc.is_empty() { " no-toc" } else { "" });
    if page.served {
        let _ = write!(out, "<aside class=\"mv-sidebar\"{}><input type=\"search\" class=\"mv-search\" placeholder=\"Filter files...\" aria-label=\"Filter files\"><div id=\"mv-tree\">", if sidebar { "" } else { " hidden" });
        write_tree(page.tree, path, &mut out);
        out.push_str("</div></aside>");
    }
    let _ = write!(out, "<main class=\"mv-main\"><div class=\"mv-article-wrap{}\"><div id=\"mv-doc\">", if settings.wide { " wide" } else { "" });
    match (&doc, &page.source) {
        (Some(doc), _) => write_doc(doc, path, settings.show_frontmatter, &mut out),
        (None, Err(message)) => { let _ = write!(out, "<div class=\"mv-notice\">{}</div>", escape(message)); }
        _ => {}
    }
    out.push_str("</div><pre class=\"mv-raw-view\" id=\"mv-source\" hidden><code></code></pre></div></main>");
    let _ = write!(out, "<nav class=\"mv-toc\" aria-label=\"On this page\"{}><div class=\"mv-toc-title\">On this page</div><ul class=\"mv-toc-list\">{toc}</ul></nav></div></div></body></html>", if toc.is_empty() { " hidden" } else { "" });
    out
}

fn write_doc(doc: &Doc, path: &str, show_frontmatter: bool, out: &mut String) {
    if !doc.frontmatter.is_empty() {
        let _ = write!(out, "<div class=\"mv-frontmatter\"{}><div class=\"mv-fm-grid\">", if show_frontmatter { "" } else { " hidden" });
        for (key, value) in &doc.frontmatter {
            let _ = write!(out, "<div class=\"mv-fm-item\"><span class=\"mv-fm-key\">{}</span><span class=\"mv-fm-val\">{}</span></div>", escape(key), escape(value));
        }
        out.push_str("</div></div>");
    }
    if let Some(p) = &doc.problem {
        let _ = write!(
            out,
            "<div class=\"mv-error\"><div class=\"mv-error-title\">Compile error in {} (line {}, col {})</div><div>{}</div><pre>{}</pre></div>",
            escape(path), p.line, p.column, escape(&p.message), escape(&p.snippet),
        );
    }
    out.push_str("<article class=\"mv-prose\">");
    out.push_str(&doc.html);
    out.push_str("</article>");
}

fn contents(doc: &Doc) -> String {
    let mut out = String::new();
    for h in doc.headings.iter().filter(|h| (2..=4).contains(&h.depth)) {
        let _ = write!(out, "<li><a href=\"#{}\" class=\"mv-toc-link mv-toc-d{}\">{}</a></li>", escape(&h.id), h.depth, escape(&h.text));
    }
    out
}

/// Folders are closed unless they hold the open file.
fn write_tree(tree: &[Entry], active: &str, out: &mut String) {
    for entry in tree {
        match entry {
            Entry::File { name, path } => {
                let _ = write!(
                    out,
                    "<a class=\"mv-tree-file{}\" title=\"{}\" href=\"?file={}\"><span class=\"mv-tree-filename\">{}</span><span class=\"mv-tree-ext\">{}</span></a>",
                    if path == active { " active" } else { "" },
                    escape(path), encode_uri(path), escape(name), escape(&extension(name)),
                );
            }
            Entry::Dir { name, path, children } => {
                let open = active.strip_prefix(path.as_str()).is_some_and(|rest| rest.starts_with('/'));
                let _ = write!(
                    out,
                    "<div class=\"mv-tree-group\"><button type=\"button\" class=\"mv-tree-dir{}\" aria-expanded=\"{open}\"><span class=\"mv-tree-caret\">{}</span><span class=\"mv-tree-dirname\">{}</span><span class=\"mv-tree-count\">{}</span></button><div class=\"mv-tree-children\"{}>",
                    if open { " has-active" } else { "" },
                    if open { '▾' } else { '▸' },
                    escape(name),
                    count(children),
                    if open { "" } else { " hidden" },
                );
                write_tree(children, active, out);
                out.push_str("</div></div>");
            }
        }
    }
}

fn count(tree: &[Entry]) -> usize {
    tree.iter().map(|e| match e { Entry::File { .. } => 1, Entry::Dir { children, .. } => count(children) }).sum()
}
