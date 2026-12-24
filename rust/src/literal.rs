//! Reads the JavaScript literals allowed inside `{...}`: strings, numbers,
//! booleans, null, arrays and objects. Anything that would need running, such
//! as a variable, call or sum, is refused.

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// `null`, `undefined`, or an expression holding only a comment.
    Nothing,
    Bool(bool),
    Num(f64),
    Str(String),
    List(Vec<Value>),
    Map(Vec<(String, Value)>),
}

impl Value {
    /// What JSX would show for this value; `None` where it shows nothing.
    pub fn text(&self) -> Option<String> {
        match self {
            Value::Str(s) => Some(s.clone()),
            Value::Num(n) => Some(format!("{n}")),
            Value::List(items) => Some(items.iter().filter_map(Value::text).collect()),
            _ => None,
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Value::Nothing => false,
            Value::Bool(b) => *b,
            Value::Num(n) => *n != 0.0 && !n.is_nan(),
            Value::Str(s) => !s.is_empty(),
            _ => true,
        }
    }

    pub fn number(&self) -> Option<f64> {
        match self {
            Value::Num(n) => Some(*n),
            Value::Str(s) => s.trim().parse().ok(),
            _ => None,
        }
    }
}

/// Parses the source between the braces. `None` means it isn't a literal.
pub fn parse(src: &str) -> Option<Value> {
    let mut p = Parser { src, at: 0, depth: 0 };
    p.space();
    if p.at == src.len() {
        return Some(Value::Nothing);
    }
    let value = p.value()?;
    p.space();
    (p.at == src.len()).then_some(value)
}

const MAX_DEPTH: usize = 64;

struct Parser<'a> {
    src: &'a str,
    at: usize,
    depth: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.src[self.at..].chars().next()
    }

    fn next(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.at += c.len_utf8();
        Some(c)
    }

    fn eat(&mut self, c: char) -> bool {
        let hit = self.peek() == Some(c);
        if hit {
            self.at += c.len_utf8();
        }
        hit
    }

    /// Skips white space and comments.
    fn space(&mut self) {
        loop {
            let rest = &self.src[self.at..];
            let trimmed = rest.trim_start();
            self.at += rest.len() - trimmed.len();
            let end = if trimmed.starts_with("//") {
                trimmed.find('\n')
            } else if trimmed.starts_with("/*") {
                trimmed.find("*/").map(|i| i + 2)
            } else {
                return;
            };
            self.at += end.unwrap_or(trimmed.len());
        }
    }

    fn value(&mut self) -> Option<Value> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return None;
        }
        self.space();
        let value = match self.peek()? {
            '"' | '\'' | '`' => Value::Str(self.string()?),
            '[' => self.list()?,
            '{' => self.map()?,
            '-' => {
                self.next();
                self.space();
                Value::Num(-self.num()?)
            }
            c if c.is_ascii_digit() || c == '.' => Value::Num(self.num()?),
            _ => match self.word()?.as_str() {
                "true" => Value::Bool(true),
                "false" => Value::Bool(false),
                "null" | "undefined" => Value::Nothing,
                _ => return None,
            },
        };
        self.depth -= 1;
        Some(value)
    }

    fn word(&mut self) -> Option<String> {
        let rest = &self.src[self.at..];
        let len = rest.find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '$')).unwrap_or(rest.len());
        self.at += len;
        (len > 0).then(|| rest[..len].to_string())
    }

    fn num(&mut self) -> Option<f64> {
        let rest = &self.src[self.at..];
        let bytes = rest.as_bytes();
        let mut len = 0;
        while len < bytes.len() {
            let exponent_sign = matches!(bytes[len], b'+' | b'-') && len > 0 && matches!(bytes[len - 1], b'e' | b'E');
            if !(bytes[len].is_ascii_digit() || matches!(bytes[len], b'.' | b'e' | b'E' | b'_') || exponent_sign) {
                break;
            }
            len += 1;
        }
        self.at += len;
        rest[..len].replace('_', "").parse().ok()
    }

    fn string(&mut self) -> Option<String> {
        let quote = self.next()?;
        let mut out = String::new();
        loop {
            match self.next()? {
                c if c == quote => return Some(out),
                '$' if quote == '`' && self.peek() == Some('{') => return None,
                '\n' if quote != '`' => return None,
                '\\' => match self.next()? {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    'r' => out.push('\r'),
                    '\n' => {}
                    'x' => out.push(self.hex(2)?),
                    'u' if self.eat('{') => {
                        let len = self.src[self.at..].find('}')?;
                        let c = self.hex(len)?;
                        self.eat('}');
                        out.push(c);
                    }
                    'u' => out.push(self.hex(4)?),
                    c => out.push(c),
                },
                c => out.push(c),
            }
        }
    }

    fn hex(&mut self, len: usize) -> Option<char> {
        let digits = self.src.get(self.at..self.at + len)?;
        self.at += len;
        char::from_u32(u32::from_str_radix(digits, 16).ok()?)
    }

    fn list(&mut self) -> Option<Value> {
        self.next();
        let mut items = Vec::new();
        loop {
            self.space();
            if self.eat(']') {
                return Some(Value::List(items));
            }
            items.push(self.value()?);
            self.space();
            if !self.eat(',') && self.peek() != Some(']') {
                return None;
            }
        }
    }

    fn map(&mut self) -> Option<Value> {
        self.next();
        let mut entries = Vec::new();
        loop {
            self.space();
            if self.eat('}') {
                return Some(Value::Map(entries));
            }
            let key = match self.peek()? {
                '"' | '\'' => self.string()?,
                _ => self.word()?,
            };
            self.space();
            if !self.eat(':') {
                return None;
            }
            entries.push((key, self.value()?));
            self.space();
            if !self.eat(',') && self.peek() != Some('}') {
                return None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(src: &str) -> String {
        parse(src).and_then(|v| v.text()).unwrap()
    }

    #[test]
    fn every_literal_kind_is_read_when_it_is_plain_data() {
        let entries = [
            ("owner", Value::Str("app".into())),
            ("field", Value::Str("id".into())),
            ("ok", Value::Bool(true)),
            ("n", Value::Num(-1.5)),
            ("none", Value::Nothing),
        ];
        let expected = Value::List(vec![Value::Map(entries.map(|(k, v)| (k.to_string(), v)).to_vec())]);
        assert_eq!(parse("[{ owner: 'app', \"field\": \"id\", ok: true, n: -1.50, none: null }, /* c */ ]"), Some(expected));
    }

    #[test]
    fn text_matches_javascript_when_shown() {
        assert_eq!(text("42"), "42");
        assert_eq!(text("1.50"), "1.5");
        assert_eq!(text(r#""a\n\u00e9\x41\u{1F600}\"""#), "a\né A\u{1F600}\"".replace(' ', ""));
        assert_eq!(text("`two\nlines`"), "two\nlines");
        assert_eq!(parse("/* only a comment */"), Some(Value::Nothing));
    }

    #[test]
    fn code_is_refused_when_it_would_need_running() {
        for src in ["total", "a.b", "1 + 1", "f()", "`${x}`", "[x]", "{a}", "{...a}", "() => 1", "'open", "[1", "<b/>"] {
            assert_eq!(parse(src), None, "{src}");
        }
        assert_eq!(parse(&"[".repeat(100_000)), None);
    }
}
