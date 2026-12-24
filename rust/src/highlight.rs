//! A small syntax highlighter. It writes the class names highlight.js uses, so
//! the shared stylesheet colours both, and keeps no grammar in memory.

use crate::html::escape_into;

struct Lang {
    line_comments: &'static [&'static str],
    block_comment: Option<(&'static str, &'static str)>,
    quotes: &'static [u8],
    /// Quotes whose strings may run over several lines.
    long_quotes: &'static [u8],
    keywords: &'static [&'static str],
    literals: &'static [&'static str],
    built_ins: &'static [&'static str],
    any_case: bool,
    /// `name:` or `"name":` is a key.
    keys: bool,
    /// `name(` is a function.
    calls: bool,
    /// `Name` is a type.
    types: bool,
    /// `$name` is a variable.
    dollars: bool,
}

const PLAIN: Lang = Lang {
    line_comments: &[], block_comment: None, quotes: b"\"'", long_quotes: b"", keywords: &[], literals: &["true", "false", "null"],
    built_ins: &[], any_case: false, keys: false, calls: false, types: false, dollars: false,
};
const C_BLOCK: Option<(&str, &str)> = Some(("/*", "*/"));

const JSON: Lang = Lang { line_comments: &["//"], block_comment: C_BLOCK, quotes: b"\"", keys: true, ..PLAIN };
const SCRIPT: Lang = Lang {
    line_comments: &["//"], block_comment: C_BLOCK, quotes: b"\"'`", long_quotes: b"`", keys: true, calls: true, types: true,
    keywords: &["as", "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "declare", "default", "delete", "do", "else", "enum", "export", "extends", "finally", "for", "from", "function", "get", "if", "implements", "import", "in", "infer", "instanceof", "interface", "is", "keyof", "let", "namespace", "new", "of", "private", "protected", "public", "readonly", "return", "satisfies", "set", "static", "super", "switch", "this", "throw", "try", "type", "typeof", "var", "void", "while", "with", "yield"],
    literals: &["true", "false", "null", "undefined", "NaN", "Infinity"],
    built_ins: &["any", "bigint", "boolean", "console", "never", "number", "object", "string", "symbol", "unknown"],
    ..PLAIN
};
const RUST: Lang = Lang {
    line_comments: &["//"], block_comment: C_BLOCK, quotes: b"\"", long_quotes: b"\"", calls: true, types: true,
    keywords: &["as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "type", "unsafe", "use", "where", "while"],
    literals: &["true", "false", "None", "Some", "Ok", "Err"],
    built_ins: &["bool", "char", "f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "str", "u8", "u16", "u32", "u64", "u128", "usize"],
    ..PLAIN
};
const SQL: Lang = Lang {
    line_comments: &["--"], block_comment: C_BLOCK, long_quotes: b"'", any_case: true,
    keywords: &["add", "after", "all", "alter", "always", "and", "any", "as", "asc", "before", "begin", "between", "by", "cascade", "case", "cast", "check", "collate", "column", "commit", "conflict", "constraint", "create", "cross", "current", "current_date", "current_timestamp", "current_user", "declare", "default", "deferrable", "deferred", "delete", "desc", "distinct", "do", "drop", "each", "else", "end", "escape", "except", "exclude", "execute", "exists", "extension", "fetch", "filter", "first", "following", "for", "foreign", "from", "full", "function", "generated", "grant", "group", "having", "identity", "if", "immutable", "in", "index", "initially", "inner", "insert", "instead", "intersect", "into", "is", "join", "key", "language", "last", "lateral", "left", "like", "ilike", "limit", "local", "lock", "locked", "materialized", "natural", "no", "not", "nothing", "notify", "nowait", "of", "offset", "on", "only", "or", "order", "outer", "over", "partial", "partition", "policy", "preceding", "primary", "procedure", "range", "references", "release", "rename", "replace", "restrict", "return", "returning", "returns", "revoke", "right", "rollback", "row", "rows", "savepoint", "schema", "security", "select", "sequence", "session", "set", "share", "similar", "skip", "stable", "start", "stored", "table", "temporary", "then", "to", "transaction", "trigger", "truncate", "unbounded", "union", "unique", "unlogged", "update", "using", "values", "view", "volatile", "when", "where", "window", "with", "without"],
    literals: &["true", "false", "null", "unknown"],
    built_ins: &["array", "bigint", "bigserial", "boolean", "bytea", "char", "date", "decimal", "double", "float", "inet", "int", "integer", "interval", "json", "jsonb", "numeric", "precision", "real", "serial", "smallint", "text", "time", "timestamp", "timestamptz", "uuid", "varchar", "varying", "zone", "coalesce", "count", "greatest", "least", "lower", "max", "min", "now", "nullif", "sum", "upper", "avg", "row_number"],
    ..PLAIN
};
const YAML: Lang = Lang { line_comments: &["#"], keys: true, literals: &["true", "false", "null", "yes", "no", "on", "off"], ..PLAIN };
const TOML: Lang = Lang { line_comments: &["#"], literals: &["true", "false"], ..PLAIN };
const SHELL: Lang = Lang {
    line_comments: &["#"], long_quotes: b"\"'", dollars: true,
    keywords: &["if", "then", "else", "elif", "fi", "for", "while", "until", "in", "do", "done", "case", "esac", "function", "select"],
    literals: &["true", "false"],
    built_ins: &["alias", "bg", "bind", "break", "cat", "cd", "chmod", "chown", "command", "continue", "cp", "curl", "cut", "date", "declare", "echo", "eval", "exec", "exit", "export", "find", "git", "grep", "head", "kill", "let", "ln", "local", "ls", "mkdir", "mktemp", "mv", "printf", "ps", "pwd", "read", "readonly", "return", "rm", "sed", "set", "shift", "sleep", "sort", "source", "sudo", "tail", "tee", "test", "touch", "tr", "trap", "type", "ulimit", "unset", "wait", "wc", "which", "xargs"],
    ..PLAIN
};
const PYTHON: Lang = Lang {
    line_comments: &["#"], calls: true, types: true,
    keywords: &["and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "match", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield"],
    literals: &["True", "False", "None"],
    built_ins: &["bool", "bytes", "dict", "enumerate", "float", "int", "isinstance", "len", "list", "map", "max", "min", "object", "open", "print", "range", "set", "sorted", "str", "sum", "super", "tuple", "type", "zip"],
    ..PLAIN
};
const LUA: Lang = Lang {
    line_comments: &["--"], block_comment: Some(("--[[", "]]")), calls: true,
    keywords: &["and", "break", "do", "else", "elseif", "end", "for", "function", "goto", "if", "in", "local", "not", "or", "repeat", "return", "then", "until", "while"],
    literals: &["true", "false", "nil"],
    built_ins: &["assert", "error", "ipairs", "math", "next", "pairs", "pcall", "print", "redis", "require", "select", "string", "table", "tonumber", "tostring", "type", "unpack"],
    ..PLAIN
};
/// C, C++, Go, Java, Kotlin, Swift, C#, PHP and other languages with braces.
const BRACES: Lang = Lang {
    line_comments: &["//"], block_comment: C_BLOCK, long_quotes: b"`", quotes: b"\"'`", calls: true, types: true,
    keywords: &["abstract", "as", "auto", "break", "case", "catch", "chan", "class", "const", "constexpr", "continue", "default", "defer", "delete", "do", "else", "enum", "explicit", "extends", "extern", "final", "finally", "for", "func", "fun", "function", "go", "goto", "guard", "if", "implements", "import", "in", "init", "inline", "interface", "internal", "let", "map", "namespace", "new", "noexcept", "operator", "override", "package", "private", "protected", "protocol", "public", "range", "return", "self", "sizeof", "static", "struct", "super", "switch", "template", "this", "throw", "throws", "try", "type", "typedef", "typename", "union", "using", "val", "var", "virtual", "volatile", "when", "where", "while"],
    literals: &["true", "false", "null", "nil", "nullptr"],
    built_ins: &["bool", "byte", "char", "double", "error", "float", "int", "int32", "int64", "long", "short", "signed", "size_t", "string", "uint", "uint32", "uint64", "uint8", "unsigned", "void"],
    ..PLAIN
};

fn lang(name: &str) -> Option<&'static Lang> {
    Some(match name {
        "json" | "jsonc" | "json5" => &JSON,
        "js" | "jsx" | "ts" | "tsx" | "mjs" | "cjs" | "mts" | "cts" | "javascript" | "typescript" => &SCRIPT,
        "rust" | "rs" => &RUST,
        "sql" => &SQL,
        "yaml" | "yml" => &YAML,
        "toml" | "ini" => &TOML,
        "bash" | "sh" | "zsh" | "shell" | "console" => &SHELL,
        "python" | "py" => &PYTHON,
        "lua" => &LUA,
        "c" | "h" | "cpp" | "c++" | "cc" | "hpp" | "go" | "golang" | "java" | "kotlin" | "kt" | "swift" | "csharp" | "cs" | "php" | "objectivec" => &BRACES,
        _ => return None,
    })
}

/// Collects coloured text, one string of HTML for each line of code.
struct Lines(Vec<String>);

impl Lines {
    fn push(&mut self, class: &str, text: &str) {
        for (i, part) in text.split('\n').enumerate() {
            if i > 0 {
                self.0.push(String::new());
            }
            let line = self.0.last_mut().unwrap();
            if part.is_empty() {
                continue;
            }
            if class.is_empty() {
                escape_into(part, line);
            } else {
                line.push_str("<span class=\"hljs-");
                line.push_str(class);
                line.push_str("\">");
                escape_into(part, line);
                line.push_str("</span>");
            }
        }
    }
}

/// Returns each line of `code` as HTML, or `None` for a language it doesn't know.
pub fn highlight(code: &str, language: &str) -> Option<Vec<String>> {
    let mut out = Lines(vec![String::new()]);
    if language == "diff" || language == "patch" {
        diff(code, &mut out);
    } else {
        tokens(code, lang(language)?, &mut out);
    }
    Some(out.0)
}

fn diff(code: &str, out: &mut Lines) {
    for (i, line) in code.split('\n').enumerate() {
        if i > 0 {
            out.push("", "\n");
        }
        let class = match line.as_bytes().first() {
            _ if line.starts_with("+++") || line.starts_with("---") => "comment",
            Some(b'@') => "meta",
            Some(b'+') => "addition",
            Some(b'-') => "deletion",
            _ => "",
        };
        out.push(class, line);
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn tokens(code: &str, lang: &Lang, out: &mut Lines) {
    let bytes = code.as_bytes();
    let (mut at, mut plain) = (0, 0);
    while at < code.len() {
        let rest = &code[at..];
        let c = rest.chars().next().unwrap();
        let previous = code[..at].chars().next_back();
        let (class, len) = if let Some(len) = comment(rest, lang, previous) {
            ("comment", len)
        } else if c.is_ascii() && lang.quotes.contains(&(c as u8)) {
            let len = string(rest, lang.long_quotes.contains(&(c as u8)));
            let is_key = lang.keys && rest[len..].trim_start_matches(' ').starts_with(':');
            (if is_key { "attr" } else { "string" }, len)
        } else if lang.dollars && c == '$' {
            let name = rest[1..].find(|c: char| !is_word(c)).unwrap_or(rest.len() - 1);
            ("", name + 1)
        } else if c.is_ascii_digit() {
            let len = rest.find(|c: char| !(is_word(c) || c == '.')).unwrap_or(rest.len());
            ("number", rest[..len].trim_end_matches('.').len())
        } else if is_word(c) {
            let len = word_len(rest, lang);
            (classify(&rest[..len], &rest[len..], previous, lang), len)
        } else {
            ("", c.len_utf8())
        };
        if class.is_empty() {
            at += len;
            continue;
        }
        out.push("", &code[plain..at]);
        out.push(class, &code[at..at + len]);
        at += len;
        plain = at;
    }
    debug_assert!(at == bytes.len());
    out.push("", &code[plain..]);
}

/// YAML keys and shell words may hold dashes.
fn word_len(rest: &str, lang: &Lang) -> usize {
    let dashes = lang.dollars || std::ptr::eq(lang, &YAML) || std::ptr::eq(lang, &TOML);
    rest.find(|c: char| !(is_word(c) || (dashes && c == '-'))).unwrap_or(rest.len())
}

fn comment(rest: &str, lang: &Lang, previous: Option<char>) -> Option<usize> {
    if let Some((open, close)) = lang.block_comment {
        if rest.starts_with(open) {
            return Some(rest[open.len()..].find(close).map_or(rest.len(), |i| open.len() + i + close.len()));
        }
    }
    let mark = lang.line_comments.iter().find(|m| rest.starts_with(**m))?;
    // `#` opens a comment only at the start of a word, and `//` not in a URL.
    let opens = match *mark {
        "#" => previous.is_none_or(char::is_whitespace),
        "//" => previous != Some(':'),
        _ => true,
    };
    opens.then(|| rest.find('\n').unwrap_or(rest.len()))
}

fn string(rest: &str, long: bool) -> usize {
    let bytes = rest.as_bytes();
    let quote = bytes[0];
    let mut i = 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'\n' if !long => return i,
            b if b == quote => return i + 1,
            _ => {}
        }
        i += 1;
    }
    rest.len()
}

fn classify(word: &str, after: &str, previous: Option<char>, lang: &Lang) -> &'static str {
    let listed = |words: &[&str]| words.iter().any(|w| if lang.any_case { w.eq_ignore_ascii_case(word) } else { *w == word });
    let member = previous == Some('.');
    let next = after.chars().next();
    if lang.keys && next == Some(':') && !after.starts_with("::") {
        return "attr";
    }
    if std::ptr::eq(lang, &TOML) && after.trim_start_matches(' ').starts_with('=') {
        return "attr";
    }
    if !member {
        if listed(lang.literals) {
            return "literal";
        }
        if listed(lang.keywords) {
            return "keyword";
        }
        if listed(lang.built_ins) {
            return "built_in";
        }
    }
    if lang.calls && next == Some('(') {
        return "title function_";
    }
    if lang.types && word.starts_with(|c: char| c.is_ascii_uppercase()) && word.contains(|c: char| c.is_ascii_lowercase()) {
        return "type";
    }
    ""
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(html: &str) -> String {
        let mut out = String::new();
        let mut tag = false;
        for c in html.chars() {
            match c {
                '<' => tag = true,
                '>' if tag => tag = false,
                c if !tag => out.push(c),
                _ => {}
            }
        }
        out.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&amp;", "&")
    }

    #[test]
    fn text_is_unchanged_when_coloured() {
        let code = "const a = `x\n${b}`; // é < &\nif (a.type) { f(\"q\\\"\", 'open\n) } /* never closed\n\n🙂";
        for language in ["ts", "rust", "sql", "json", "yaml", "toml", "bash", "python", "lua", "go", "diff"] {
            let lines = highlight(code, language).unwrap();
            assert_eq!(lines.iter().map(|l| strip(l)).collect::<Vec<_>>().join("\n"), code, "{language}");
        }
    }

    #[test]
    fn spans_close_on_every_line_when_a_comment_runs_on() {
        let lines = highlight("/* a\nb */ let x", "ts").unwrap();
        assert_eq!(lines[0], "<span class=\"hljs-comment\">/* a</span>");
        assert_eq!(lines[1], "<span class=\"hljs-comment\">b */</span> <span class=\"hljs-keyword\">let</span> x");
    }

    #[test]
    fn keys_and_strings_differ_when_json() {
        let lines = highlight("{\"a\": \"b\", \"n\": 1.5}", "json").unwrap();
        for part in ["hljs-attr\">&quot;a&quot;</span>", "hljs-string\">&quot;b&quot;</span>", "hljs-number\">1.5</span>"] {
            assert!(lines[0].contains(part), "{part} in {}", lines[0]);
        }
    }

    #[test]
    fn nothing_is_coloured_when_the_language_is_unknown() {
        assert!(highlight("GET / HTTP/1.1", "http").is_none());
    }
}
