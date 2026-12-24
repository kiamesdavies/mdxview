//! Splits a document into sections that can be parsed one at a time.
//!
//! The Markdown parser needs a few hundred bytes of memory per byte of source,
//! so parsing a whole file at once is what would cost the most. A cut is made
//! only where Markdown itself starts afresh: after a blank line, at the left
//! margin, outside code fences, raw HTML, JSX and expressions. If a cut still
//! lands inside a JSX element, the parser refuses the section and the caller
//! joins it to the next one, so a wrong guess costs time but not correctness.

use std::borrow::Cow;

/// A section and the number of lines before it.
#[derive(Debug, PartialEq)]
pub struct Chunk {
    pub start: usize,
    pub end: usize,
    pub line: usize,
}

const ASIDES: [&str; 4] = ["note", "tip", "caution", "danger"];
/// Marks an aside in a `.md` file, where JSX isn't available.
pub const ASIDE_OPEN: &str = "<!--mdxview:aside ";
pub const ASIDE_CLOSE: &str = "<!--/mdxview:aside-->";

/// Follows code fences from line to line.
#[derive(Default)]
struct Fence {
    open: Option<(u8, usize, bool)>,
    /// A fence inside a list or quote met text at the margin, so where it ends
    /// is no longer certain.
    lost: bool,
}

impl Fence {
    /// True when the line is part of a fenced block, its fences included.
    fn line(&mut self, line: &str) -> bool {
        let mut rest = line.trim();
        let mut nested = line.starts_with([' ', '\t']);
        while let Some(inner) = strip_container(rest, self.open.is_some()) {
            rest = inner;
            nested = true;
        }
        let mark = rest.bytes().next().unwrap_or(0);
        let run = rest.bytes().take_while(|b| *b == mark).count();
        let is_fence = matches!(mark, b'`' | b'~') && run >= 3;
        match self.open {
            Some((open_mark, open_run, open_nested)) => {
                if is_fence && mark == open_mark && run >= open_run && rest.len() == run {
                    self.open = None;
                } else if open_nested && !nested && !rest.is_empty() {
                    self.lost = true;
                }
                true
            }
            None if is_fence && !(mark == b'`' && rest[run..].contains('`')) => {
                self.open = Some((mark, run, nested));
                true
            }
            None => false,
        }
    }
}

/// Removes one leading `>` or, outside a fence, one list marker.
fn strip_container(line: &str, in_fence: bool) -> Option<&str> {
    if let Some(rest) = line.strip_prefix('>') {
        return Some(rest.trim_start());
    }
    if in_fence {
        return None;
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let after = if digits > 0 { line[digits..].strip_prefix(['.', ')']) } else { line.strip_prefix(['-', '*', '+']) }?;
    after.starts_with(' ').then(|| after.trim_start())
}

/// Follows JSX tags and `{...}` expressions from line to line.
#[derive(Default)]
struct Jsx {
    depth: usize,
    tag: bool,
    closing: bool,
    braces: usize,
    quote: Option<u8>,
}

impl Jsx {
    fn line(&mut self, line: &str) {
        let b = line.as_bytes();
        let mut i = 0;
        while i < b.len() {
            let c = b[i];
            if let Some(q) = self.quote {
                if c == b'\\' && self.braces > 0 {
                    i += 1;
                } else if c == q {
                    self.quote = None;
                }
            } else if self.braces > 0 || self.tag {
                match c {
                    b'"' | b'\'' => self.quote = Some(c),
                    b'`' if self.braces > 0 => self.quote = Some(c),
                    b'{' => self.braces += 1,
                    b'}' => self.braces = self.braces.saturating_sub(1),
                    b'>' if self.braces == 0 => {
                        self.tag = false;
                        if self.closing {
                            self.depth = self.depth.saturating_sub(1);
                        } else if i == 0 || b[i - 1] != b'/' {
                            self.depth += 1;
                        }
                    }
                    _ => {}
                }
            } else {
                match c {
                    b'\\' => i += 1,
                    b'`' => {
                        let run = b[i..].iter().take_while(|x| **x == b'`').count();
                        let after = i + run;
                        i = after + end_of_code(&b[after..], run).unwrap_or(0) - 1;
                    }
                    b'{' => self.braces = 1,
                    b'<' => {
                        let next = b.get(i + 1).copied().unwrap_or(0);
                        if next == b'/' || next == b'>' || next == b'_' || next == b'$' || next.is_ascii_alphabetic() {
                            self.tag = true;
                            self.closing = next == b'/';
                        }
                    }
                    _ => {}
                }
            }
            i += 1;
        }
    }

    fn outside(&self) -> bool {
        self.depth == 0 && !self.tag && self.braces == 0 && self.quote.is_none()
    }
}

/// Where a code span opened by `run` backticks ends.
fn end_of_code(b: &[u8], run: usize) -> Option<usize> {
    let mut i = 0;
    while i < b.len() {
        let len = b[i..].iter().take_while(|x| **x == b'`').count();
        if len == run {
            return Some(i + len);
        }
        i += len.max(1);
    }
    None
}

/// Raw HTML in `.md` files that may hold blank lines, and what ends it.
fn html_end(line: &str) -> Option<&'static str> {
    let line = line.trim_start().to_ascii_lowercase();
    let pairs = [("<!--", "-->"), ("<script", "</script>"), ("<pre", "</pre>"), ("<style", "</style>"), ("<textarea", "</textarea>"), ("<?", "?>"), ("<![cdata[", "]]>")];
    let (_, end) = pairs.into_iter().find(|(open, _)| line.starts_with(open))?;
    (!line.contains(end)).then_some(end)
}

/// Splits `src` into sections of at least `target` bytes each, bar the last.
pub fn split(src: &str, mdx: bool, target: usize) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    let (mut fence, mut jsx, mut html) = (Fence::default(), Jsx::default(), None::<&str>);
    let (mut start, mut start_line, mut at, mut after_blank) = (0, 0, 0, false);

    for (number, line) in src.split_inclusive('\n').enumerate() {
        let blank = line.trim().is_empty();
        let starts_afresh = !blank && !line.starts_with([' ', '\t', '-', '*', '+']) && !line.starts_with(|c: char| c.is_ascii_digit());
        if after_blank && starts_afresh && at - start >= target && fence.open.is_none() && !fence.lost && jsx.outside() && html.is_none() {
            chunks.push(Chunk { start, end: at, line: start_line });
            (start, start_line) = (at, number);
        }
        if let Some(end) = html {
            if line.to_ascii_lowercase().contains(end) {
                html = None;
            }
        } else if !fence.line(line) {
            if mdx {
                jsx.line(line);
            } else {
                html = html_end(line);
            }
        }
        after_blank = blank;
        at += line.len();
    }
    if start < src.len() {
        chunks.push(Chunk { start, end: src.len(), line: start_line });
    }
    chunks
}

/// Every link and footnote definition line, so that sections which use one
/// defined elsewhere can still be parsed alone.
pub fn definitions(src: &str) -> String {
    let mut out = String::new();
    let mut fence = Fence::default();
    for line in src.lines() {
        if fence.line(line) {
            continue;
        }
        let trimmed = line.trim_start();
        let Some(rest) = trimmed.strip_prefix('[') else { continue };
        let Some(close) = rest.find("]:") else { continue };
        if line.len() - trimmed.len() > 3 || close == 0 || rest[..close].contains(['[', ']']) {
            continue;
        }
        if rest.starts_with('^') {
            out.push_str(&format!("\n[{}]: x\n", &rest[..close]));
        } else {
            out.push_str(&format!("\n{trimmed}\n"));
        }
    }
    out
}

/// Turns `:::note[Title]` blocks into `<Aside>` elements, or into comments the
/// renderer knows in `.md` files. Line numbers stay the same.
pub fn asides(src: &str, mdx: bool) -> Cow<'_, str> {
    if !src.lines().any(|l| l.trim_start().starts_with(":::")) {
        return Cow::Borrowed(src);
    }
    let close = if mdx { "</Aside>" } else { ASIDE_CLOSE };
    let mut out = String::with_capacity(src.len() + 256);
    let mut fence = Fence::default();
    let mut open = 0;
    for line in src.split_inclusive('\n') {
        let body = line.trim();
        let indent = &line[..line.len() - line.trim_start().len()];
        let ending = &line[line.trim_end_matches(['\r', '\n']).len()..];
        if fence.line(line) || !body.starts_with(":::") {
            out.push_str(line);
            continue;
        }
        let rest = body.trim_start_matches(':').trim_start();
        let name_len = rest.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(rest.len());
        let kind = rest[..name_len].to_ascii_lowercase();
        if rest.is_empty() && open > 0 {
            open -= 1;
            out.push_str(&format!("{indent}{close}{ending}"));
        } else if ASIDES.contains(&kind.as_str()) {
            open += 1;
            let title = rest[name_len..].strip_prefix('[').and_then(|t| t.rfind(']').map(|end| &t[..end])).unwrap_or("");
            let title = title.replace(['`', '*'], "").replace('&', "&amp;").replace('"', "&quot;").replace("--", "&#45;&#45;");
            if mdx {
                out.push_str(&format!("{indent}<Aside type=\"{kind}\" title=\"{title}\">{ending}"));
            } else {
                out.push_str(&format!("{indent}{ASIDE_OPEN}{kind} {title}-->{ending}"));
            }
        } else {
            out.push_str(line);
        }
    }
    for _ in 0..open {
        out.push_str(&format!("\n\n{close}\n"));
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieces(src: &str, mdx: bool) -> Vec<&str> {
        split(src, mdx, 1).into_iter().map(|c| &src[c.start..c.end]).collect()
    }

    #[test]
    fn sections_are_cut_when_markdown_starts_afresh() {
        let src = "# A\n\nOne.\n\n- x\n\n  still x\n\n- y\n\nTwo.\n";
        assert_eq!(pieces(src, true), ["# A\n\n", "One.\n\n- x\n\n  still x\n\n- y\n\n", "Two.\n"]);
        assert_eq!(split(src, true, 1)[2].line, 10);
    }

    #[test]
    fn nothing_is_cut_when_inside_a_fence_tag_or_expression() {
        for src in [
            "```md\n\n# not a heading\n\n```\n",
            "- a\n\n  ```md\n  x\n\n  # y\n\n  z\n  ```\n",
            "<Card\n\ntitle=\"a > b\"\n\n>\n\ntext\n\n</Card>\n",
            "<Tabs>\n\n<TabItem label=\"`x\">\n\ntext\n\n</TabItem>\n\nmore\n\n</Tabs>\n",
            "{/*\n\ncomment\n\n*/}\n",
        ] {
            assert_eq!(pieces(src, true), [src], "{src}");
        }
        assert_eq!(pieces("<!--\n\n# hidden\n\n-->\n", false).len(), 1);
    }

    #[test]
    fn a_tag_in_code_is_ignored_when_counting_elements() {
        assert_eq!(pieces("Use `<Card>` and \\<b.\n\nNext.\n", true).len(), 2);
    }

    #[test]
    fn asides_keep_their_line_numbers_when_rewritten() {
        let src = ":::note[Read \"this\"]\nBody\n:::\n\n```\n:::tip\n```\n";
        let out = asides(src, true);
        assert_eq!(out, "<Aside type=\"note\" title=\"Read &quot;this&quot;\">\nBody\n</Aside>\n\n```\n:::tip\n```\n");
        assert!(asides(src, false).starts_with("<!--mdxview:aside note Read"));
    }

    #[test]
    fn definitions_are_collected_when_outside_code() {
        assert_eq!(definitions("[a]: https://x.test\n[^1]: Note\n```\n[b]: no\n```\n"), "\n[a]: https://x.test\n\n[^1]: x\n");
    }
}
