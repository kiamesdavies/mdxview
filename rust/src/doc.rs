//! Converts one document: frontmatter, sections, then diagrams.

use crate::chunk::{self, Chunk};
use crate::diagram;
use crate::render::{Context, Heading, Renderer};
use markdown::{mdast::Node, message::{Message, Place}, to_mdast, Constructs, MdxSignal, ParseOptions};
use yaml_rust2::{Yaml, YamlLoader};

/// Sections grow to at least this many bytes. Larger ones use more memory;
/// smaller ones only add overhead.
const SECTION: usize = 4096;

pub struct Problem {
    pub message: String,
    pub line: usize,
    pub column: usize,
    pub snippet: String,
}

pub struct Doc {
    pub title: Option<String>,
    pub frontmatter: Vec<(String, String)>,
    pub headings: Vec<Heading>,
    pub html: String,
    /// Set when the file couldn't be parsed to its end. `html` then holds
    /// everything before the fault.
    pub problem: Option<Problem>,
}

pub fn convert(src: &str, mdx: bool, cx: &Context) -> Doc {
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let (yaml, body_at) = frontmatter(src);
    let (frontmatter, mut title) = yaml.map(read_yaml).unwrap_or_default();
    let front_lines = src[..body_at].matches('\n').count();
    let body = chunk::asides(&src[body_at..], mdx);

    let mut page = Renderer::new(cx, mdx, body.len() * 2);
    let options = options(mdx);
    let definitions = chunk::definitions(&body);
    let fault = Sections { mdx, options: &options, definitions: &definitions }.render(&body, front_lines, SECTION, &mut page);
    page.finish();
    let problem = fault.map(|(message, line, column)| Problem { message, line, column, snippet: snippet(src, line) });

    if title.is_none() {
        title = page.headings.iter().find(|h| h.depth == 1).map(|h| h.text.clone());
    }
    let html = diagram::place(page.out, page.diagrams);
    Doc { title, frontmatter, headings: page.headings, html, problem }
}

struct Sections<'a> {
    mdx: bool,
    options: &'a ParseOptions,
    definitions: &'a str,
}

impl Sections<'_> {
    /// Renders `body` a section at a time. Returns the reason, line and column
    /// if it has to stop early.
    fn render(&self, body: &str, lines_before: usize, size: usize, page: &mut Renderer) -> Option<(String, usize, usize)> {
        let chunks = chunk::split(body, self.mdx, size);
        let mut at = 0;
        while at < chunks.len() {
            // A section the parser refuses may have been cut inside an element,
            // so try again with the next one joined on, then two more, then four.
            let mut take = 1;
            loop {
                let last = (at + take).min(chunks.len());
                let Chunk { start, line, .. } = chunks[at];
                let own = &body[start..chunks[last - 1].end];
                match self.parse(own) {
                    Ok(tree) => {
                        page.first_line = lines_before + line;
                        page.section(&tree, own.len());
                        at = last;
                        break;
                    }
                    Err(_) if last < chunks.len() => take *= 2,
                    Err(message) => {
                        let (row, column) = match message.place.as_deref() {
                            Some(Place::Point(p)) => (p.line, p.column),
                            Some(Place::Position(p)) => (p.start.line, p.start.column),
                            None => (1, 1),
                        };
                        // Show what stands before the fault, in the smallest sections.
                        if size > 1 {
                            self.render(own, lines_before + line, 1, page);
                        }
                        return Some((message.reason, lines_before + line + row, column));
                    }
                }
            }
        }
        None
    }

    fn parse(&self, own: &str) -> Result<Node, Message> {
        if self.definitions.is_empty() {
            to_mdast(own, self.options)
        } else {
            to_mdast(&format!("{own}\n{}", self.definitions), self.options)
        }
    }
}

fn options(mdx: bool) -> ParseOptions {
    if !mdx {
        return ParseOptions::gfm();
    }
    let gfm = Constructs {
        gfm_autolink_literal: true,
        gfm_footnote_definition: true,
        gfm_label_start_footnote: true,
        gfm_strikethrough: true,
        gfm_table: true,
        gfm_task_list_item: true,
        ..Constructs::mdx()
    };
    ParseOptions {
        constructs: gfm,
        // Imports and exports show nothing, so finding where they end is enough.
        mdx_esm_parse: Some(Box::new(|src| {
            let depth = src.bytes().fold(0i32, |d, b| d + i32::from(matches!(b, b'{' | b'(' | b'[')) - i32::from(matches!(b, b'}' | b')' | b']')));
            if depth > 0 { MdxSignal::Eof("Unclosed bracket in import or export".into(), Box::new("mdxview".into()), Box::new("esm".into())) } else { MdxSignal::Ok }
        })),
        ..ParseOptions::gfm()
    }
}

/// The YAML between the opening `---` lines, and where the body starts.
fn frontmatter(src: &str) -> (Option<&str>, usize) {
    let mut lines = src.split_inclusive('\n');
    let Some(first) = lines.next().filter(|l| l.trim_end_matches(['\r', '\n']) == "---") else { return (None, 0) };
    let mut at = first.len();
    for line in lines {
        if line.trim_end_matches(['\r', '\n']) == "---" {
            return (Some(&src[first.len()..at]), at + line.len());
        }
        at += line.len();
    }
    (None, 0)
}

fn read_yaml(src: &str) -> (Vec<(String, String)>, Option<String>) {
    let Ok(docs) = YamlLoader::load_from_str(src) else {
        return (vec![("error".into(), "Invalid YAML frontmatter".into())], None);
    };
    let Some(Yaml::Hash(entries)) = docs.into_iter().next() else { return Default::default() };
    let title = entries.get(&Yaml::String("title".into())).and_then(|t| t.as_str()).filter(|t| !t.is_empty()).map(String::from);
    (entries.iter().map(|(k, v)| (yaml_text(k), yaml_text(v))).collect(), title)
}

fn yaml_text(value: &Yaml) -> String {
    match value {
        Yaml::String(s) => s.clone(),
        Yaml::Integer(n) => n.to_string(),
        Yaml::Real(n) => n.parse::<f64>().map_or_else(|_| n.clone(), |n| n.to_string()),
        Yaml::Boolean(b) => b.to_string(),
        Yaml::Array(items) => items.iter().map(yaml_text).collect::<Vec<_>>().join(", "),
        Yaml::Hash(entries) => entries.iter().map(|(k, v)| format!("{}: {}", yaml_text(k), yaml_text(v))).collect::<Vec<_>>().join(" · "),
        _ => "null".into(),
    }
}

/// The lines around a fault, with a mark on the one at fault.
fn snippet(src: &str, line: usize) -> String {
    let first = line.saturating_sub(3).max(1);
    src.lines()
        .enumerate()
        .skip(first - 1)
        .take(line + 4 - first)
        .map(|(i, text)| format!("{} {:>4} | {text}\n", if i + 1 == line { '>' } else { ' ' }, i + 1))
        .collect()
}
