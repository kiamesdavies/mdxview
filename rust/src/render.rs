//! Turns a parsed section into HTML, components included. The markup and class
//! names are the ones `src/app/components.jsx` produces, so both viewers share
//! one stylesheet.

use crate::chunk::{ASIDE_CLOSE, ASIDE_OPEN};
use crate::highlight::highlight;
use crate::html::{decode_uri, encode_uri, escape, escape_into, safe_url};
use crate::literal::{self, Value};
use markdown::mdast::{AlignKind, AttributeContent, AttributeValue, Code, List, ListItem, Node, Table};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

pub struct Heading {
    pub depth: u8,
    pub id: String,
    pub text: String,
}

/// What rendering needs to know about the document's surroundings.
pub struct Context<'a> {
    /// Path from the root, with forward slashes. Links are resolved against it.
    pub path: &'a str,
    /// False for a page that has to work without the server.
    pub served: bool,
    /// The tab last chosen for each `syncKey`.
    pub tabs: &'a BTreeMap<String, String>,
}

pub struct Renderer<'a> {
    pub out: String,
    pub headings: Vec<Heading>,
    /// Mermaid sources, with where in `out` each drawing belongs.
    pub diagrams: Vec<(usize, String)>,
    pub first_line: usize,
    cx: &'a Context<'a>,
    mdx: bool,
    slugs: HashMap<String, usize>,
    links: HashMap<String, (String, Option<String>)>,
    /// Footnotes in the order they are first used, with how often.
    notes_used: Vec<(String, usize)>,
    notes: HashMap<String, String>,
}

/// A component's attributes.
struct Props(Vec<(String, Value)>);

impl Props {
    fn get(&self, name: &str) -> Option<&Value> {
        self.0.iter().rev().find(|(k, _)| k == name).map(|(_, v)| v)
    }

    /// Text to show, as JSX's `{name}`.
    fn text(&self, name: &str) -> Option<String> {
        self.get(name).and_then(Value::text)
    }

    /// Text to show, as JSX's `{name && ...}`.
    fn some(&self, name: &str) -> Option<String> {
        self.get(name).filter(|v| v.truthy()).and_then(Value::text)
    }

    fn is(&self, name: &str) -> bool {
        self.get(name).is_some_and(Value::truthy)
    }

    /// `variant`, or its older name `tone`.
    fn tone(&self, first: &str, second: &str, fallback: &str) -> String {
        self.some(first).or_else(|| self.some(second)).unwrap_or_else(|| fallback.to_string())
    }
}

struct Target {
    href: String,
    external: bool,
}

impl<'a> Renderer<'a> {
    pub fn new(cx: &'a Context<'a>, mdx: bool, size: usize) -> Self {
        Renderer {
            out: String::with_capacity(size),
            headings: Vec::new(),
            diagrams: Vec::new(),
            first_line: 0,
            cx,
            mdx,
            slugs: HashMap::new(),
            links: HashMap::new(),
            notes_used: Vec::new(),
            notes: HashMap::new(),
        }
    }

    /// Renders one section. Footnotes past `own_len` are stand-ins the caller
    /// added so that references to other sections could be parsed.
    pub fn section(&mut self, root: &Node, own_len: usize) {
        self.collect(root, own_len);
        self.node(root);
    }

    fn collect(&mut self, node: &Node, own_len: usize) {
        match node {
            Node::Definition(d) => {
                self.links.entry(d.identifier.clone()).or_insert_with(|| (d.url.clone(), d.title.clone()));
            }
            Node::FootnoteDefinition(d) => {
                if d.position.as_ref().is_some_and(|p| p.start.offset < own_len) && !self.notes.contains_key(&d.identifier) {
                    let page = std::mem::take(&mut self.out);
                    self.nodes(&d.children);
                    let note = std::mem::replace(&mut self.out, page);
                    self.notes.insert(d.identifier.clone(), note);
                }
            }
            _ => {
                for child in node.children().into_iter().flatten() {
                    self.collect(child, own_len);
                }
            }
        }
    }

    /// Closes the document with its footnotes.
    pub fn finish(&mut self) {
        if self.notes_used.is_empty() {
            return;
        }
        self.out.push_str("<section class=\"footnotes\" data-footnotes=\"\"><h2 class=\"mv-hidden-title\" id=\"footnote-label\">Footnotes</h2><ol>");
        for (id, uses) in std::mem::take(&mut self.notes_used) {
            let slug = encode_uri(&id.to_lowercase());
            let note = self.notes.remove(&id).unwrap_or_default();
            let _ = write!(self.out, "<li id=\"user-content-fn-{slug}\">");
            let mut backs = String::new();
            for n in 1..=uses {
                let suffix = if n > 1 { format!("-{n}") } else { String::new() };
                let _ = write!(backs, " <a href=\"#user-content-fnref-{slug}{suffix}\" class=\"data-footnote-backref\" aria-label=\"Back to reference\">↩</a>");
            }
            match note.strip_suffix("</p>") {
                Some(body) => { let _ = write!(self.out, "{body}{backs}</p>"); }
                None => { let _ = write!(self.out, "{note}{backs}"); }
            }
            self.out.push_str("</li>");
        }
        self.out.push_str("</ol></section>");
        self.headings.push(Heading { depth: 2, id: "footnote-label".into(), text: "Footnotes".into() });
    }

    fn nodes(&mut self, nodes: &[Node]) {
        for node in nodes {
            self.node(node);
        }
    }

    fn wrap(&mut self, tag: &str, children: &[Node]) {
        let _ = write!(self.out, "<{tag}>");
        self.nodes(children);
        let _ = write!(self.out, "</{tag}>");
    }

    fn text(&mut self, text: &str) {
        escape_into(text, &mut self.out);
    }

    fn node(&mut self, node: &Node) {
        match node {
            Node::Root(n) => self.nodes(&n.children),
            Node::Paragraph(n) => {
                if self.mdx && only_jsx(&n.children) {
                    for child in &n.children {
                        if !is_blank(child) {
                            self.node(child);
                        }
                    }
                } else {
                    self.wrap("p", &n.children);
                }
            }
            Node::Heading(n) => self.heading(n.depth, &n.children),
            Node::Text(n) => self.text(&n.value),
            Node::Strong(n) => self.wrap("strong", &n.children),
            Node::Emphasis(n) => self.wrap("em", &n.children),
            Node::Delete(n) => self.wrap("del", &n.children),
            Node::InlineCode(n) => {
                self.out.push_str("<code>");
                self.text(&n.value.replace('\n', " "));
                self.out.push_str("</code>");
            }
            Node::Break(_) => self.out.push_str("<br>\n"),
            Node::ThematicBreak(_) => self.out.push_str("<hr>"),
            Node::Link(n) => self.link(&n.url, n.title.as_deref(), &n.children),
            Node::Image(n) => self.image(&n.url, &n.alt, n.title.as_deref()),
            Node::LinkReference(n) => match self.links.get(&n.identifier).cloned() {
                Some((url, title)) => self.link(&url, title.as_deref(), &n.children),
                None => self.nodes(&n.children),
            },
            Node::ImageReference(n) => {
                if let Some((url, title)) = self.links.get(&n.identifier).cloned() {
                    self.image(&url, &n.alt, title.as_deref());
                }
            }
            Node::Blockquote(n) => {
                if self.mdx || !self.alert(&n.children) {
                    self.wrap("blockquote", &n.children);
                }
            }
            Node::List(n) => self.list(n),
            Node::ListItem(n) => self.item(n, n.spread),
            Node::Table(n) => self.table(n),
            Node::Code(n) => self.code(n),
            Node::FootnoteReference(n) => self.footnote(&n.identifier),
            Node::Html(n) => self.html(&n.value),
            Node::MdxJsxFlowElement(n) => self.jsx(n.name.as_deref(), &n.attributes, &n.children, line(node)),
            Node::MdxJsxTextElement(n) => self.jsx(n.name.as_deref(), &n.attributes, &n.children, line(node)),
            Node::MdxFlowExpression(n) => self.expression(&n.value, line(node)),
            Node::MdxTextExpression(n) => self.expression(&n.value, line(node)),
            // Definitions were collected; imports and metadata show nothing.
            _ => {}
        }
    }

    /// Raw HTML in `.md` files isn't shown, apart from our own aside marks.
    fn html(&mut self, value: &str) {
        let value = value.trim();
        if value == ASIDE_CLOSE {
            self.out.push_str("</div></aside>");
        } else if let Some(rest) = value.strip_prefix(ASIDE_OPEN).and_then(|r| r.strip_suffix("-->")) {
            let (kind, title) = rest.split_once(' ').unwrap_or((rest, ""));
            let title = title.replace("&#45;", "-").replace("&quot;", "\"").replace("&amp;", "&");
            self.aside_open(kind, Some(title.trim().to_string()).filter(|t| !t.is_empty()));
        }
    }

    fn heading(&mut self, depth: u8, children: &[Node]) {
        let mut text = String::new();
        plain_text(children, &mut text);
        let id = self.slug(&text);
        let _ = write!(self.out, "<h{depth} id=\"{}\">", escape(&id));
        if depth <= 4 {
            let _ = write!(self.out, "<a class=\"mv-heading-anchor\" href=\"#{}\" aria-label=\"Section link\">#</a>", escape(&id));
            if !text.trim().is_empty() {
                self.headings.push(Heading { depth, id, text: text.trim().to_string() });
            }
        }
        self.nodes(children);
        let _ = write!(self.out, "</h{depth}>");
    }

    /// The same anchors GitHub makes: lower case, dashes for spaces, no
    /// punctuation, and a number on repeats.
    fn slug(&mut self, text: &str) -> String {
        let base: String = text
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
            .map(|c| if c == ' ' { '-' } else { c })
            .collect();
        let mut id = base.clone();
        while self.slugs.contains_key(&id) {
            let count = self.slugs.get_mut(&base).unwrap();
            *count += 1;
            id = format!("{base}-{count}");
        }
        self.slugs.insert(id.clone(), 0);
        id
    }

    fn target(&self, href: &str) -> Target {
        let href = safe_url(href);
        let lower = href.to_ascii_lowercase();
        if ["http:", "https:", "mailto:", "tel:"].iter().any(|s| lower.starts_with(s)) {
            return Target { href: href.to_string(), external: true };
        }
        if href.is_empty() || href.starts_with('#') || !self.cx.served {
            return Target { href: href.to_string(), external: false };
        }
        let (file, hash) = href.split_once('#').unwrap_or((href, ""));
        let path = resolve(self.cx.path, &decode_uri(file));
        let lower = path.to_ascii_lowercase();
        if [".mdx", ".md", ".markdown"].iter().any(|e| lower.ends_with(e)) {
            let hash = if hash.is_empty() { String::new() } else { format!("#{hash}") };
            Target { href: format!("?file={}{hash}", encode_uri(&path)), external: false }
        } else {
            Target { href: format!("/__mdxview/raw?path={}", encode_uri(&path)), external: true }
        }
    }

    /// Writes ` class="..." href="..."` and opens external links in a new tab.
    fn anchor(&mut self, class: &str, href: Option<&str>) {
        self.out.push_str("<a");
        if !class.is_empty() {
            let _ = write!(self.out, " class=\"{class}\"");
        }
        if let Some(href) = href {
            let target = self.target(href);
            let _ = write!(self.out, " href=\"{}\"", escape(&target.href));
            if target.external {
                self.out.push_str(" target=\"_blank\" rel=\"noopener noreferrer\"");
            }
        }
    }

    fn link(&mut self, url: &str, title: Option<&str>, children: &[Node]) {
        self.anchor("", Some(url));
        if let Some(title) = title {
            let _ = write!(self.out, " title=\"{}\"", escape(title));
        }
        self.out.push('>');
        self.nodes(children);
        self.out.push_str("</a>");
    }

    fn image(&mut self, url: &str, alt: &str, title: Option<&str>) {
        let lower = url.to_ascii_lowercase();
        let absolute = ["http:", "https:", "data:", "/__mdxview/"].iter().any(|s| lower.starts_with(s));
        let src = if absolute || url.is_empty() || !self.cx.served {
            url.to_string()
        } else {
            format!("/__mdxview/asset?path={}", encode_uri(&resolve(self.cx.path, &decode_uri(url))))
        };
        let _ = write!(self.out, "<img src=\"{}\" alt=\"{}\"", escape(&src), escape(alt));
        if let Some(title) = title {
            let _ = write!(self.out, " title=\"{}\"", escape(title));
        }
        self.out.push('>');
    }

    /// `> [!NOTE]` in `.md` files.
    fn alert(&mut self, children: &[Node]) -> bool {
        let Some(Node::Paragraph(first)) = children.first() else { return false };
        let Some(Node::Text(text)) = first.children.first() else { return false };
        let Some((name, rest)) = text.value.strip_prefix("[!").and_then(|t| t.split_once(']')) else { return false };
        let (kind, title) = match name.to_ascii_uppercase().as_str() {
            "NOTE" => ("note", "Note"),
            "IMPORTANT" => ("note", "Important"),
            "TIP" => ("tip", "Tip"),
            "WARNING" => ("caution", "Warning"),
            "CAUTION" => ("danger", "Caution"),
            _ => return false,
        };
        self.aside_open(kind, Some(title.to_string()));
        let rest = rest.trim_start();
        let mut following = &first.children[1..];
        if rest.is_empty() && matches!(following.first(), Some(Node::Break(_))) {
            following = &following[1..];
        }
        if !rest.is_empty() || !following.is_empty() {
            self.out.push_str("<p>");
            self.text(rest);
            self.nodes(following);
            self.out.push_str("</p>");
        }
        self.nodes(&children[1..]);
        self.out.push_str("</div></aside>");
        true
    }

    fn list(&mut self, list: &List) {
        let items = || list.children.iter().filter_map(|n| if let Node::ListItem(i) = n { Some(i) } else { None });
        let loose = list.spread || items().any(|i| i.spread);
        let tag = if list.ordered { "ol" } else { "ul" };
        let _ = write!(self.out, "<{tag}");
        if let Some(start) = list.start.filter(|s| list.ordered && *s != 1) {
            let _ = write!(self.out, " start=\"{start}\"");
        }
        if items().any(|i| i.checked.is_some()) {
            self.out.push_str(" class=\"contains-task-list\"");
        }
        self.out.push('>');
        for item in items() {
            self.item(item, loose);
        }
        let _ = write!(self.out, "</{tag}>");
    }

    fn item(&mut self, item: &ListItem, loose: bool) {
        let mut checkbox = item.checked.map(|on| format!("<input type=\"checkbox\"{} disabled> ", if on { " checked" } else { "" }));
        self.out.push_str(if checkbox.is_some() { "<li class=\"task-list-item\">" } else { "<li>" });
        if checkbox.is_some() && !matches!(item.children.first(), Some(Node::Paragraph(_))) {
            self.out.push_str(&checkbox.take().unwrap());
        }
        for child in &item.children {
            match child {
                Node::Paragraph(p) if !(self.mdx && only_jsx(&p.children)) => {
                    if loose {
                        self.out.push_str("<p>");
                    }
                    self.out.push_str(&checkbox.take().unwrap_or_default());
                    self.nodes(&p.children);
                    self.out.push_str(if loose { "</p>" } else { "\n" });
                }
                _ => {
                    self.out.push_str(&checkbox.take().unwrap_or_default());
                    self.node(child);
                }
            }
        }
        self.out.push_str("</li>");
    }

    fn table(&mut self, table: &Table) {
        self.out.push_str("<div class=\"mv-table-wrap\"><table>");
        let width = table.align.len();
        for (r, row) in table.children.iter().enumerate() {
            let Node::TableRow(row) = row else { continue };
            self.out.push_str(match r {
                0 => "<thead><tr>",
                1 => "<tbody><tr>",
                _ => "<tr>",
            });
            let tag = if r == 0 { "th" } else { "td" };
            for c in 0..width.max(row.children.len()) {
                let _ = write!(self.out, "<{tag}");
                let align = match table.align.get(c) {
                    Some(AlignKind::Left) => "left",
                    Some(AlignKind::Right) => "right",
                    Some(AlignKind::Center) => "center",
                    _ => "",
                };
                if !align.is_empty() {
                    let _ = write!(self.out, " style=\"text-align:{align}\"");
                }
                self.out.push('>');
                if let Some(Node::TableCell(cell)) = row.children.get(c) {
                    self.nodes(&cell.children);
                }
                let _ = write!(self.out, "</{tag}>");
            }
            self.out.push_str(if r == 0 { "</tr></thead>" } else { "</tr>" });
        }
        self.out.push_str(if table.children.len() > 1 { "</tbody></table></div>" } else { "</table></div>" });
    }

    fn footnote(&mut self, id: &str) {
        let index = self.notes_used.iter().position(|(known, _)| known == id).unwrap_or_else(|| {
            self.notes_used.push((id.to_string(), 0));
            self.notes_used.len() - 1
        });
        self.notes_used[index].1 += 1;
        let uses = self.notes_used[index].1;
        let slug = encode_uri(&id.to_lowercase());
        let suffix = if uses > 1 { format!("-{uses}") } else { String::new() };
        let _ = write!(self.out, "<sup><a href=\"#user-content-fn-{slug}\" id=\"user-content-fnref-{slug}{suffix}\" aria-describedby=\"footnote-label\">{}</a></sup>", index + 1);
    }

    /* ── Code and diagrams ─────────────────────────────────────────────── */

    fn code(&mut self, node: &Code) {
        let language = node.lang.as_deref().unwrap_or("").to_lowercase();
        let code = node.value.as_str();
        if language == "mermaid" || language == "d2" {
            return self.diagram(&language, code.trim());
        }
        let meta = Meta::parse(node.meta.as_deref().unwrap_or(""));
        let shell = ["bash", "sh", "zsh", "shell", "console"].contains(&language.as_str());
        let terminal = meta.frame.as_deref() == Some("terminal") || (meta.frame.is_none() && meta.title.is_none() && shell);

        self.out.push_str("<div class=\"mv-ec\"><div class=\"mv-ec__header\"><div class=\"mv-ec__header-left\">");
        if terminal {
            self.out.push_str("<span class=\"mv-ec__dots\" aria-hidden=\"true\"><span></span><span></span><span></span></span>");
        }
        let name = if !language.is_empty() { &language } else if terminal { "terminal" } else { "text" };
        match &meta.title {
            Some(title) => { let _ = write!(self.out, "<span class=\"mv-ec__title\">{}</span>", escape(title)); }
            None => { let _ = write!(self.out, "<span class=\"mv-ec__lang\">{}</span>", escape(name)); }
        }
        self.out.push_str("</div><button type=\"button\" class=\"mv-btn\" data-copy>Copy</button></div><pre><code");
        if !language.is_empty() {
            let _ = write!(self.out, " class=\"hljs language-{}\"", escape(&language));
        }
        self.out.push('>');

        let diff = !meta.ins.is_empty() || !meta.del.is_empty();
        let lines = highlight(code, &language).unwrap_or_else(|| code.split('\n').map(escape).collect());
        for (i, line) in lines.iter().enumerate() {
            let n = i + 1;
            let (class, sign) = if meta.ins.has(n) {
                (" mv-ec-line--ins", '+')
            } else if meta.del.has(n) {
                (" mv-ec-line--del", '-')
            } else if meta.mark.has(n) {
                (" mv-ec-line--mark", ' ')
            } else {
                ("", ' ')
            };
            let _ = write!(self.out, "<span class=\"mv-ec-line{class}\">");
            if diff {
                let _ = write!(self.out, "<span class=\"mv-ec-gutter\">{sign}</span>");
            }
            self.out.push_str(if line.is_empty() { " " } else { line });
            self.out.push_str("</span>");
        }
        self.out.push_str("</code></pre></div>");
    }

    fn diagram(&mut self, kind: &str, code: &str) {
        let name = if kind == "mermaid" { "mermaid" } else { "d2" };
        let _ = write!(self.out, "<div class=\"mv-mermaid-card\" data-diagram=\"{name}\"><div class=\"mv-mermaid-bar\"><span class=\"mv-ec__lang\">diagram · {name}</span><div class=\"mv-mermaid-actions\">");
        self.out.push_str(if kind == "mermaid" {
            "<button type=\"button\" class=\"mv-btn active\" data-act=\"colour\" title=\"Toggle multi-colour connecting edges\">Color lines</button>"
        } else {
            "<button type=\"button\" class=\"mv-btn\" data-act=\"sketch\">Sketch</button>"
        });
        self.out.push_str("<button type=\"button\" class=\"mv-btn\" data-act=\"source\">Source</button><button type=\"button\" class=\"mv-btn\" data-act=\"copy\">Copy</button><button type=\"button\" class=\"mv-btn\" data-act=\"expand\">Expand</button></div></div><div class=\"mv-mermaid-stage\">");
        if kind == "mermaid" {
            self.diagrams.push((self.out.len(), code.to_string()));
        }
        self.out.push_str("</div><pre class=\"mv-diagram-source\" hidden><code>");
        self.text(code);
        self.out.push_str("</code></pre></div>");
    }

    /* ── Components ────────────────────────────────────────────────────── */

    /// Shows what couldn't be rendered, where it stands, and carries on.
    fn problem(&mut self, message: &str, line: usize) {
        let _ = write!(self.out, "<span class=\"mv-problem\">{} (line {})</span>", escape(message), self.first_line + line);
    }

    fn expression(&mut self, src: &str, line: usize) {
        match literal::parse(src) {
            Some(value) => self.text(&value.text().unwrap_or_default()),
            None => self.problem(&format!("{{{}}} needs JavaScript, which mdxview doesn't run", shorten(src)), line),
        }
    }

    fn props(&mut self, attributes: &[AttributeContent], line: usize) -> Props {
        let mut props = Props(Vec::with_capacity(attributes.len()));
        for attribute in attributes {
            match attribute {
                AttributeContent::Property(p) => {
                    let value = match &p.value {
                        None => Value::Bool(true),
                        Some(AttributeValue::Literal(text)) => Value::Str(text.clone()),
                        Some(AttributeValue::Expression(e)) => match literal::parse(&e.value) {
                            Some(value) => value,
                            None => {
                                self.problem(&format!("{}={{{}}} needs JavaScript, which mdxview doesn't run", p.name, shorten(&e.value)), line);
                                continue;
                            }
                        },
                    };
                    props.0.push((p.name.clone(), value));
                }
                AttributeContent::Expression(e) => {
                    self.problem(&format!("{{{}}} needs JavaScript, which mdxview doesn't run", shorten(&e.value)), line);
                }
            }
        }
        props
    }

    fn jsx(&mut self, name: Option<&str>, attributes: &[AttributeContent], children: &[Node], line: usize) {
        let Some(name) = name else { return self.nodes(children) };
        let props = self.props(attributes, line);
        match name {
            "Aside" => self.aside(props.some("type").unwrap_or_default().as_str(), &props, children),
            "Callout" => {
                let kind = match props.some("type").as_deref() {
                    Some("decision" | "tip") => "tip",
                    Some("warn" | "caution") => "caution",
                    Some("danger") => "danger",
                    _ => "note",
                };
                self.aside(kind, &props, children);
            }
            "Badge" => {
                let tone = props.tone("variant", "tone", "default");
                let size = props.some("size").unwrap_or_default();
                self.badge_open(&tone, &size);
                match props.get("text") {
                    None | Some(Value::Nothing) => self.nodes(children),
                    Some(value) => self.text(&value.text().unwrap_or_default()),
                }
                self.out.push_str("</span>");
            }
            "CardGrid" | "Grid" => {
                let cols = props.get("cols").cloned().unwrap_or(if name == "Grid" { Value::Num(2.0) } else { Value::Nothing });
                self.out.push_str("<div class=\"sl-card-grid");
                if name == "CardGrid" && props.is("stagger") {
                    self.out.push_str(" sl-card-grid--stagger");
                }
                for n in [2.0, 3.0] {
                    if cols == Value::Num(n) {
                        let _ = write!(self.out, " sl-card-grid--cols-{n}");
                    }
                }
                self.block("\">", children, "</div>");
            }
            "Card" => self.card(&props, children),
            "LinkCard" => {
                self.anchor("sl-link-card", props.some("href").as_deref());
                self.out.push_str("><div><div class=\"sl-link-card__title\">");
                self.text(&props.text("title").unwrap_or_default());
                self.out.push_str("</div>");
                self.field("sl-link-card__desc", props.some("description"));
                self.out.push_str("</div><span class=\"sl-link-card__arrow\" aria-hidden=\"true\">→</span></a>");
            }
            "LinkButton" => {
                let variant = props.some("variant").filter(|v| v == "secondary" || v == "minimal").unwrap_or_else(|| "primary".into());
                self.anchor(&format!("sl-link-button sl-link-button--{variant}"), props.some("href").as_deref());
                self.block(">", children, "</a>");
            }
            "Tabs" => self.tabs(&props, children),
            "TabItem" => self.nodes(children),
            "Steps" => self.block("<div class=\"sl-steps\">", children, "</div>"),
            "FileTree" => self.block("<div class=\"sl-file-tree\">", children, "</div>"),
            "Details" => {
                self.out.push_str(if props.is("defaultOpen") { "<details class=\"sl-details\" open>" } else { "<details class=\"sl-details\">" });
                self.out.push_str("<summary><span class=\"sl-details__summary-left\">");
                self.text(&props.text("summary").unwrap_or_default());
                self.out.push_str("</span>");
                if let Some(badge) = props.some("badge") {
                    self.badge(&badge, &props.tone("variant", "tone", "neutral"));
                }
                self.block("</summary><div class=\"sl-details__body\">", children, "</div></details>");
            }
            "MetricGrid" => self.block("<div class=\"mv-metric-grid\">", children, "</div>"),
            "Metric" => self.metric(&props),
            "MetricBars" => {
                self.out.push_str("<div class=\"mv-bars\">");
                self.field("mv-bars__title", props.some("title"));
                self.field("mv-bars__sub", props.some("subtitle"));
                self.block("<div class=\"mv-bars__list\">", children, "</div></div>");
            }
            "BarRow" => self.bar(&props),
            "KeyAnatomy" => self.key_anatomy(&props),
            _ if name.starts_with(|c: char| c.is_ascii_lowercase()) => self.element(name, &props, children),
            _ => {
                self.problem(&format!("<{name}> isn't one of mdxview's components"), line);
                self.nodes(children);
            }
        }
    }

    fn block(&mut self, open: &str, children: &[Node], close: &str) {
        self.out.push_str(open);
        self.nodes(children);
        self.out.push_str(close);
    }

    /// `<div class="...">text</div>`, or nothing without text.
    fn field(&mut self, class: &str, text: Option<String>) {
        if let Some(text) = text {
            let _ = write!(self.out, "<div class=\"{class}\">{}</div>", escape(&text));
        }
    }

    fn aside(&mut self, kind: &str, props: &Props, children: &[Node]) {
        self.aside_open(kind, props.some("title"));
        self.block("", children, "</div></aside>");
    }

    fn aside_open(&mut self, kind: &str, title: Option<String>) {
        let (kind, name, icon) = match kind {
            "tip" => ("tip", "Tip", r#"<path d="M12 2l2.4 7.2L22 12l-7.6 2.8L12 22l-2.4-7.2L2 12l7.6-2.8z"/>"#),
            "caution" => ("caution", "Caution", r#"<path d="M10.3 3.9L1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/>"#),
            "danger" => ("danger", "Danger", r#"<polygon points="7.86 2 16.14 2 22 7.86 22 16.14 16.14 22 7.86 22 2 16.14 2 7.86 7.86 2"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/>"#),
            _ => ("note", "Note", r#"<circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/>"#),
        };
        let title = escape(title.as_deref().unwrap_or(name));
        let _ = write!(
            self.out,
            r#"<aside class="sl-aside sl-aside--{kind}"><p class="sl-aside__title"><svg class="sl-aside__icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{icon}</svg><span>{title}</span></p><div class="sl-aside__content">"#
        );
    }

    fn badge_open(&mut self, tone: &str, size: &str) {
        let variant = match tone {
            "note" | "info" => "note",
            "tip" => "tip",
            "caution" | "warn" => "caution",
            "danger" | "bad" => "danger",
            "success" | "ok" => "success",
            "neutral" => "neutral",
            _ => "default",
        };
        let size = if size == "large" || size == "medium" { size } else { "small" };
        let _ = write!(self.out, "<span class=\"sl-badge sl-badge--{variant} sl-badge--{size}\">");
    }

    fn badge(&mut self, text: &str, tone: &str) {
        self.badge_open(tone, "small");
        self.text(text);
        self.out.push_str("</span>");
    }

    fn card(&mut self, props: &Props, children: &[Node]) {
        self.out.push_str("<div class=\"sl-card\">");
        let (title, badge) = (props.some("title"), props.some("badge"));
        if title.is_some() || badge.is_some() {
            self.out.push_str("<div class=\"sl-card__head\">");
            if let Some(title) = title {
                let href = props.some("href");
                match &href {
                    Some(href) => {
                        self.anchor("sl-card__title", Some(href));
                        self.out.push('>');
                    }
                    None => self.out.push_str("<span class=\"sl-card__title\">"),
                }
                if let Some(icon) = props.some("icon").and_then(|name| card_icon(&name)) {
                    let _ = write!(self.out, "<span class=\"sl-card__icon\"><svg width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\">{icon}</svg></span>");
                }
                let _ = write!(self.out, "<span>{}{}</span>", escape(&title), if href.is_some() { " →" } else { "" });
                self.out.push_str(if href.is_some() { "</a>" } else { "</span>" });
            }
            if let Some(badge) = badge {
                self.badge(&badge, &props.tone("variant", "tone", "neutral"));
            }
            self.out.push_str("</div>");
        }
        self.block("<div class=\"sl-card__body\">", children, "</div></div>");
    }

    /// Every panel is written; the ones not chosen are hidden.
    fn tabs(&mut self, props: &Props, children: &[Node]) {
        let mut items = Vec::new();
        for child in flatten(children) {
            let (attributes, inner) = match child {
                Node::MdxJsxFlowElement(n) => (&n.attributes, &n.children),
                Node::MdxJsxTextElement(n) => (&n.attributes, &n.children),
                _ => continue,
            };
            if let Some(label) = self.props(attributes, line(child)).some("label") {
                items.push((label, inner));
            }
        }
        let key = props.some("syncKey");
        let chosen = key.as_ref().and_then(|k| self.cx.tabs.get(k));
        let active = chosen.and_then(|c| items.iter().position(|(label, _)| label == c)).unwrap_or(0);

        self.out.push_str("<div class=\"sl-tabs\"");
        if let Some(key) = key {
            let _ = write!(self.out, " data-sync=\"{}\"", escape(&key));
        }
        self.out.push_str("><div class=\"sl-tabs__bar\" role=\"tablist\">");
        for (i, (label, _)) in items.iter().enumerate() {
            let on = i == active;
            let class = if on { " active" } else { "" };
            let _ = write!(self.out, "<button type=\"button\" role=\"tab\" aria-selected=\"{on}\" class=\"sl-tabs__tab{class}\">{}</button>", escape(label));
        }
        self.out.push_str("</div>");
        for (i, (_, inner)) in items.iter().enumerate() {
            let hidden = if i == active { "" } else { " hidden" };
            let _ = write!(self.out, "<div class=\"sl-tabs__panel\" role=\"tabpanel\"{hidden}>");
            self.nodes(inner);
            self.out.push_str("</div>");
        }
        self.out.push_str("</div>");
    }

    fn metric(&mut self, props: &Props) {
        let tone = props.tone("variant", "tone", "neutral");
        let _ = write!(self.out, "<div class=\"mv-metric mv-metric--{}\"><div class=\"mv-metric__head\"><span class=\"mv-metric__label\">", escape(&tone));
        self.text(&props.text("label").unwrap_or_default());
        self.out.push_str("</span>");
        if let Some(status) = props.some("status") {
            self.badge(&status, &tone);
        }
        self.out.push_str("</div><div class=\"mv-metric__value\">");
        self.text(&props.text("value").unwrap_or_default());
        self.out.push_str("</div>");
        if let Some(target) = props.some("target") {
            let _ = write!(self.out, "<div class=\"mv-metric__target\"><strong>Target:</strong> {}</div>", escape(&target));
        }
        self.field("mv-metric__note", props.some("note"));
        self.out.push_str("</div>");
    }

    fn bar(&mut self, props: &Props) {
        let tone = escape(&props.tone("variant", "tone", "info"));
        let width = props.get("pct").and_then(Value::number).filter(|n| !n.is_nan()).unwrap_or(0.0).clamp(2.0, 100.0);
        let _ = write!(
            self.out,
            "<div><div class=\"mv-bar__head\"><span class=\"mv-bar__label\">{}</span><span class=\"mv-bar__val\">{}</span></div><div class=\"mv-bar__track\"><div class=\"mv-bar__fill mv-bar__fill--{tone}\" style=\"width:{width}%\"></div></div>",
            escape(&props.text("label").unwrap_or_default()),
            escape(&props.text("value").unwrap_or_default()),
        );
        self.field("mv-bar__note", props.some("note"));
        self.out.push_str("</div>");
    }

    fn key_anatomy(&mut self, props: &Props) {
        self.out.push_str("<div class=\"mv-key-anatomy\">");
        self.field("mv-key-anatomy__title", props.some("title"));
        self.out.push_str("<div class=\"mv-key-anatomy__parts\">");
        if let Some(Value::List(parts)) = props.get("parts") {
            for part in parts {
                let Value::Map(entries) = part else { continue };
                let part = Props(entries.clone());
                let _ = write!(self.out, "<div class=\"mv-key-part mv-key-part--{}\">", escape(&part.tone("variant", "tone", "neutral")));
                for (class, name) in [("mv-key-part__owner", "owner"), ("mv-key-part__field", "field")] {
                    self.field(class, Some(part.text(name).unwrap_or_default()));
                }
                self.field("mv-key-part__ex", part.some("example"));
                self.out.push_str("</div>");
            }
        }
        self.out.push_str("</div>");
        self.field("mv-key-anatomy__caption", props.some("caption"));
        self.out.push_str("</div>");
    }

    /// An HTML element written as JSX. Elements and attributes that could run
    /// code or load a page are left out.
    fn element(&mut self, name: &str, props: &Props, children: &[Node]) {
        const REFUSED: [&str; 12] = ["script", "style", "iframe", "object", "embed", "link", "meta", "base", "form", "frame", "frameset", "applet"];
        const VOID: [&str; 7] = ["br", "hr", "img", "input", "wbr", "col", "source"];
        if REFUSED.contains(&name.to_ascii_lowercase().as_str()) || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return;
        }
        let _ = write!(self.out, "<{name}");
        for (key, value) in &props.0 {
            let key = match key.as_str() {
                "className" => "class",
                "htmlFor" => "for",
                "strokeWidth" => "stroke-width",
                "strokeLinecap" => "stroke-linecap",
                "strokeLinejoin" => "stroke-linejoin",
                "textAnchor" => "text-anchor",
                "fontSize" => "font-size",
                other => other,
            };
            let safe_name = key.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b':'));
            if !safe_name || key.to_ascii_lowercase().starts_with("on") || key == "key" || key == "srcDoc" || key == "srcdoc" {
                continue;
            }
            let text = match value {
                Value::Bool(true) if key.starts_with("aria-") || key.starts_with("data-") => "true".to_string(),
                Value::Bool(true) => String::new(),
                Value::Map(rules) if key == "style" => css(rules),
                value => match value.text() {
                    Some(text) => text,
                    None => continue,
                },
            };
            let is_address = ["href", "src", "xlink:href", "xlinkHref", "action", "formAction", "poster"].contains(&key);
            let text = if is_address { safe_url(&text) } else { &text };
            let _ = write!(self.out, " {key}=\"{}\"", escape(text));
        }
        self.out.push('>');
        if !VOID.contains(&name) {
            self.nodes(children);
            let _ = write!(self.out, "</{name}>");
        }
    }
}

/// `{ marginTop: 4 }` as `margin-top:4px`.
fn css(rules: &[(String, Value)]) -> String {
    const PLAIN: [&str; 8] = ["opacity", "zIndex", "fontWeight", "lineHeight", "flex", "flexGrow", "order", "zoom"];
    let mut out = String::new();
    for (name, value) in rules {
        let Some(text) = value.text() else { continue };
        for c in name.chars() {
            if c.is_ascii_uppercase() {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
        }
        let unit = matches!(value, Value::Num(n) if *n != 0.0) && !PLAIN.contains(&name.as_str()) && !name.starts_with("--");
        let _ = write!(out, ":{}{};", text.replace(';', ""), if unit { "px" } else { "" });
    }
    out
}

/// The part of a code fence after its language.
#[derive(Default)]
struct Meta {
    title: Option<String>,
    frame: Option<String>,
    ins: Ranges,
    del: Ranges,
    mark: Ranges,
}

#[derive(Default)]
struct Ranges(Vec<(usize, usize)>);

impl Ranges {
    fn parse(spec: &str) -> Self {
        let bounds = |part: &str| {
            let (a, b) = part.split_once('-').unwrap_or((part, part));
            let (a, b) = (a.trim().parse::<usize>().ok()?, b.trim().parse::<usize>().ok()?);
            Some((a.min(b), a.max(b)))
        };
        Ranges(spec.split(',').filter_map(bounds).collect())
    }

    fn has(&self, n: usize) -> bool {
        self.0.iter().any(|(a, b)| (*a..=*b).contains(&n))
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Meta {
    fn parse(meta: &str) -> Meta {
        let mut out = Meta::default();
        let mut rest = meta.trim_start();
        while !rest.is_empty() {
            // A word is `name`, `name=value` or `{lines}`; quotes and braces may hold spaces.
            let name_len = rest.find(|c: char| c == '=' || c == '{' || c.is_whitespace()).unwrap_or(rest.len());
            let name = &rest[..name_len];
            let after = rest[name_len..].strip_prefix('=').unwrap_or(&rest[name_len..]);
            let close = match after.chars().next() {
                Some(q @ ('"' | '\'')) => after[1..].find(q),
                Some('{') => after[1..].find('}'),
                _ => None,
            };
            let (value, used) = match close {
                Some(end) => (&after[1..end + 1], end + 2),
                None => {
                    let end = after.find(char::is_whitespace).unwrap_or(after.len());
                    (&after[..end], end)
                }
            };
            match name {
                "title" if !value.is_empty() => out.title = Some(value.to_string()),
                "frame" if !value.is_empty() => out.frame = Some(value.to_string()),
                "ins" => out.ins = Ranges::parse(value),
                "del" => out.del = Ranges::parse(value),
                "" | "mark" => out.mark = Ranges::parse(value),
                _ => {}
            }
            rest = after[used..].trim_start();
        }
        out
    }
}

fn line(node: &Node) -> usize {
    node.position().map_or(0, |p| p.start.line)
}

fn shorten(src: &str) -> String {
    let src = src.trim().replace('\n', " ");
    if src.chars().count() > 60 { format!("{}…", src.chars().take(60).collect::<String>()) } else { src }
}

fn is_blank(node: &Node) -> bool {
    matches!(node, Node::Text(t) if t.value.trim().is_empty())
}

/// MDX drops the paragraph around text that is only JSX.
fn only_jsx(children: &[Node]) -> bool {
    let is_jsx = |n: &Node| matches!(n, Node::MdxJsxTextElement(_) | Node::MdxTextExpression(_));
    children.iter().any(is_jsx) && children.iter().all(|n| is_jsx(n) || is_blank(n))
}

/// Looks through the paragraphs that hold only JSX.
fn flatten(children: &[Node]) -> Vec<&Node> {
    children.iter().flat_map(|n| match n {
        Node::Paragraph(p) if only_jsx(&p.children) => p.children.iter().collect(),
        n => vec![n],
    }).collect()
}

fn plain_text(nodes: &[Node], out: &mut String) {
    for node in nodes {
        match node {
            Node::Text(t) => out.push_str(&t.value),
            Node::InlineCode(c) => out.push_str(&c.value),
            node => plain_text(node.children().map_or(&[], Vec::as_slice), out),
        }
    }
}

/// Resolves a link against the file it stands in, never above the root.
fn resolve(from: &str, href: &str) -> String {
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for part in href.split('/') {
        match part {
            "" | "." => {}
            ".." => { parts.pop(); }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

fn card_icon(name: &str) -> Option<&'static str> {
    Some(match name {
        "layers" => r#"<polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 17 12 22 22 17"/><polyline points="2 12 12 17 22 12"/>"#,
        "shield" => r#"<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/>"#,
        "terminal" => r#"<polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/>"#,
        "book" => r#"<path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z"/>"#,
        "check" => r#"<polyline points="20 6 9 17 4 12"/>"#,
        "rocket" => r#"<path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09z"/><path d="M12 15l-3-3a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.35 22.35 0 0 1-4 2z"/>"#,
        "setting" => r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.85 1 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>"#,
        "server" => r#"<rect x="2" y="2" width="20" height="8" rx="2"/><rect x="2" y="14" width="20" height="8" rx="2"/><line x1="6" y1="6" x2="6.01" y2="6"/><line x1="6" y1="18" x2="6.01" y2="18"/>"#,
        _ => return None,
    })
}
