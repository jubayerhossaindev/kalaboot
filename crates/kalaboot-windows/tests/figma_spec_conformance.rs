//! Figma spec conformance — layout unit tests (W5).
//!
//! `kalaboot-windows` is a binary crate, so an integration test cannot
//! import `app.rs` / `dialogs.rs`. Instead this test reads those two
//! source files with `include_str!` and parses the layout out of them:
//! the `const` layout values (`WIN_W` / `WIN_H` / every `*_Y`), every
//! `ctl(...)` call in `create_controls` and in each `show_*` dialog,
//! every `place(...)` / `place_anchored(...)` call in `layout_dynamic`,
//! and every `open_dialog(...)` size. The parsed rects are compared
//! against the independent spec in `figma_expected.json`, whose values
//! come from the docs (`docs/uiux-redesign-main.md`,
//! `docs/uiux-modern-redesign-report.md`,
//! `docs/uiux-redesign-dialogs.md`, `docs/rufus-original-sizes.md`,
//! `docs/ui-size-fit-report.md`) — NOT from the source itself, so a
//! drift in either direction fails the test.
//!
//! All coordinates are 96-DPI logical px, as coded (the `ctl` /
//! `place` helpers apply DPI scaling at runtime). Combo-box `h` is
//! the dropdown list height, not the visible row.
//!
//! A mismatch fails with the exact px difference, e.g.
//! `main window control device: expected (14,87,378,140) but source has (14,90,378,140): y differs by +3px`.

use std::collections::HashMap;

// ===========================================================================
// Minimal JSON parser (no external crates: this crate has no serde dep and
// the task forbids touching Cargo.toml / any other file).
// ===========================================================================

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Num(i64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(pairs) => pairs.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn as_num(&self) -> i64 {
        match self {
            Json::Num(n) => *n,
            other => panic!("expected JSON number, got {other:?}"),
        }
    }
    fn as_arr(&self) -> &Vec<Json> {
        match self {
            Json::Arr(a) => a,
            other => panic!("expected JSON array, got {other:?}"),
        }
    }
    fn as_bool(&self) -> bool {
        match self {
            Json::Bool(b) => *b,
            other => panic!("expected JSON bool, got {other:?}"),
        }
    }
    fn is_null(&self) -> bool {
        matches!(self, Json::Null)
    }
}

struct JsonParser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> JsonParser<'a> {
    fn new(s: &'a str) -> Self {
        JsonParser {
            b: s.as_bytes(),
            i: 0,
        }
    }
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn peek(&self) -> u8 {
        *self.b.get(self.i).unwrap_or(&0)
    }
    fn expect(&mut self, c: u8) {
        self.ws();
        assert_eq!(
            self.peek(),
            c,
            "JSON: expected '{}' at {}",
            c as char,
            self.i
        );
        self.i += 1;
    }
    fn parse(&mut self) -> Json {
        let v = self.value();
        self.ws();
        assert_eq!(self.i, self.b.len(), "JSON: trailing data at {}", self.i);
        v
    }
    fn value(&mut self) -> Json {
        self.ws();
        match self.peek() {
            b'{' => {
                self.i += 1;
                let mut pairs = Vec::new();
                self.ws();
                if self.peek() == b'}' {
                    self.i += 1;
                    return Json::Obj(pairs);
                }
                loop {
                    let k = match self.value() {
                        Json::Str(s) => s,
                        _ => panic!("JSON: object key must be a string at {}", self.i),
                    };
                    self.expect(b':');
                    let v = self.value();
                    pairs.push((k, v));
                    self.ws();
                    match self.peek() {
                        b',' => {
                            self.i += 1;
                        }
                        b'}' => {
                            self.i += 1;
                            break;
                        }
                        _ => panic!("JSON: expected ',' or '}}' at {}", self.i),
                    }
                }
                Json::Obj(pairs)
            }
            b'[' => {
                self.i += 1;
                let mut items = Vec::new();
                self.ws();
                if self.peek() == b']' {
                    self.i += 1;
                    return Json::Arr(items);
                }
                loop {
                    items.push(self.value());
                    self.ws();
                    match self.peek() {
                        b',' => {
                            self.i += 1;
                        }
                        b']' => {
                            self.i += 1;
                            break;
                        }
                        _ => panic!("JSON: expected ',' or ']' at {}", self.i),
                    }
                }
                Json::Arr(items)
            }
            b'"' => Json::Str(self.string()),
            b't' => {
                self.lit("true");
                Json::Bool(true)
            }
            b'f' => {
                self.lit("false");
                Json::Bool(false)
            }
            b'n' => {
                self.lit("null");
                Json::Null
            }
            _ => {
                let start = self.i;
                if self.peek() == b'-' {
                    self.i += 1;
                }
                while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                    self.i += 1;
                }
                let text = std::str::from_utf8(&self.b[start..self.i]).unwrap();
                Json::Num(
                    text.parse()
                        .unwrap_or_else(|_| panic!("JSON: bad number {text}")),
                )
            }
        }
    }
    fn lit(&mut self, s: &str) {
        assert!(
            self.b[self.i..].starts_with(s.as_bytes()),
            "JSON: expected {s} at {}",
            self.i
        );
        self.i += s.len();
    }
    fn string(&mut self) -> String {
        assert_eq!(self.peek(), b'"');
        self.i += 1;
        let mut out = String::new();
        loop {
            let c = self.b[self.i];
            match c {
                b'"' => {
                    self.i += 1;
                    return out;
                }
                b'\\' => {
                    self.i += 1;
                    match self.b[self.i] {
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'u' => {
                            let hex = std::str::from_utf8(&self.b[self.i + 1..self.i + 5]).unwrap();
                            let cp = u32::from_str_radix(hex, 16).unwrap();
                            out.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                            self.i += 4;
                        }
                        other => panic!("JSON: bad escape \\{} at {}", other as char, self.i),
                    }
                    self.i += 1;
                }
                _ => {
                    // UTF-8: copy one char.
                    let s = std::str::from_utf8(&self.b[self.i..]).unwrap();
                    let ch = s.chars().next().unwrap();
                    out.push(ch);
                    self.i += ch.len_utf8();
                }
            }
        }
    }
}

fn load_expected() -> Json {
    let text = include_str!("figma_expected.json");
    JsonParser::new(text).parse()
}

/// `[x, y, w, h]` rect from a JSON object.
fn rect_of(j: &Json) -> [i64; 4] {
    [
        j.get("x").unwrap().as_num(),
        j.get("y").unwrap().as_num(),
        j.get("w").unwrap().as_num(),
        j.get("h").unwrap().as_num(),
    ]
}

fn fmt_rect(r: &[i64; 4]) -> String {
    format!("({},{},{},{})", r[0], r[1], r[2], r[3])
}

/// Describe the px difference between expected and actual rects.
fn rect_diff(exp: &[i64; 4], act: &[i64; 4]) -> String {
    let names = ["x", "y", "w", "h"];
    let mut parts = Vec::new();
    for k in 0..4 {
        if exp[k] != act[k] {
            parts.push(format!(
                "{} differs by {:+}$px (expected {}, got {})",
                names[k],
                act[k] - exp[k],
                exp[k],
                act[k]
            ));
        }
    }
    parts.join("; ")
}

// ===========================================================================
// Source scanning. Comments / string / char / raw-string contents are
// blanked to spaces (byte positions and newlines preserved) so the
// structural parse never trips over a `// ctl(` comment, a comma inside
// a string literal, or a brace inside a format string.
// ===========================================================================

fn blank_trivia(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'/' if i + 1 < b.len() && b[i + 1] == b'/' => {
                while i < b.len() && b[i] != b'\n' {
                    out[i] = b' ';
                    i += 1;
                }
            }
            b'/' if i + 1 < b.len() && b[i + 1] == b'*' => {
                out[i] = b' ';
                out[i + 1] = b' ';
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    if b[i] != b'\n' {
                        out[i] = b' ';
                    }
                    i += 1;
                }
                if i + 1 < b.len() {
                    out[i] = b' ';
                    out[i + 1] = b' ';
                    i += 2;
                }
            }
            b'"' => {
                // Plain string literal (not raw: the `r` case below
                // handles `r"..."` before we get here).
                out[i] = b' ';
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    if b[i] == b'\\' && i + 1 < b.len() {
                        out[i] = b' ';
                        out[i + 1] = b' ';
                        i += 2;
                    } else {
                        if b[i] != b'\n' {
                            out[i] = b' ';
                        }
                        i += 1;
                    }
                }
                if i < b.len() {
                    out[i] = b' ';
                    i += 1;
                }
            }
            b'\'' => {
                // Char literal `'x'` / `'\''` / `'\n'` / `'⌃'` (a
                // multi-byte char is one UTF-8 char, not one byte);
                // a lifetime `'a` is NOT a char literal (no closing
                // quote right after the single char).
                let is_char = if i + 1 < b.len() && b[i + 1] == b'\\' {
                    // Escape: `\x` (2 bytes) or `\u{...}`.
                    if i + 2 < b.len() && b[i + 2] == b'u' && i + 3 < b.len() && b[i + 3] == b'{' {
                        src[i..]
                            .find('}')
                            .is_some_and(|rel| i + rel + 1 < b.len() && b[i + rel + 1] == b'\'')
                    } else {
                        i + 3 < b.len() && b[i + 3] == b'\''
                    }
                } else {
                    match std::str::from_utf8(&b[i + 1..]) {
                        Ok(s) => match s.chars().next() {
                            Some(ch) => {
                                i + 1 + ch.len_utf8() < b.len() && b[i + 1 + ch.len_utf8()] == b'\''
                            }
                            None => false,
                        },
                        Err(_) => false,
                    }
                };
                if is_char {
                    // Blank through the closing quote.
                    let mut j = i + 1;
                    if b[j] == b'\\' && j + 1 < b.len() && b[j + 1] == b'u' {
                        while j < b.len() && b[j] != b'}' {
                            out[j] = b' ';
                            j += 1;
                        }
                        out[j] = b' ';
                        j += 1;
                    } else if b[j] == b'\\' {
                        out[j] = b' ';
                        out[j + 1] = b' ';
                        j += 2;
                    } else {
                        let s = std::str::from_utf8(&b[j..]).unwrap();
                        let ch = s.chars().next().unwrap();
                        for _ in 0..ch.len_utf8() {
                            out[j] = b' ';
                            j += 1;
                        }
                    }
                    out[j] = b' ';
                    i = j + 1;
                } else {
                    i += 1;
                }
            }
            b'r' => {
                // Raw string: r"..." / r#"..."# / r##"..."##.
                let mut j = i + 1;
                let mut hashes = 0;
                while j < b.len() && b[j] == b'#' {
                    hashes += 1;
                    j += 1;
                }
                if j < b.len() && b[j] == b'"' {
                    out[i..=j].fill(b' ');
                    j += 1;
                    loop {
                        if j >= b.len() {
                            break;
                        }
                        if b[j] == b'"' {
                            let mut ok = true;
                            for h in 0..hashes {
                                if j + 1 + h >= b.len() || b[j + 1 + h] != b'#' {
                                    ok = false;
                                    break;
                                }
                            }
                            if ok {
                                out[j..j + 1 + hashes].fill(b' ');
                                j += 1 + hashes;
                                break;
                            }
                        }
                        if b[j] != b'\n' {
                            out[j] = b' ';
                        }
                        j += 1;
                    }
                    i = j;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    String::from_utf8(out).unwrap()
}

/// Index of the bracket matching the opener at `open` (`(`/`{`).
fn matching(src: &str, open: usize) -> Option<usize> {
    let b = src.as_bytes();
    let (o, c) = match b[open] {
        b'(' => (b'(', b')'),
        b'{' => (b'{', b'}'),
        b'[' => (b'[', b']'),
        _ => return None,
    };
    let mut depth = 0i32;
    let mut i = open;
    while i < b.len() {
        if b[i] == o {
            depth += 1;
        } else if b[i] == c {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

/// Body (without the outer braces) of `fn name(...) { ... }`.
fn fn_body<'a>(src: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("fn {name}");
    let mut start = 0;
    loop {
        let pos = src[start..].find(&needle)? + start;
        // Word boundary after the name: `fn name(` or `fn name<`.
        let after = src.as_bytes().get(pos + needle.len()).copied().unwrap_or(0);
        if after != b'(' && after != b'<' {
            start = pos + needle.len();
            continue;
        }
        let paren = src[pos..].find('(')? + pos;
        let paren_end = matching(src, paren)?;
        let brace = src[paren_end..].find('{')? + paren_end;
        let brace_end = matching(src, brace)?;
        return Some(&src[brace + 1..brace_end]);
    }
}

/// Split a comma-separated argument list at depth 0 (parens/brackets
/// only — strings are already blanked, so no commas hide in them).
fn split_top_level(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth_paren = 0i32;
    let mut depth_brack = 0i32;
    let mut cur = String::new();
    for ch in args.chars() {
        match ch {
            '(' => {
                depth_paren += 1;
                cur.push(ch);
            }
            ')' => {
                depth_paren -= 1;
                cur.push(ch);
            }
            '[' => {
                depth_brack += 1;
                cur.push(ch);
            }
            ']' => {
                depth_brack -= 1;
                cur.push(ch);
            }
            ',' if depth_paren == 0 && depth_brack == 0 => {
                out.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}
fn is_ident_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// One call site: argument texts plus the `let VAR =` binding when
/// the call is the right-hand side of a `let` (e.g. `let device =
/// ctl(...)`); `None` for bare statement calls.
struct Call {
    args: Vec<String>,
    bound_var: Option<String>,
    pos: usize,
}

fn extract_calls(body: &str, fname: &str) -> Vec<Call> {
    let mut out = Vec::new();
    let b = body.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(fname.as_bytes()) {
            let prev_ok = i == 0 || !is_ident_char(b[i - 1]);
            let next = b.get(i + fname.len()).copied().unwrap_or(0);
            if prev_ok && next == b'(' {
                let close = matching(body, i + fname.len()).unwrap_or(body.len() - 1);
                let args_text = &body[i + fname.len() + 1..close];
                let args = split_top_level(args_text);
                // Look back to the previous `;`, `{` or `}` for a
                // `let VAR =` prefix.
                let mut bound_var = None;
                let mut j = i;
                while j > 0 && b[j - 1] != b';' && b[j - 1] != b'{' && b[j - 1] != b'}' {
                    j -= 1;
                }
                let prefix = body[j..i].trim();
                if let Some(rest) = prefix.strip_prefix("let ") {
                    let rest = rest.strip_prefix("mut ").unwrap_or(rest);
                    let ident: String = rest
                        .chars()
                        .take_while(|c| is_ident_char(*c as u8))
                        .collect();
                    if !ident.is_empty() {
                        bound_var = Some(ident);
                    }
                }
                out.push(Call {
                    args,
                    bound_var,
                    pos: i,
                });
                i = close + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

// ===========================================================================
// Integer expression evaluator: literals (decimal + 0x hex), const
// identifiers, + - * / %, parens, unary minus, and the two DLU
// helpers `dlu_x_to_px(n)` = (n*7+2)/4, `dlu_y_to_px(n)` =
// (n*15+4)/8 (docs/rufus-original-sizes.md §0, dialogs_ext.rs).
// ===========================================================================

struct Expr<'a> {
    b: &'a [u8],
    i: usize,
    vars: &'a HashMap<String, i64>,
}

impl<'a> Expr<'a> {
    fn eval(src: &str, vars: &HashMap<String, i64>) -> Option<i64> {
        let mut e = Expr {
            b: src.as_bytes(),
            i: 0,
            vars,
        };
        let v = e.expr()?;
        e.ws();
        if e.i != e.b.len() {
            return None;
        }
        Some(v)
    }
    fn ws(&mut self) {
        while self.i < self.b.len() && (self.b[self.i] as char).is_whitespace() {
            self.i += 1;
        }
    }
    fn expr(&mut self) -> Option<i64> {
        let mut v = self.term()?;
        loop {
            self.ws();
            match self.b.get(self.i) {
                Some(b'+') => {
                    self.i += 1;
                    v += self.term()?;
                }
                Some(b'-') => {
                    self.i += 1;
                    v -= self.term()?;
                }
                _ => return Some(v),
            }
        }
    }
    fn term(&mut self) -> Option<i64> {
        let mut v = self.factor()?;
        loop {
            self.ws();
            match self.b.get(self.i) {
                Some(b'*') => {
                    self.i += 1;
                    v *= self.factor()?;
                }
                Some(b'/') => {
                    self.i += 1;
                    let d = self.factor()?;
                    if d == 0 {
                        return None;
                    }
                    v /= d;
                }
                Some(b'%') => {
                    self.i += 1;
                    let d = self.factor()?;
                    if d == 0 {
                        return None;
                    }
                    v %= d;
                }
                _ => return Some(v),
            }
        }
    }
    fn factor(&mut self) -> Option<i64> {
        self.ws();
        match self.b.get(self.i) {
            Some(b'-') => {
                self.i += 1;
                Some(-self.factor()?)
            }
            Some(b'(') => {
                self.i += 1;
                let v = self.expr()?;
                self.ws();
                if self.b.get(self.i) != Some(&b')') {
                    return None;
                }
                self.i += 1;
                Some(v)
            }
            Some(c) if c.is_ascii_digit() => {
                let start = self.i;
                if *c == b'0' && matches!(self.b.get(self.i + 1), Some(b'x') | Some(b'X')) {
                    self.i += 2;
                    while self.i < self.b.len() && (self.b[self.i] as char).is_ascii_hexdigit() {
                        self.i += 1;
                    }
                    i64::from_str_radix(std::str::from_utf8(&self.b[start + 2..self.i]).ok()?, 16)
                        .ok()
                } else {
                    while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                        self.i += 1;
                    }
                    std::str::from_utf8(&self.b[start..self.i])
                        .ok()?
                        .parse()
                        .ok()
                }
            }
            Some(c) if is_ident_start(*c) => {
                let start = self.i;
                while self.i < self.b.len() && is_ident_char(self.b[self.i]) {
                    self.i += 1;
                }
                let name = std::str::from_utf8(&self.b[start..self.i]).ok()?;
                self.ws();
                if self.b.get(self.i) == Some(&b'(') {
                    // Function call: only the DLU helpers are known.
                    if name != "dlu_x_to_px" && name != "dlu_y_to_px" {
                        return None;
                    }
                    self.i += 1;
                    let arg = self.expr()?;
                    self.ws();
                    if self.b.get(self.i) != Some(&b')') {
                        return None;
                    }
                    self.i += 1;
                    Some(if name == "dlu_x_to_px" {
                        (arg * 7 + 2) / 4
                    } else {
                        (arg * 15 + 4) / 8
                    })
                } else {
                    self.vars.get(name).copied()
                }
            }
            _ => None,
        }
    }
}

/// `const NAME: <type> = EXPR;` items, resolved by fixpoint
/// iteration (later consts may reference earlier ones).
fn collect_consts(src: &str) -> HashMap<String, i64> {
    let mut raw: Vec<(String, String)> = Vec::new();
    let b = src.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i..].starts_with(b"const ") && (i == 0 || !is_ident_char(b[i - 1])) {
            let mut j = i + 6;
            while j < b.len() && (b[j] as char).is_whitespace() {
                j += 1;
            }
            let name_start = j;
            while j < b.len() && is_ident_char(b[j]) {
                j += 1;
            }
            let name = &src[name_start..j];
            // Skip whitespace, expect ':', skip the type, expect '='.
            let mut k = j;
            while k < b.len() && (b[k] as char).is_whitespace() {
                k += 1;
            }
            if k < b.len() && b[k] == b':' {
                k += 1;
                if let Some(eq) = src[k..].find('=') {
                    let semi = src[k + eq..].find(';').map(|s| k + eq + s);
                    if let Some(semi) = semi {
                        let expr_text = src[k + eq + 1..semi].trim().to_string();
                        if !name.is_empty() && !expr_text.is_empty() {
                            raw.push((name.to_string(), expr_text));
                        }
                        i = semi + 1;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    let mut resolved: HashMap<String, i64> = HashMap::new();
    for _ in 0..12 {
        let mut progress = false;
        for (name, expr) in &raw {
            if resolved.contains_key(name) {
                continue;
            }
            if let Some(v) = Expr::eval(expr, &resolved) {
                resolved.insert(name.clone(), v);
                progress = true;
            }
        }
        if !progress {
            break;
        }
    }
    resolved
}

/// Parse `let [mut] NAME = <int literal>;` bindings in a function
/// body (e.g. `let m = 14;` in `create_controls`).
fn collect_let_ints(body: &str) -> HashMap<String, i64> {
    let mut out = HashMap::new();
    for line in body.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("let ") {
            let rest = rest.strip_prefix("mut ").unwrap_or(rest);
            let ident: String = rest
                .chars()
                .take_while(|c| is_ident_char(*c as u8))
                .collect();
            if let Some(eq) = rest.find('=') {
                let rhs = rest[eq + 1..].trim().trim_end_matches(';').trim();
                if let Ok(v) = rhs.parse::<i64>() {
                    if !ident.is_empty() {
                        out.insert(ident, v);
                    }
                }
            }
        }
    }
    out
}

// ===========================================================================
// Sources under test (blanked copies: comments/strings removed so the
// structural parse is exact; byte offsets and line numbers preserved).
// ===========================================================================

struct Sources {
    app: String,
    dialogs: String,
    consts: HashMap<String, i64>,
}

fn sources() -> Sources {
    let app = blank_trivia(include_str!("../src/app.rs"));
    let dialogs = blank_trivia(include_str!("../src/dialogs.rs"));
    let mut consts = collect_consts(&app);
    for (k, v) in collect_consts(&dialogs) {
        consts.entry(k).or_insert(v);
    }
    Sources {
        app,
        dialogs,
        consts,
    }
}

fn expect_i64(exp: &Json, key: &str) -> i64 {
    exp.get(key)
        .unwrap_or_else(|| panic!("figma_expected.json: missing key {key}"))
        .as_num()
}

/// A parsed control rect: (key, [x, y, w, h]).
type CtlRect = (String, [i64; 4]);

/// `ctl(...)` calls of a function body whose x/y/w/h all evaluate to
/// numbers, plus the count of calls that do NOT (loop-generated rects,
/// covered by dedicated tests). Key = `let`-bound variable, else the
/// control-id argument (e.g. `ID_SELECT`).
fn parse_ctl_rects(
    body: &str,
    consts: &HashMap<String, i64>,
    extra_vars: &HashMap<String, i64>,
) -> (Vec<CtlRect>, Vec<Call>) {
    let mut env = consts.clone();
    for (k, v) in extra_vars {
        env.insert(k.clone(), *v);
    }
    let mut resolved = Vec::new();
    let mut unresolved = Vec::new();
    for call in extract_calls(body, "ctl") {
        if call.args.len() != 10 {
            panic!(
                "ctl call at offset {} has {} args, expected 10",
                call.pos,
                call.args.len()
            );
        }
        let mut rect = [0i64; 4];
        let mut ok = true;
        for k in 0..4 {
            match Expr::eval(&call.args[3 + k], &env) {
                Some(v) => rect[k] = v,
                None => {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            // Key = `let`-bound variable, else the control-id
            // argument. Dialogs have id-0 controls with no variable;
            // their key is unused (dialogs match by order), so "0"
            // is allowed here — the main-window test asserts real keys.
            let key = match &call.bound_var {
                Some(v) => v.clone(),
                None => call.args[8].trim().to_string(),
            };
            resolved.push((key, rect));
        } else {
            unresolved.push(call);
        }
    }
    (resolved, unresolved)
}

fn squash_ws(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// All integer literals on the first line containing `needle`.
/// Digit runs that are part of an identifier (e.g. the `32` in
/// `i32`) are skipped.
fn ints_on_line(body: &str, needle: &str) -> Vec<i64> {
    for line in body.lines() {
        if line.contains(needle) {
            let mut out = Vec::new();
            let b = line.as_bytes();
            let mut i = 0;
            while i < b.len() {
                if b[i].is_ascii_digit() && (i == 0 || !is_ident_char(b[i - 1])) {
                    let start = i;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                    out.push(line[start..i].parse().unwrap());
                } else {
                    i += 1;
                }
            }
            return out;
        }
    }
    panic!("line containing {needle:?} not found");
}

fn count_occurrences(body: &str, needle: &str) -> usize {
    body.matches(needle).count()
}

/// `create_controls` used to bind the status line to `status_line_ctl`
/// while the `Handles` field (and `layout_dynamic`) called it
/// `status_line` — one control, two names. W8 renamed the local to
/// `status_line`, so the names are unified and this is now identity.
fn main_key(k: &str) -> &str {
    k
}

// ===========================================================================
// Tests
// ===========================================================================

#[test]
fn dlu_helpers_match_doc() {
    // DLU -> px, Segoe UI Symbol 9pt base unit X=7, Y=15 @96 DPI
    // (docs/rufus-original-sizes.md section 0): px = DLU_x * 7/4,
    // py = DLU_y * 15/8, rounded. Spot values are the doc's own px
    // table (sections 2.1-2.9), so this also pins the evaluator.
    let exp = load_expected();
    for spot in exp.get("dlu_spots").unwrap().as_arr() {
        let axis = match spot.get("axis").unwrap() {
            Json::Str(s) => s.as_str(),
            _ => panic!("dlu spot axis must be a string"),
        };
        let dlu = spot.get("dlu").unwrap().as_num();
        let want = spot.get("px").unwrap().as_num();
        let got = if axis == "x" {
            (dlu * 7 + 2) / 4
        } else {
            (dlu * 15 + 4) / 8
        };
        assert_eq!(
            got, want,
            "dlu_{axis}_to_px({dlu}) = {got}px, doc says {want}px (docs/rufus-original-sizes.md)"
        );
    }
}

#[test]
fn main_window_size() {
    let src = sources();
    let exp = load_expected();
    let mw = exp.get("main_window").unwrap();
    let win_w = src
        .consts
        .get("WIN_W")
        .copied()
        .expect("WIN_W const not found in app.rs");
    let win_h = src
        .consts
        .get("WIN_H")
        .copied()
        .expect("WIN_H const not found in app.rs");
    assert_eq!(
        win_w,
        expect_i64(mw, "outer_w"),
        "WIN_W: Figma spec says {}px",
        expect_i64(mw, "outer_w")
    );
    assert_eq!(
        win_h,
        expect_i64(mw, "outer_h"),
        "WIN_H: Figma spec says {}px",
        expect_i64(mw, "outer_h")
    );

    // WIN_H is derived from the bottom chain (FOOTER_Y + 14 +
    // BOTTOM_MARGIN + NONCLIENT_H), never a magic number.
    let footer_y = src.consts["FOOTER_Y"];
    let derived = footer_y + 14 + src.consts["BOTTOM_MARGIN"] + src.consts["NONCLIENT_H"];
    assert_eq!(
        derived, win_h,
        "WIN_H must equal FOOTER_Y + 14 + BOTTOM_MARGIN + NONCLIENT_H"
    );

    // Collapsed height: danger slot hidden.
    let danger_slot = src.consts["DANGER_SLOT"];
    assert_eq!(danger_slot, expect_i64(mw, "danger_slot"), "DANGER_SLOT");
    assert_eq!(
        danger_slot,
        src.consts["DANGER_H"] + 4,
        "DANGER_SLOT must be DANGER_H + 4 (panel + gap to the progress bar)"
    );
    assert_eq!(
        win_h - danger_slot,
        expect_i64(mw, "collapsed_outer_h"),
        "collapsed window height (danger hidden)"
    );
    // Client sizes (Rufus IDD_DIALOG 232x326 DLU -> 406x611 px client;
    // KalaBoot adds the 44px crow header + 3 section headers + the
    // icon row / log / status / footer below the buttons).
    assert_eq!(
        expect_i64(mw, "client_w"),
        (232 * 7 + 2) / 4,
        "client width = Rufus 232 DLU"
    );
    assert_eq!(
        win_h - src.consts["NONCLIENT_H"],
        expect_i64(mw, "client_h"),
        "client height = WIN_H - NONCLIENT_H"
    );
    assert_eq!(
        expect_i64(mw, "client_h") - danger_slot,
        expect_i64(mw, "collapsed_client_h"),
        "collapsed client height"
    );
    // The window must fit the 1366x768 work area (~728px, taskbar).
    assert!(
        win_h <= expect_i64(mw, "work_area_h"),
        "WIN_H {win_h}px does not fit the {}px work area (footer would hide behind the taskbar)",
        expect_i64(mw, "work_area_h")
    );
    assert!(
        win_h - danger_slot <= expect_i64(mw, "work_area_h"),
        "collapsed height does not fit the work area"
    );
    // Layout atoms.
    for key in [
        "NONCLIENT_H",
        "BOTTOM_MARGIN",
        "SECTION_H",
        "DANGER_H",
        "LOG_H",
        "LOG_MIN_H",
        "HEADER_SEP_Y",
    ] {
        let want = expect_i64(mw, &key.to_lowercase());
        assert_eq!(
            src.consts[key], want,
            "{key}: expected {want}px, app.rs has {}px",
            src.consts[key]
        );
    }
    assert_eq!(src.consts["SECTION_H"], 18, "section header row");
    assert_eq!(
        src.consts["HEADER_SEP_Y"], 44,
        "header separator sits at the bottom of the 44px crow header"
    );
}

#[test]
fn main_window_layout_y() {
    let src = sources();
    let exp = load_expected();
    let mw = exp.get("main_window").unwrap();
    let layout_y = mw.get("layout_y").unwrap();
    let mut checked = 0;
    for (name, want) in match layout_y {
        Json::Obj(pairs) => pairs,
        _ => panic!("layout_y must be an object"),
    } {
        let got = src
            .consts
            .get(name)
            .copied()
            .unwrap_or_else(|| panic!("layout const {name} not found in app.rs"));
        assert_eq!(
            got,
            want.as_num(),
            "{name}: Figma spec y={}px, app.rs has {got}px",
            want.as_num()
        );
        checked += 1;
    }
    assert!(
        checked >= 30,
        "expected at least 30 layout constants, checked {checked}"
    );
}

#[test]
fn main_window_controls_match_figma() {
    let src = sources();
    let exp = load_expected();
    let mw = exp.get("main_window").unwrap();
    let body = fn_body(&src.app, "create_controls").expect("create_controls not found in app.rs");
    let env_extra = collect_let_ints(body);
    assert_eq!(
        env_extra.get("m"),
        Some(&28),
        "create_controls: left margin `let m` must be 28 (Figma step 1: controls at 28.4)"
    );
    assert_eq!(
        env_extra.get("w"),
        Some(&366),
        "create_controls: full width `let w` must be 366 (Figma step 1: 365.1)"
    );
    assert_eq!(expect_i64(mw, "margin_x"), 28);
    assert_eq!(expect_i64(mw, "full_w"), 366);
    assert_eq!(expect_i64(mw, "half_w"), 177);
    assert_eq!(expect_i64(mw, "right_col_x"), 216);

    let (mut rects, unresolved) = parse_ctl_rects(body, &src.consts, &env_extra);
    assert!(unresolved.is_empty(), "create_controls has {} ctl call(s) with non-constant rects (loop vars?) — every main-window rect must be a plain constant", unresolved.len());
    // The progress bar is built by create_progress, not ctl.
    let progress_calls = extract_calls(body, "create_progress");
    assert_eq!(
        progress_calls.len(),
        1,
        "expected exactly one create_progress call"
    );
    let pc = &progress_calls[0];
    assert_eq!(pc.args.len(), 5, "create_progress(hwnd, x, y, w, h)");
    let mut prect = [0i64; 4];
    for k in 0..4 {
        prect[k] = Expr::eval(&pc.args[1 + k], &{
            let mut e = src.consts.clone();
            e.extend(env_extra.iter().map(|(k, v)| (k.clone(), *v)));
            e
        })
        .unwrap_or_else(|| {
            panic!(
                "create_progress arg {} does not evaluate: {}",
                1 + k,
                pc.args[1 + k]
            )
        });
    }
    // Merge by source position so the order matches the JSON list.
    rects.push(("progress".to_string(), prect));
    let mut with_pos: Vec<(usize, CtlRect)> = Vec::new();
    for call in extract_calls(body, "ctl") {
        let key = match &call.bound_var {
            Some(v) => v.clone(),
            None => call.args[8].trim().to_string(),
        };
        assert_ne!(
            key, "0",
            "create_controls has a ctl call with no variable and no control id at offset {}",
            call.pos
        );
        let key = main_key(&key).to_string();
        if let Some((_, r)) = rects.iter().find(|(k, _)| main_key(k) == key) {
            with_pos.push((call.pos, (key, *r)));
        }
    }
    with_pos.push((progress_calls[0].pos, ("progress".to_string(), prect)));
    with_pos.sort_by_key(|(p, _)| *p);
    let ordered: Vec<CtlRect> = with_pos.into_iter().map(|(_, r)| r).collect();

    let want = mw.get("controls").unwrap().as_arr();
    assert_eq!(
        ordered.len(),
        want.len(),
        "main window control count: source has {}, Figma spec has {}",
        ordered.len(),
        want.len()
    );
    for (i, w) in want.iter().enumerate() {
        let key = match w.get("key").unwrap() {
            Json::Str(s) => s.clone(),
            _ => panic!("control key must be a string"),
        };
        let (got_key, got_rect) = &ordered[i];
        assert_eq!(got_key, &key, "control #{i}: source order key is {got_key}, spec expects {key} (reordered or renamed control?)");
        let exp_rect = rect_of(w);
        assert_eq!(
            *got_rect,
            exp_rect,
            "main window control {key}: expected {} but source has {}: {}",
            fmt_rect(&exp_rect),
            fmt_rect(got_rect),
            rect_diff(&exp_rect, got_rect)
        );
    }
}

#[test]
fn main_window_layout_dynamic_agrees() {
    // create_controls and layout_dynamic must place every control at
    // the same rect — the two sites can never drift apart (the old
    // code moved bottom controls to x=0 and START vanished under
    // CANCEL). Base layout: shift = 0, shrink = 0, log_h = LOG_H,
    // img = 0 (no Windows ISO), fmt = 0 (format rows collapsed),
    // bot = 0.
    let src = sources();
    let exp = load_expected();
    let mw = exp.get("main_window").unwrap();
    let create_body = fn_body(&src.app, "create_controls").expect("create_controls not found");
    let (mut created, _) =
        parse_ctl_rects(create_body, &src.consts, &collect_let_ints(create_body));
    let pc = extract_calls(create_body, "create_progress");
    assert_eq!(pc.len(), 1);
    let mut env = src.consts.clone();
    env.extend(collect_let_ints(create_body));
    let mut prect = [0i64; 4];
    for k in 0..4 {
        prect[k] = Expr::eval(&pc[0].args[1 + k], &env).unwrap();
    }
    created.push(("progress".to_string(), prect));
    let created_map: HashMap<String, [i64; 4]> = created
        .into_iter()
        .map(|(k, r)| (main_key(&k).to_string(), r))
        .collect();

    let dyn_body = fn_body(&src.app, "layout_dynamic").expect("layout_dynamic not found");
    // Danger shift semantics: hidden -> -DANGER_SLOT, shown -> 0.
    let squashed = squash_ws(dyn_body);
    assert!(
        squashed.contains("ifdanger{0}else{-DANGER_SLOT}"),
        "layout_dynamic must define shift as 0 when danger is visible, -DANGER_SLOT when hidden"
    );
    // fitted_layout(desired): the desired outer height is computed
    // in layout_dynamic from the stacked slots (WIN_H + img + fmt
    // + shift); fitted_layout only subtracts the work-area shrink
    // and returns (desired - shrink, LOG_H - shrink).
    assert!(
        squashed.contains("letdesired_outer=WIN_H+img+fmt+shift"),
        "layout_dynamic must derive desired_outer from WIN_H + img + fmt + shift"
    );
    let fit_body = fn_body(&src.app, "fitted_layout").expect("fitted_layout not found");
    let fit_squashed = squash_ws(fit_body);
    assert!(
        fit_squashed.contains("(desired-shrink,LOG_H-shrink)"),
        "fitted_layout must return (desired - shrink, LOG_H - shrink)"
    );

    let mut dyn_env = src.consts.clone();
    dyn_env.insert("shift".to_string(), 0);
    dyn_env.insert("shrink".to_string(), 0);
    dyn_env.insert("log_h".to_string(), src.consts["LOG_H"]);
    // Base layout: no Windows ISO (img = 0), format rows collapsed
    // (fmt = 0), so the bottom half sits at `bot = 0`.
    dyn_env.insert("img".to_string(), 0);
    dyn_env.insert("fmt".to_string(), 0);
    dyn_env.insert("bot".to_string(), 0);

    let handle_key = |h: &str| -> String {
        match h {
            "title" => "ID_TITLE".to_string(),
            "subtitle" => "ID_SUBTITLE".to_string(),
            "version" => "ID_VERSION".to_string(),
            "select" => "ID_SELECT".to_string(),
            other => other.strip_prefix("hd.").unwrap_or(other).to_string(),
        }
    };
    let mut placed: HashMap<String, [i64; 4]> = HashMap::new();
    for call in extract_calls(dyn_body, "place") {
        assert_eq!(call.args.len(), 5, "place(handle, x, y, w, h)");
        let key = handle_key(call.args[0].trim());
        if key == "btn" {
            continue; // icon-row loop: checked below from the array.
        }
        let mut rect = [0i64; 4];
        for k in 0..4 {
            rect[k] = Expr::eval(&call.args[1 + k], &dyn_env).unwrap_or_else(|| {
                panic!(
                    "layout_dynamic place({key}) arg {} does not evaluate: {}",
                    1 + k,
                    call.args[1 + k]
                )
            });
        }
        placed.insert(key, rect);
    }
    for call in extract_calls(dyn_body, "place_anchored") {
        assert_eq!(
            call.args.len(),
            6,
            "place_anchored(handle, runtime_x, lx, y, w, h)"
        );
        let key = handle_key(call.args[0].trim());
        let mut rect = [0i64; 4];
        // args[2] is the 100%-DPI logical x; args[1] is the runtime
        // scaled x and is checked separately via the right-edge offsets.
        for (k, arg) in [2usize, 3, 4, 5].iter().enumerate() {
            rect[k] = Expr::eval(&call.args[*arg], &dyn_env).unwrap_or_else(|| {
                panic!(
                    "layout_dynamic place_anchored({key}) arg {arg} does not evaluate: {}",
                    call.args[*arg]
                )
            });
        }
        placed.insert(key, rect);
    }
    // Icon-row loop: `for (id, x) in [(ID_INFO_BTN, 32), ...]`
    // with `place(btn, x, ICON_ROW_Y + bot, 20, 20)` — Figma's
    // four icons, 20 px at pitch 22, on the START row.
    let loop_start = dyn_body
        .find("for (id, x) in")
        .expect("icon-row loop not found in layout_dynamic");
    let arr_start = dyn_body[loop_start..].find('[').unwrap() + loop_start;
    let arr_end = matching(dyn_body, arr_start).unwrap();
    let arr_text = &dyn_body[arr_start + 1..arr_end];
    for tuple in arr_text.split("),") {
        let inner = tuple.trim().trim_start_matches('(').trim_end_matches(')');
        let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
        if parts.len() != 2 {
            continue;
        }
        let id = parts[0].to_string();
        let x: i64 = parts[1].parse().unwrap();
        placed.insert(id, [x, src.consts["ICON_ROW_Y"], 20, 20]);
    }

    // The theme toggle and the speed test are created but hidden
    // (S5) and never placed by layout_dynamic, so they are outside
    // the create/layout agreement — their creation rect is their
    // resting rect. Everything else must agree exactly.
    let mut created_map = created_map;
    created_map.remove("theme_btn");
    created_map.remove("speed_test_btn");

    for (key, want) in &created_map {
        let got = placed
            .get(key)
            .unwrap_or_else(|| panic!("layout_dynamic never places {key}"));
        assert_eq!(
            *got, *want,
            "layout_dynamic disagrees with create_controls for {key}: create {} vs layout_dynamic {}: {}",
            fmt_rect(want),
            fmt_rect(got),
            rect_diff(want, got)
        );
    }
    assert_eq!(
        placed.len(),
        created_map.len(),
        "layout_dynamic places {} controls, create_controls has {}",
        placed.len(),
        created_map.len()
    );

    // Right-edge-anchored buttons: `scaled_right_edge_for_dpi(WIN_W,
    // <margin> + <width>, dpi)` — the margin must equal the Figma
    // spec and the creation rect must agree (422 - (x + w) = margin).
    let offsets = mw.get("right_edge_offsets").unwrap();
    for (var, json_key) in [
        ("cancel_x", "cancel"),
        ("select_x", "select"),
        ("hash_x", "hash"),
    ] {
        let needle = format!("let {var} =");
        let line = dyn_body
            .lines()
            .find(|l| l.contains(&needle))
            .unwrap_or_else(|| panic!("{needle} not found in layout_dynamic"));
        let ints = {
            let mut v = Vec::new();
            let b = line.as_bytes();
            let mut i = 0;
            while i < b.len() {
                if b[i].is_ascii_digit() && (i == 0 || !is_ident_char(b[i - 1])) {
                    let s = i;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                    v.push(line[s..i].parse::<i64>().unwrap());
                } else {
                    i += 1;
                }
            }
            v
        };
        // `scaled_right_edge_for_dpi(WIN_W, <margin> + <width>, dpi)`.
        assert!(ints.len() >= 2, "{var} line has no margin+width: {line}");
        let (margin, width) = (ints[0], ints[1]);
        assert_eq!(
            margin,
            expect_i64(offsets, json_key),
            "{var}: right-edge margin must be {}px",
            expect_i64(offsets, json_key)
        );
        let ctl_key = match json_key {
            "cancel" => "cancel",
            "select" => "ID_SELECT",
            "hash" => "hash_btn",
            _ => unreachable!(),
        };
        let r = created_map[ctl_key];
        assert_eq!(
            r[2], width,
            "{var}: anchored width {width}px must match the created control width {}px",
            r[2]
        );
        assert_eq!(
            src.consts["WIN_W"] - (r[0] + r[2]),
            margin,
            "{ctl_key}: WIN_W - (x + w) = {}px, but the anchor margin is {margin}px",
            src.consts["WIN_W"] - (r[0] + r[2])
        );
    }
}

#[test]
fn dialog_sizes_match_figma() {
    let src = sources();
    let exp = load_expected();
    for dlg in exp.get("dialogs").unwrap().as_arr() {
        let name = match dlg.get("name").unwrap() {
            Json::Str(s) => s.clone(),
            _ => panic!("dialog name must be a string"),
        };
        let fname = match dlg.get("fn").unwrap() {
            Json::Str(s) => s.clone(),
            _ => panic!("dialog fn must be a string"),
        };
        let body = fn_body(&src.dialogs, &fname)
            .unwrap_or_else(|| panic!("{fname} not found in dialogs.rs"));
        let opens = extract_calls(body, "open_dialog");
        assert_eq!(
            opens.len(),
            1,
            "{name}: expected exactly one open_dialog call, found {}",
            opens.len()
        );
        let call = &opens[0];
        assert_eq!(
            call.args.len(),
            5,
            "{name}: open_dialog(parent, title, w, h, data)"
        );
        let w = Expr::eval(&call.args[2], &src.consts)
            .unwrap_or_else(|| panic!("{name}: dialog width does not evaluate: {}", call.args[2]));
        assert_eq!(
            w,
            dlg.get("w").unwrap().as_num(),
            "{name} dialog width: Figma spec {}px, source has {w}px",
            dlg.get("w").unwrap().as_num()
        );
        if dlg.get("h").unwrap().is_null() {
            // Variable-height dialog (Selection / List): height comes
            // from a computed `h` variable, checked by the formula test.
            assert_eq!(
                call.args[3].trim(),
                "h",
                "{name}: dialog height must be the computed `h` variable"
            );
        } else {
            let h = Expr::eval(&call.args[3], &src.consts).unwrap_or_else(|| {
                panic!("{name}: dialog height does not evaluate: {}", call.args[3])
            });
            assert_eq!(
                h,
                dlg.get("h").unwrap().as_num(),
                "{name} dialog height: Figma spec {}px, source has {h}px",
                dlg.get("h").unwrap().as_num()
            );
        }
    }
}

#[test]
fn dialog_controls_match_figma() {
    let src = sources();
    let exp = load_expected();
    // ok_cancel's own geometry, parsed once from its body: OK at
    // client_w - <ok_dx>, Cancel at client_w - <cancel_dx>, 88x23.
    let ok_body = fn_body(&src.dialogs, "ok_cancel").expect("ok_cancel not found in dialogs.rs");
    let ok_squashed = squash_ws(ok_body);
    let ok_dx = {
        let p = ok_squashed
            .find("client_w-")
            .expect("ok_cancel: client_w - N not found");
        ok_squashed[p + 9..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<i64>()
            .unwrap()
    };
    let cancel_dx = {
        let p = ok_squashed[ok_squashed.find("client_w-").unwrap() + 9..]
            .find("client_w-")
            .map(|q| q + ok_squashed.find("client_w-").unwrap() + 9)
            .expect("ok_cancel: second client_w - N not found");
        ok_squashed[p + 9..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<i64>()
            .unwrap()
    };
    let ok_spec = exp.get("ok_cancel").unwrap();
    assert_eq!(ok_dx, expect_i64(ok_spec, "ok_dx"), "ok_cancel OK offset");
    assert_eq!(
        cancel_dx,
        expect_i64(ok_spec, "cancel_dx"),
        "ok_cancel Cancel offset"
    );
    let ok_calls = extract_calls(ok_body, "ctl");
    assert_eq!(
        ok_calls.len(),
        2,
        "ok_cancel must create exactly OK + Cancel"
    );
    for call in &ok_calls {
        assert_eq!(
            Expr::eval(&call.args[5], &src.consts),
            Some(expect_i64(ok_spec, "w")),
            "ok_cancel button width"
        );
        assert_eq!(
            Expr::eval(&call.args[6], &src.consts),
            Some(expect_i64(ok_spec, "h")),
            "ok_cancel button height"
        );
    }

    for dlg in exp.get("dialogs").unwrap().as_arr() {
        let name = match dlg.get("name").unwrap() {
            Json::Str(s) => s.clone(),
            _ => panic!("dialog name must be a string"),
        };
        let fname = match dlg.get("fn").unwrap() {
            Json::Str(s) => s.clone(),
            _ => panic!("dialog fn must be a string"),
        };
        let body = fn_body(&src.dialogs, &fname).unwrap();
        let (resolved, unresolved) = parse_ctl_rects(body, &src.consts, &HashMap::new());
        let want = dlg.get("controls").unwrap().as_arr();
        assert_eq!(
            resolved.len(),
            want.len(),
            "{name}: source has {} plain controls, Figma spec has {} (loop-generated controls are counted separately)",
            resolved.len(),
            want.len()
        );
        assert_eq!(
            unresolved.len() as i64,
            dlg.get("loop_controls").unwrap().as_num(),
            "{name}: source has {} loop-generated ctl call(s), spec expects {}",
            unresolved.len(),
            dlg.get("loop_controls").unwrap().as_num()
        );
        for (i, w) in want.iter().enumerate() {
            let key = match w.get("key").unwrap() {
                Json::Str(s) => s.clone(),
                _ => panic!("control key must be a string"),
            };
            let exp_rect = rect_of(w);
            let (_, got_rect) = &resolved[i];
            assert_eq!(
                *got_rect,
                exp_rect,
                "{name} dialog control {key}: expected {} but source has {}: {}",
                fmt_rect(&exp_rect),
                fmt_rect(got_rect),
                rect_diff(&exp_rect, got_rect)
            );
        }
        // OK / Cancel via ok_cancel(dlg, d, y, ...).
        let ok_sites = extract_calls(body, "ok_cancel");
        if !dlg.get("ok").unwrap().is_null() {
            assert_eq!(
                ok_sites.len(),
                1,
                "{name}: expected one ok_cancel call, found {}",
                ok_sites.len()
            );
            let y = Expr::eval(&ok_sites[0].args[2], &src.consts).unwrap_or_else(|| {
                panic!(
                    "{name}: ok_cancel y does not evaluate: {}",
                    ok_sites[0].args[2]
                )
            });
            let dw = dlg.get("w").unwrap().as_num();
            let ok_want = rect_of(dlg.get("ok").unwrap());
            let ok_got = [
                dw - ok_dx,
                y,
                expect_i64(ok_spec, "w"),
                expect_i64(ok_spec, "h"),
            ];
            assert_eq!(
                ok_got,
                ok_want,
                "{name} OK button: expected {} but source has {}: {}",
                fmt_rect(&ok_want),
                fmt_rect(&ok_got),
                rect_diff(&ok_want, &ok_got)
            );
            let cancel_want = rect_of(dlg.get("cancel").unwrap());
            let cancel_got = [
                dw - cancel_dx,
                y,
                expect_i64(ok_spec, "w"),
                expect_i64(ok_spec, "h"),
            ];
            assert_eq!(
                cancel_got,
                cancel_want,
                "{name} Cancel button: expected {} but source has {}: {}",
                fmt_rect(&cancel_want),
                fmt_rect(&cancel_got),
                rect_diff(&cancel_want, &cancel_got)
            );
        } else if dlg.get("selection_formula").is_some() || dlg.get("list_formula").is_some() {
            // Variable-height dialog: OK/Cancel sit at the computed
            // `buttons_y`, so their rects are formula-checked, not
            // fixed. The x positions still derive from the width:
            // OK = 546-206 = 340, Cancel = 546-102 = 444, 88x23.
            assert_eq!(
                ok_sites.len(),
                1,
                "{name}: expected one ok_cancel call, found {}",
                ok_sites.len()
            );
            assert_eq!(
                ok_sites[0].args[2].trim(),
                "buttons_y",
                "{name}: ok_cancel must sit at the computed buttons_y"
            );
            let dw = dlg.get("w").unwrap().as_num();
            assert_eq!(dw - ok_dx, 340, "{name}: OK x must be 546 - 206 = 340");
            assert_eq!(
                dw - cancel_dx,
                444,
                "{name}: Cancel x must be 546 - 102 = 444"
            );
        } else {
            assert!(
                ok_sites.is_empty(),
                "{name}: spec has no ok_cancel buttons but source calls ok_cancel"
            );
        }
    }
}

#[test]
fn checksum_hash_rows_match_figma() {
    // The four hash rows come from a `rects` array literal:
    // (label x, label y, edit x, edit y, edit w, edit h, multiline).
    let src = sources();
    let exp = load_expected();
    let dlg = exp
        .get("dialogs")
        .unwrap()
        .as_arr()
        .iter()
        .find(|d| matches!(d.get("name").unwrap(), Json::Str(s) if s == "checksum"))
        .unwrap();
    let body = fn_body(&src.dialogs, "show_checksum").expect("show_checksum not found");
    let rects_pos = body
        .find("let rects")
        .expect("checksum rects array not found");
    // Skip the type annotation `[(i32, ..., bool); 4]` — the literal
    // starts at the `[` after the `=`.
    let eq_pos = body[rects_pos..].find('=').unwrap() + rects_pos;
    let arr_start = body[eq_pos..].find('[').unwrap() + eq_pos;
    let arr_end = matching(body, arr_start).unwrap();
    let arr_text = &body[arr_start + 1..arr_end];
    let mut rows: Vec<[i64; 6]> = Vec::new();
    let mut rest = arr_text;
    while let Some(open) = rest.find('(') {
        let close = rest[open..].find(')').unwrap() + open;
        let nums: Vec<i64> = rest[open + 1..close]
            .split(',')
            .filter_map(|p| p.trim().parse::<i64>().ok())
            .collect();
        assert_eq!(
            nums.len(),
            6,
            "checksum rect tuple must have 6 numbers + multiline flag: {}",
            &rest[open..=close]
        );
        rows.push([nums[0], nums[1], nums[2], nums[3], nums[4], nums[5]]);
        rest = &rest[close + 1..];
    }
    let want = dlg.get("hash_rows").unwrap().as_arr();
    assert_eq!(
        rows.len(),
        want.len(),
        "checksum: {} hash rows, spec has {}",
        rows.len(),
        want.len()
    );
    for (i, w) in want.iter().enumerate() {
        let label = rect_of(w.get("label").unwrap());
        let edit = rect_of(w.get("edit").unwrap());
        let got_label = [rows[i][0], rows[i][1], 32, 15];
        let got_edit = [rows[i][2], rows[i][3], rows[i][4], rows[i][5]];
        assert_eq!(
            got_label,
            label,
            "checksum row {i} label: expected {} but source has {}",
            fmt_rect(&label),
            fmt_rect(&got_label)
        );
        assert_eq!(
            got_edit,
            edit,
            "checksum row {i} edit: expected {} but source has {}: {}",
            fmt_rect(&edit),
            fmt_rect(&got_edit),
            rect_diff(&edit, &got_edit)
        );
    }
    // The loop's ctl calls must use the tuple variables (lx/ly/ex/ey/ew/eh).
    let (_, unresolved) = parse_ctl_rects(body, &src.consts, &HashMap::new());
    assert_eq!(
        unresolved.len(),
        2,
        "checksum loop must have exactly the label + edit ctl calls"
    );
    assert_eq!(unresolved[0].args[3].trim(), "lx");
    assert_eq!(unresolved[0].args[4].trim(), "ly");
    assert_eq!(unresolved[1].args[3].trim(), "ex");
    assert_eq!(unresolved[1].args[4].trim(), "ey");
    assert_eq!(unresolved[1].args[5].trim(), "ew");
    assert_eq!(unresolved[1].args[6].trim(), "eh");
}

#[test]
fn wue_checkboxes_match_figma() {
    // The 6 checkboxes are built in a loop: `let mut y = 72;`,
    // pitch `y += 19;`, and after the 3rd checkbox the username edit
    // is inserted (`y += 31;`). Simulate the loop and compare the
    // derived positions with the spec.
    let src = sources();
    let exp = load_expected();
    let dlg = exp
        .get("dialogs")
        .unwrap()
        .as_arr()
        .iter()
        .find(|d| matches!(d.get("name").unwrap(), Json::Str(s) if s == "wue"))
        .unwrap();
    let body = fn_body(&src.dialogs, "show_wue").expect("show_wue not found");
    let spec = dlg.get("wue_loop").unwrap();
    let start_y = ints_on_line(body, "let mut y =")[0];
    assert_eq!(start_y, expect_i64(spec, "start_y"), "WUE first checkbox y");
    let steps: Vec<i64> = body
        .lines()
        .filter(|l| l.trim_start().starts_with("y +="))
        .map(|l| ints_on_line(l, "y +=")[0])
        .collect();
    assert!(
        steps.contains(&expect_i64(spec, "pitch")),
        "WUE checkbox pitch {}px not found (steps: {steps:?})",
        expect_i64(spec, "pitch")
    );
    assert!(
        steps.contains(&expect_i64(spec, "insert_step")),
        "WUE username-edit insert step {}px not found",
        expect_i64(spec, "insert_step")
    );
    assert_eq!(
        count_occurrences(body, "if i == 2"),
        1,
        "username edit must be inserted after checkbox index 2"
    );
    let pitch = expect_i64(spec, "pitch");
    let insert_step = expect_i64(spec, "insert_step");
    let insert_after = expect_i64(spec, "insert_after_index");
    let mut y = start_y;
    let mut ys = Vec::new();
    let mut edit_y = 0;
    for i in 0..6 {
        ys.push(y);
        y += pitch;
        if i == insert_after {
            edit_y = y;
            y += insert_step;
        }
    }
    let want_ys: Vec<i64> = spec
        .get("checkbox_ys")
        .unwrap()
        .as_arr()
        .iter()
        .map(|v| v.as_num())
        .collect();
    assert_eq!(
        ys, want_ys,
        "WUE checkbox ys: expected {want_ys:?}, loop gives {ys:?}"
    );
    let cb = spec.get("checkbox").unwrap();
    let (_, unresolved) = parse_ctl_rects(body, &src.consts, &HashMap::new());
    assert_eq!(
        unresolved.len(),
        2,
        "WUE loop must have exactly the checkbox + name-edit ctl calls"
    );
    let checkbox_call = &unresolved[0];
    assert_eq!(
        checkbox_call.args[3].trim(),
        expect_i64(cb, "x").to_string(),
        "WUE checkbox x"
    );
    assert_eq!(
        checkbox_call.args[4].trim(),
        "y",
        "WUE checkbox y must be the loop variable"
    );
    assert_eq!(
        checkbox_call.args[5].trim(),
        expect_i64(cb, "w").to_string(),
        "WUE checkbox w"
    );
    assert_eq!(
        checkbox_call.args[6].trim(),
        expect_i64(cb, "h").to_string(),
        "WUE checkbox h"
    );
    let name_edit = spec.get("name_edit").unwrap();
    let edit_call = &unresolved[1];
    assert_eq!(
        edit_call.args[3].trim(),
        expect_i64(name_edit, "x").to_string(),
        "WUE name-edit x"
    );
    assert_eq!(
        edit_call.args[4].trim(),
        "y",
        "WUE name-edit y must be the loop variable"
    );
    assert_eq!(
        edit_call.args[5].trim(),
        expect_i64(name_edit, "w").to_string(),
        "WUE name-edit w"
    );
    assert_eq!(
        edit_call.args[6].trim(),
        expect_i64(name_edit, "h").to_string(),
        "WUE name-edit h"
    );
    assert_eq!(
        edit_y,
        expect_i64(name_edit, "y"),
        "WUE name-edit y: loop gives {edit_y}px, spec says {}px",
        expect_i64(name_edit, "y")
    );
}

#[test]
fn selection_and_list_formulas_match_figma() {
    let src = sources();
    let exp = load_expected();
    let dialogs = exp.get("dialogs").unwrap().as_arr();
    let sel = dialogs
        .iter()
        .find(|d| matches!(d.get("name").unwrap(), Json::Str(s) if s == "selection"))
        .unwrap();
    let list = dialogs
        .iter()
        .find(|d| matches!(d.get("name").unwrap(), Json::Str(s) if s == "list"))
        .unwrap();

    // --- Selection: buttons_y = max(74 + n*24 + username?56 + editions?56, 122); h = buttons_y + 34.
    let sel_body = fn_body(&src.dialogs, "show_selection").expect("show_selection not found");
    let f = sel.get("selection_formula").unwrap();
    let base_pitch = ints_on_line(sel_body, "let mut buttons_y =");
    assert_eq!(
        base_pitch,
        vec![expect_i64(f, "buttons_base"), expect_i64(f, "row_pitch")],
        "selection buttons_y base/pitch"
    );
    assert_eq!(
        count_occurrences(sel_body, "buttons_y += 56;"),
        2,
        "selection must add 56px once for username and once for editions"
    );
    assert_eq!(
        ints_on_line(sel_body, "buttons_y = buttons_y.max("),
        vec![expect_i64(f, "min_buttons_y")],
        "selection min buttons_y"
    );
    assert_eq!(
        ints_on_line(sel_body, "let h = buttons_y +"),
        vec![expect_i64(f, "height_pad")],
        "selection height pad"
    );
    assert_eq!(
        ints_on_line(sel_body, "let mut y ="),
        vec![expect_i64(f, "first_choice_y")],
        "selection first choice y"
    );
    assert_eq!(
        count_occurrences(sel_body, "y += 24;"),
        1,
        "selection choice pitch"
    );
    let (_, sel_unresolved) = parse_ctl_rects(sel_body, &src.consts, &HashMap::new());
    assert_eq!(sel_unresolved.len(), 5, "selection loop/conditional blocks must have exactly 5 ctl calls (choice, username label+edit, edition label+combo)");
    let choice = f.get("choice").unwrap();
    assert_eq!(
        sel_unresolved[0].args[3].trim(),
        expect_i64(choice, "x").to_string()
    );
    assert_eq!(sel_unresolved[0].args[4].trim(), "y");
    assert_eq!(
        sel_unresolved[0].args[5].trim(),
        expect_i64(choice, "w").to_string()
    );
    assert_eq!(
        sel_unresolved[0].args[6].trim(),
        expect_i64(choice, "h").to_string()
    );
    let uname_label = f.get("username_label").unwrap();
    let uname_edit = f.get("username_edit").unwrap();
    assert_eq!(
        sel_unresolved[1].args[3].trim(),
        expect_i64(uname_label, "x").to_string()
    );
    assert_eq!(
        sel_unresolved[1].args[5].trim(),
        expect_i64(uname_label, "w").to_string()
    );
    assert_eq!(
        sel_unresolved[1].args[6].trim(),
        expect_i64(uname_label, "h").to_string()
    );
    assert_eq!(
        sel_unresolved[2].args[3].trim(),
        expect_i64(uname_edit, "x").to_string()
    );
    assert_eq!(
        sel_unresolved[2].args[4].trim(),
        "y + 24",
        "username edit sits 24px below its label"
    );
    assert_eq!(
        sel_unresolved[2].args[5].trim(),
        expect_i64(uname_edit, "w").to_string()
    );
    assert_eq!(
        sel_unresolved[2].args[6].trim(),
        expect_i64(uname_edit, "h").to_string()
    );
    let ed_label = f.get("edition_label").unwrap();
    let ed_combo = f.get("edition_combo").unwrap();
    assert_eq!(
        sel_unresolved[3].args[3].trim(),
        expect_i64(ed_label, "x").to_string()
    );
    assert_eq!(
        sel_unresolved[3].args[5].trim(),
        expect_i64(ed_label, "w").to_string()
    );
    assert_eq!(
        sel_unresolved[3].args[6].trim(),
        expect_i64(ed_label, "h").to_string()
    );
    assert_eq!(
        sel_unresolved[4].args[3].trim(),
        expect_i64(ed_combo, "x").to_string()
    );
    assert_eq!(
        sel_unresolved[4].args[4].trim(),
        "y + 24",
        "edition combo sits 24px below its label"
    );
    assert_eq!(
        sel_unresolved[4].args[5].trim(),
        expect_i64(ed_combo, "w").to_string()
    );
    assert_eq!(
        sel_unresolved[4].args[6].trim(),
        expect_i64(ed_combo, "h").to_string()
    );
    for row in f.get("heights").unwrap().as_arr() {
        let n = row.get("n").unwrap().as_num();
        let username = row.get("username").unwrap().as_bool();
        let editions = row.get("editions").unwrap().as_bool();
        let mut buttons_y = expect_i64(f, "buttons_base") + n * expect_i64(f, "row_pitch");
        if username {
            buttons_y += expect_i64(f, "extra_username");
        }
        if editions {
            buttons_y += expect_i64(f, "extra_editions");
        }
        buttons_y = buttons_y.max(expect_i64(f, "min_buttons_y"));
        let h = buttons_y + expect_i64(f, "height_pad");
        assert_eq!(
            buttons_y,
            row.get("buttons_y").unwrap().as_num(),
            "selection buttons_y for n={n} username={username} editions={editions}"
        );
        assert_eq!(
            h,
            row.get("h").unwrap().as_num(),
            "selection height for n={n} username={username} editions={editions}"
        );
    }
    for spot in f.get("block_spots").unwrap().as_arr() {
        let n = spot.get("n").unwrap().as_num();
        let username = spot.get("username").unwrap().as_bool();
        let editions = spot.get("editions").unwrap().as_bool();
        let mut y = expect_i64(f, "first_choice_y") + n * expect_i64(f, "row_pitch");
        if username {
            if let Some(want) = spot.get("username_label_y") {
                assert_eq!(y, want.as_num(), "selection username label y for n={n}");
            }
            if let Some(want) = spot.get("username_edit_y") {
                assert_eq!(
                    y + expect_i64(uname_edit, "dy"),
                    want.as_num(),
                    "selection username edit y for n={n}"
                );
            }
            y += expect_i64(f, "username_block");
        }
        if editions {
            if let Some(want) = spot.get("edition_label_y") {
                assert_eq!(
                    y,
                    want.as_num(),
                    "selection edition label y for n={n} username={username}"
                );
            }
            if let Some(want) = spot.get("edition_combo_y") {
                assert_eq!(
                    y + expect_i64(ed_combo, "dy"),
                    want.as_num(),
                    "selection edition combo y for n={n} username={username}"
                );
            }
        }
    }

    // --- List: buttons_y = 57 + n*21; h = buttons_y + 36.
    let list_body = fn_body(&src.dialogs, "show_list").expect("show_list not found");
    let lf = list.get("list_formula").unwrap();
    let lbase = ints_on_line(list_body, "let buttons_y =");
    assert_eq!(
        lbase,
        vec![expect_i64(lf, "buttons_base"), expect_i64(lf, "row_pitch")],
        "list buttons_y base/pitch"
    );
    assert_eq!(
        ints_on_line(list_body, "let h = buttons_y +"),
        vec![expect_i64(lf, "height_pad")],
        "list height pad"
    );
    assert_eq!(
        ints_on_line(list_body, "let mut y ="),
        vec![expect_i64(lf, "first_item_y")],
        "list first item y"
    );
    assert_eq!(
        count_occurrences(list_body, "y += 21;"),
        1,
        "list item pitch"
    );
    let (_, list_unresolved) = parse_ctl_rects(list_body, &src.consts, &HashMap::new());
    assert_eq!(
        list_unresolved.len(),
        1,
        "list loop must have exactly the item ctl call"
    );
    let item = lf.get("item").unwrap();
    assert_eq!(
        list_unresolved[0].args[3].trim(),
        expect_i64(item, "x").to_string()
    );
    assert_eq!(list_unresolved[0].args[4].trim(), "y");
    assert_eq!(
        list_unresolved[0].args[5].trim(),
        expect_i64(item, "w").to_string()
    );
    assert_eq!(
        list_unresolved[0].args[6].trim(),
        expect_i64(item, "h").to_string()
    );
    for row in lf.get("heights").unwrap().as_arr() {
        let n = row.get("n").unwrap().as_num();
        let buttons_y = expect_i64(lf, "buttons_base") + n * expect_i64(lf, "row_pitch");
        let h = buttons_y + expect_i64(lf, "height_pad");
        assert_eq!(
            buttons_y,
            row.get("buttons_y").unwrap().as_num(),
            "list buttons_y for n={n}"
        );
        assert_eq!(h, row.get("h").unwrap().as_num(), "list height for n={n}");
    }
}
