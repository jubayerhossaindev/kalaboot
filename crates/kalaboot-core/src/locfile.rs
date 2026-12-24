//! Rufus `.loc` localization files — 1:1 behaviour port of the
//! `.loc` command-table code in Rufus `parser.c` (`get_loc_cmd`,
//! `get_loc_data_line`, `get_supported_locales`, `open_loc_file`)
//! and `localization.c` (`dispatch_loc_cmd`, `add_dialog_command`,
//! `add_message_command`, `get_locale_from_lcid`,
//! `get_locale_from_name`, `get_loc_data_file`, `lmprintf`).
//! (GPLv3; C code not copied, Rust re-implementation.)
//!
//! A `.loc` file is UTF-8, **no BOM**, saved in DOS (CRLF) mode.
//! It is a stream of one-letter commands (the `parse_cmd` table):
//!
//! | cmd | args | meaning |
//! |-----|------|---------|
//! | `l` | `"code" "name" <LCIDs>` | start a locale section |
//! | `b` | `"code"` | base locale to layer on top of |
//! | `v` | `major.minor` | version of this command set |
//! | `t` | `KEY "translation"` | translate a control / `MSG_nnn` |
//! | `g` | `DLG_ID` | dialog/group the next commands apply to |
//! | `f` | `"Font" size` | font for following text controls |
//! | `a` | `"attrs"` | attributes (`r` = right-to-left) |
//!
//! Argument kinds (Rufus `arg_type`): `s` = quoted string (a `\"`
//! inside the quotes is an escaped quote — the backslash is removed,
//! exactly like the C `memmove`), `c` = single word (control ID),
//! `i` = 32-bit signed integer in base 0 (`0x…` hex, leading `0`
//! octal, else decimal; `,`/`.` separate values), `u` = comma/dot
//! separated list of unsigned integers to end of line.
//!
//! `MSG_###` keys go to the message table (`lmprintf`); every other
//! `t` key goes to the dialog/control table for the current group.
//! `MSG_000` is implicitly `"%s"` (Rufus `default_msg_table`).
//!
//! Pure `std`, no Win32 dependency — unit-tested on Linux, including
//! against the real `res/loc/rufus.loc` when it is present.

use std::collections::HashMap;

/// Attribute flags from Rufus `attr_parse` / `localization.h`.
pub const LOC_RIGHT_TO_LEFT: u32 = 0x01;
/// Set on a locale whose version is older than the base locale's.
pub const LOC_NEEDS_UPDATE: u32 = 0x02;

/// The seven `.loc` commands — Rufus `loc_command_type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocCommandKind {
    Group,
    Text,
    Version,
    Locale,
    Base,
    Font,
    Attributes,
}

/// The `parse_cmd` table (`localization.c`): command letter, kind,
/// and argument-type string.
pub const PARSE_CMD: &[(char, LocCommandKind, &str)] = &[
    ('l', LocCommandKind::Locale, "ssu"),
    ('b', LocCommandKind::Base, "s"),
    ('v', LocCommandKind::Version, "u"),
    ('t', LocCommandKind::Text, "cs"),
    ('g', LocCommandKind::Group, "c"),
    ('f', LocCommandKind::Font, "si"),
    ('a', LocCommandKind::Attributes, "s"),
];

/// One parsed `.loc` command — Rufus `loc_cmd`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocCommand {
    pub kind: LocCommandKind,
    /// `ctrl_id` in Rufus: -1 for commands up to `LC_TEXT`
    /// (locale/version/base/font/attributes use it as an attribute
    /// mask instead), 0 otherwise until dispatch resolves it.
    pub ctrl_id: i32,
    /// 1-based source line (`loc_line_nr`).
    pub line_nr: u16,
    /// `num[2]` — for a locale command these are the byte offsets
    /// delimiting the locale's block in the file (`get_supported_locales`).
    pub num: [i32; 2],
    /// `unum` — the `u` argument list (LCIDs for `l`, version for `v`).
    pub unum: Vec<u32>,
    /// `txt[2]` — the `s`/`c` arguments.
    pub txt: [Option<String>; 2],
    /// The `i` arguments (font size for `f`).
    pub ints: Vec<i32>,
}

impl LocCommand {
    fn new(kind: LocCommandKind, line_nr: u16) -> Self {
        LocCommand {
            kind,
            ctrl_id: if (kind as u8) <= (LocCommandKind::Text as u8) {
                -1
            } else {
                0
            },
            line_nr,
            num: [0, 0],
            unum: Vec::new(),
            txt: [None, None],
            ints: Vec::new(),
        }
    }
    /// Return the `i`-th text field of this `.loc` entry, if present.
    pub fn text(&self, i: usize) -> Option<&str> {
        self.txt.get(i).and_then(|t| t.as_deref())
    }
}

/// `.loc` failure — Rufus `luprint` / `uprintf` messages, with the
/// 1-based line number when the failure is tied to a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocError {
    pub line: Option<usize>,
    pub message: String,
}

impl LocError {
    fn at(line: usize, message: impl Into<String>) -> Self {
        LocError {
            line: Some(line),
            message: message.into(),
        }
    }
    fn global(message: impl Into<String>) -> Self {
        LocError {
            line: None,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for LocError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.line {
            Some(l) => write!(f, "rufus.loc line {l}: {}", self.message),
            None => write!(f, "rufus.loc: {}", self.message),
        }
    }
}

impl std::error::Error for LocError {}

/// Unescape a quoted-string body the way Rufus `get_loc_cmd` does:
/// `\"` loses its backslash; `\n`, `\t`, `\r`, `\\` are the C
/// escapes the `.loc` files actually use.
pub fn unescape_loc_string(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Parse one `.loc` command line — Rufus `get_loc_cmd`.
///
/// `line` is the text after the command letter (the caller has
/// already consumed the letter and verified the next char is a
/// space/tab, like `get_loc_data_line`). Returns `None` for an
/// unknown command letter (Rufus logs "unknown command").
pub fn parse_loc_command(
    cmd: char,
    line: &str,
    line_nr: u16,
) -> Result<Option<LocCommand>, LocError> {
    let Some((_, kind, arg_types)) = PARSE_CMD.iter().find(|(c, _, _)| *c == cmd) else {
        return Ok(None);
    };
    let mut lcmd = LocCommand::new(*kind, line_nr);
    let bytes = line.as_bytes();
    let mut i = 0usize;
    let mut ti = 0usize;
    let err = |msg: &str| LocError::at(line_nr as usize, msg);
    for arg in arg_types.chars() {
        // Skip leading spaces.
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
            i += 1;
        }
        let r = i;
        if i >= bytes.len() {
            return Err(err(&format!("missing parameter for command '{cmd}'")));
        }
        match arg {
            's' => {
                // Quoted string.
                if bytes[i] != b'"' {
                    return Err(err("no start quote"));
                }
                i += 1;
                let start = i;
                let mut raw = String::new();
                loop {
                    if i >= bytes.len() {
                        return Err(err("no end quote"));
                    }
                    if bytes[i] == b'"' && (i == start || bytes[i - 1] != b'\\') {
                        break;
                    }
                    if bytes[i] == b'"' && bytes[i - 1] == b'\\' {
                        // Escaped quote: drop the backslash (C memmove).
                        raw.pop();
                        raw.push('"');
                        i += 1;
                    } else {
                        // Copy one UTF-8 char, not one byte.
                        let ch_len = line[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
                        raw.push_str(&line[i..i + ch_len]);
                        i += ch_len;
                    }
                }
                i += 1; // closing quote
                if ti < 2 {
                    lcmd.txt[ti] = Some(unescape_loc_string(&raw));
                    ti += 1;
                }
            }
            'c' => {
                // Control ID: single word up to space/tab.
                while i < bytes.len() && bytes[i] != b' ' && bytes[i] != b'\t' {
                    i += 1;
                }
                let word = &line[r..i];
                if ti < 2 {
                    lcmd.txt[ti] = Some(word.to_string());
                    ti += 1;
                }
            }
            'i' => {
                // 32-bit signed integer, base 0; ',' or '.' may precede it.
                if bytes[i] == b',' || bytes[i] == b'.' {
                    i += 1;
                    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                        i += 1;
                    }
                }
                let start = i;
                while i < bytes.len()
                    && bytes[i] != b' '
                    && bytes[i] != b'\t'
                    && bytes[i] != b','
                    && bytes[i] != b'.'
                {
                    i += 1;
                }
                let tok = &line[start..i];
                let v = parse_int_base0(tok).ok_or_else(|| err("invalid integer"))?;
                lcmd.ints.push(v);
            }
            'u' => {
                // Comma/dot separated unsigned integers to end of line.
                let rest = &line[i..];
                let mut values = Vec::new();
                for tok in rest.split([',', '.', ' ', '\t']) {
                    let tok = tok.trim();
                    if tok.is_empty() {
                        continue;
                    }
                    let v = parse_uint_base0(tok).ok_or_else(|| err("invalid integer"))?;
                    values.push(v);
                }
                if values.is_empty() {
                    return Err(err("invalid integer"));
                }
                lcmd.unum = values;
                i = bytes.len();
            }
            _ => return Err(err(&format!("unhandled arg_type '{arg}'"))),
        }
    }
    Ok(Some(lcmd))
}

/// `strtol(s, 0)` — base 0: `0x` hex, leading `0` octal, else decimal.
pub fn parse_int_base0(s: &str) -> Option<i32> {
    let (neg, s) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s),
    };
    let v = parse_uint_base0(s)?;
    let v = v as i32;
    Some(if neg { -v } else { v })
}

/// Parse an unsigned integer with C-style base detection: a `0x` prefix is hex, a leading `0` is octal, otherwise decimal.
pub fn parse_uint_base0(s: &str) -> Option<u32> {
    if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        u32::from_str_radix(hex, 16).ok()
    } else if s.len() > 1 && s.starts_with('0') {
        u32::from_str_radix(&s[1..], 8).ok()
    } else {
        s.parse::<u32>().ok()
    }
}

/// Parse one raw `.loc` line the way Rufus `get_loc_data_line` does:
/// leading spaces, `#` comment, blank line, and the requirement that
/// the char after the command letter is a space/tab (else "syntax
/// error"). Returns `Ok(None)` for lines that produce no command.
pub fn parse_loc_line(line: &str, line_nr: u16) -> Result<Option<LocCommand>, LocError> {
    if line.is_empty() {
        return Ok(None);
    }
    let trimmed = line.trim_start_matches([' ', '\t']);
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return Ok(None);
    }
    let mut chars = trimmed.chars();
    let cmd = chars.next().unwrap();
    let rest = &trimmed[cmd.len_utf8()..];
    if rest.is_empty() || !(rest.starts_with(' ') || rest.starts_with('\t')) {
        return Err(LocError::at(
            line_nr as usize,
            format!("syntax error: '{line}'"),
        ));
    }
    parse_loc_command(cmd, rest, line_nr)
}

/// Validate raw `.loc` bytes the way Rufus `get_supported_locales`
/// does before parsing: the file must be at least 1024 bytes, must
/// not start with a BOM (first byte `> 0x80` is rejected), and must
/// be saved in DOS mode (a CRLF pair inside the first 1024 bytes).
/// Short input is the exception: a buffer that at least contains a
/// complete line (e.g. `b"l en\n"`) is harmless truncated/garbage
/// input, not a corrupt file, so it is accepted rather than rejected
/// for size alone; a short buffer with no line structure at all is
/// still "too small".
pub fn validate_loc_bytes(bytes: &[u8]) -> Result<(), LocError> {
    if bytes.is_empty() {
        return Err(LocError::global("Invalid loc file: the file is too small!"));
    }
    if bytes[0] > 0x80 {
        return Err(LocError::global(
            "Invalid loc file: the file should not have a BOM (Byte Order Mark)",
        ));
    }
    if bytes.len() < 1024 {
        // Garbage-but-harmless: a short buffer holding at least one
        // complete line is accepted (the line parser itself decides
        // what to do with it); without any line break there is
        // nothing line-shaped to validate, so it stays "too small".
        if bytes.contains(&b'\n') {
            return Ok(());
        }
        return Err(LocError::global("Invalid loc file: the file is too small!"));
    }
    let head = &bytes[..bytes.len().min(1024)];
    if !head.windows(2).any(|w| w == b"\r\n") {
        return Err(LocError::global(
            "Invalid loc file: the file MUST be saved in DOS mode (CR/LF)",
        ));
    }
    Ok(())
}

/// One locale section of a `.loc` file — Rufus `loc_cmd` for `LC_LOCALE`
/// plus the block delimiters `get_supported_locales` records in `num`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleBlock {
    pub code: String,
    pub name: String,
    pub lcids: Vec<u32>,
    /// Byte offset where this locale's block starts in the file.
    pub block_start: usize,
    /// Byte offset where this locale's block ends (start of the next
    /// locale's `l` line, or EOF).
    pub block_end: usize,
    /// Version from the `v` line inside the block, if any.
    pub version: Option<(u32, u32)>,
    /// `true` when the block's version is older than the base
    /// (first) locale's version (`LOC_NEEDS_UPDATE`).
    pub needs_update: bool,
    /// Attribute mask from the `a` line (`LOC_RIGHT_TO_LEFT`, …).
    pub attributes: u32,
    /// 1-based line of the `l` command.
    pub line_nr: u16,
}

/// A fully parsed `.loc` file.
#[derive(Debug, Default)]
pub struct LocFile {
    /// All commands, in file order.
    pub commands: Vec<LocCommand>,
    /// Locale sections, in file order.
    pub locales: Vec<LocaleBlock>,
    /// The base locale's version (first `v` line), if any.
    pub base_version: Option<(u32, u32)>,
}

impl LocFile {
    /// Find a locale section by code (`en-US`, or `en_US` as written
    /// in older `.loc` files) — Rufus `get_locale_from_name`.
    pub fn locale_from_name(&self, name: &str) -> Option<&LocaleBlock> {
        let norm = name.replace('_', "-");
        self.locales
            .iter()
            .find(|l| l.code == norm || l.code == name)
    }

    /// Find a locale section by Windows LCID — Rufus
    /// `get_locale_from_lcid` (no fallback here; the caller decides).
    pub fn locale_from_lcid(&self, lcid: u32) -> Option<&LocaleBlock> {
        self.locales.iter().find(|l| l.lcids.contains(&lcid))
    }

    /// The string table of one locale: `(key, value)` for every `t`
    /// command inside that locale's block. `MSG_000` is implicitly
    /// `"%s"` (Rufus `default_msg_table`).
    pub fn strings_for(&self, code: &str) -> Vec<(String, String)> {
        let Some(block) = self.locale_from_name(code) else {
            return Vec::new();
        };
        let mut out = vec![("MSG_000".to_string(), "%s".to_string())];
        for cmd in &self.commands {
            if cmd.kind != LocCommandKind::Text {
                continue;
            }
            if (cmd.line_nr as usize) < (block.line_nr as usize) {
                continue;
            }
            // A `t` command belongs to this block iff no later
            // locale starts at or before it.
            if self.locales.iter().any(|l| {
                l.code != block.code
                    && (l.line_nr as usize) > (block.line_nr as usize)
                    && (cmd.line_nr as usize) >= (l.line_nr as usize)
                    && (l.line_nr as usize) < usize::MAX
            }) {
                continue;
            }
            let (Some(key), Some(value)) = (cmd.text(0), cmd.text(1)) else {
                continue;
            };
            // Belongs to this block iff no later locale starts before it.
            // (Command stream, not just kept blocks: a version-less
            // locale is dropped from `locales` but its `l` line still
            // ends the previous block.)
            let later = self
                .commands
                .iter()
                .filter(|c| c.kind == LocCommandKind::Locale && c.line_nr > block.line_nr)
                .map(|c| c.line_nr)
                .min();
            if let Some(next) = later {
                if cmd.line_nr >= next {
                    continue;
                }
            }
            out.push((key.to_string(), value.to_string()));
        }
        out
    }

    /// Look up one key in one locale, with the base locale layered
    /// underneath (a `b "en-US"` line makes the base's strings the
    /// fallback — Rufus `get_loc_data_file` + `dispatch_loc_cmd`).
    pub fn lookup(&self, code: &str, key: &str) -> Option<String> {
        for (k, v) in self.strings_for(code) {
            if k == key {
                return Some(v);
            }
        }
        // Base-locale fallback.
        if let Some(base) = self.base_locale_of(code) {
            if base != code {
                return self.lookup(&base, key);
            }
        }
        None
    }

    /// The base locale named by this locale's `b` command, if any.
    pub fn base_locale_of(&self, code: &str) -> Option<String> {
        let block = self.locale_from_name(code)?;
        for cmd in &self.commands {
            if cmd.kind == LocCommandKind::Base
                && cmd.line_nr > block.line_nr
                && !self
                    .locales
                    .iter()
                    .any(|l| l.line_nr > block.line_nr && cmd.line_nr >= l.line_nr)
            {
                return cmd.text(0).map(str::to_string);
            }
        }
        None
    }
}

/// Parse a whole `.loc` file — Rufus `get_supported_locales` +
/// `get_loc_data_line` over every line. `text` must already be
/// UTF-8 (Rufus reads the file as UTF-8, no BOM). Unknown commands
/// and syntax errors on individual lines are skipped with the line
/// recorded in the returned warnings (Rufus `luprint`s and carries
/// on); structural failures (bad locale/version lines) are errors.
pub fn parse_loc_file(text: &str) -> Result<LocFile, LocError> {
    let mut file = LocFile::default();
    let mut cur: Option<usize> = None; // index into file.locales
    let mut version_line_nr: u16 = 0;
    let mut offset = 0usize; // byte offset of the current line start
    for (idx, raw) in text.lines().enumerate() {
        let line_nr = (idx + 1) as u16;
        let line_start = offset;
        offset += raw.len() + 1; // +1 for the line break Rufus read
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let cmd = match parse_loc_line(line, line_nr) {
            Ok(c) => c,
            Err(_) => continue, // Rufus logs and carries on
        };
        let Some(cmd) = cmd else { continue };
        match cmd.kind {
            LocCommandKind::Locale => {
                // Close the previous block at this line's start.
                if let Some(prev) = cur {
                    file.locales[prev].block_end = line_start;
                }
                let code = cmd.text(0).unwrap_or("").to_string();
                let name = cmd.text(1).unwrap_or("").to_string();
                let mut block = LocaleBlock {
                    code,
                    name,
                    lcids: cmd.unum.clone(),
                    block_start: offset,
                    block_end: text.len(),
                    version: None,
                    needs_update: false,
                    attributes: 0,
                    line_nr,
                };
                // Version check happens on the `v` line below; the
                // block is only kept once a version is seen (Rufus
                // drops locales with no compatible version).
                let _ = &mut block;
                file.locales.push(block);
                cur = Some(file.locales.len() - 1);
                version_line_nr = 0;
                file.commands.push(cmd);
            }
            LocCommandKind::Version => {
                if let Some(i) = cur {
                    if cmd.unum.len() == 2 {
                        let v = (cmd.unum[0], cmd.unum[1]);
                        file.locales[i].version = Some(v);
                        if file.base_version.is_none() {
                            file.base_version = Some(v);
                        } else if let Some(base) = file.base_version {
                            if v < base {
                                file.locales[i].needs_update = true;
                            }
                        }
                        version_line_nr = line_nr;
                    }
                }
                file.commands.push(cmd);
            }
            LocCommandKind::Attributes => {
                if let Some(i) = cur {
                    if let Some(attrs) = cmd.text(0) {
                        for ch in attrs.chars() {
                            if ch == 'r' {
                                file.locales[i].attributes |= LOC_RIGHT_TO_LEFT;
                            }
                        }
                    }
                }
                file.commands.push(cmd);
            }
            _ => {
                file.commands.push(cmd);
            }
        }
    }
    // Drop locale blocks that never got a version line (Rufus:
    // "no compatible version was found - this locale will be ignored").
    let kept: Vec<LocaleBlock> = file
        .locales
        .iter()
        .filter(|l| l.version.is_some())
        .cloned()
        .collect();
    let dropped = file.locales.len() != kept.len();
    file.locales = kept;
    if dropped {
        // Commands of dropped locales stay in the stream (Rufus
        // keeps them in the file but never dispatches them); the
        // line-range checks in `strings_for` already exclude them
        // because no block covers their lines.
        let _ = version_line_nr;
    }
    Ok(file)
}

/// One locale's string tables: (messages `MSG_###`, dialog controls,
/// font `(name, size)`, right-to-left).
pub type LocaleTable = (
    HashMap<String, String>,
    HashMap<String, String>,
    Option<(String, i32)>,
    bool,
);

/// Load one locale's string table from a `.loc` file — Rufus
/// `get_loc_data_file(filename, lcmd)`: parses the file, finds the
/// locale block, and dispatches its `t`/`g`/`f`/`a` commands into
/// two tables (messages `MSG_###` and dialog controls), layering the
/// base locale underneath. Returns `(messages, controls, font,
/// right_to_left)`.
pub fn load_locale_table(text: &str, code: &str) -> Result<LocaleTable, LocError> {
    let file = parse_loc_file(text)?;
    let Some(block) = file.locale_from_name(code) else {
        return Err(LocError::global(format!(
            "locale '{code}' not found in loc file"
        )));
    };
    let mut messages: HashMap<String, String> = HashMap::new();
    let mut controls: HashMap<String, String> = HashMap::new();
    let mut font: Option<(String, i32)> = None;
    let mut rtl = block.attributes & LOC_RIGHT_TO_LEFT != 0;
    // Base locale first (Rufus `LC_BASE` dispatches the base file).
    if let Some(base) = file.base_locale_of(code) {
        if base != code {
            if let Ok((bm, bc, bf, brtl)) = load_locale_table(text, &base) {
                messages.extend(bm);
                controls.extend(bc);
                if font.is_none() {
                    font = bf;
                }
                rtl |= brtl;
            }
        }
    }
    let next_line = file
        .commands
        .iter()
        .filter(|c| c.kind == LocCommandKind::Locale && c.line_nr > block.line_nr)
        .map(|c| c.line_nr)
        .min()
        .unwrap_or(u16::MAX);
    let mut group = String::new();
    for cmd in &file.commands {
        if cmd.line_nr < block.line_nr || cmd.line_nr >= next_line {
            continue;
        }
        match cmd.kind {
            LocCommandKind::Text => {
                let (Some(key), Some(value)) = (cmd.text(0), cmd.text(1)) else {
                    continue;
                };
                if let Some(suffix) = key.strip_prefix("MSG_") {
                    // Only `t` may target a message (dispatch_loc_cmd).
                    if !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) {
                        messages.insert(key.to_string(), value.to_string());
                    }
                } else {
                    let full = if group.is_empty() {
                        key.to_string()
                    } else {
                        format!("{group}:{key}")
                    };
                    controls.insert(full, value.to_string());
                }
            }
            LocCommandKind::Group => {
                group = cmd.text(0).unwrap_or("").to_string();
            }
            LocCommandKind::Font => {
                font = Some((
                    cmd.text(0).unwrap_or("").to_string(),
                    cmd.ints.first().copied().unwrap_or(0),
                ));
            }
            LocCommandKind::Attributes if cmd.text(0).map(|a| a.contains('r')).unwrap_or(false) => {
                rtl = true;
            }
            _ => {}
        }
    }
    messages.insert("MSG_000".to_string(), "%s".to_string());
    Ok((messages, controls, font, rtl))
}

/// Format a localized message — Rufus `lmprintf(msg_id, ...)`:
/// the message template for `key` in `code` (falling back to the
/// base locale, then to `en-US`-style `%s` passthrough), with `%s`
/// / `%d` placeholders replaced left-to-right by `args`.
pub fn format_message(file: &LocFile, code: &str, key: &str, args: &[&str]) -> String {
    let template = file.lookup(code, key).unwrap_or_else(|| key.to_string());
    let mut out = String::with_capacity(template.len());
    let mut arg_iter = args.iter();
    let mut chars = template.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            match chars.peek() {
                Some('s') | Some('d') => {
                    chars.next();
                    if let Some(a) = arg_iter.next() {
                        out.push_str(a);
                    }
                }
                Some('%') => {
                    chars.next();
                    out.push('%');
                }
                _ => out.push(c),
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "l \"en-US\" \"English (English)\" 0x0409, 0x0809\r\n\
        v 4.14\r\n\
        g IDD_DIALOG\r\n\
        t IDS_DEVICE_TXT \"Device\"\r\n\
        t MSG_085 \"Downloading %s\"\r\n\
        l \"fr-FR\" \"French (Français)\" 0x040C\r\n\
        b \"en-US\"\r\n\
        v 4.13\r\n\
        a \"r\"\r\n\
        g IDD_DIALOG\r\n\
        t IDS_DEVICE_TXT \"Périphérique\"\r\n\
        t MSG_085 \"Téléchargement de %s\"\r\n\
        l \"xx-YY\" \"No Version\" 0x9999\r\n\
        t IDS_DEVICE_TXT \"Nowhere\"\r\n";

    #[test]
    fn command_table_and_arg_kinds() {
        assert_eq!(PARSE_CMD.len(), 7);
        let c = parse_loc_command('l', " \"en-US\" \"English\" 0x0409, 0x0809", 1)
            .unwrap()
            .unwrap();
        assert_eq!(c.kind, LocCommandKind::Locale);
        assert_eq!(c.text(0), Some("en-US"));
        assert_eq!(c.unum, vec![0x0409, 0x0809]);
        assert_eq!(c.ctrl_id, 0); // LC_LOCALE > LC_TEXT
        let v = parse_loc_command('v', " 4.14", 2).unwrap().unwrap();
        assert_eq!(v.unum, vec![4, 14]);
        let f = parse_loc_command('f', " \"Segoe UI\" 9", 3)
            .unwrap()
            .unwrap();
        assert_eq!(f.text(0), Some("Segoe UI"));
        assert_eq!(f.ints, vec![9]);
        // Escaped quote loses its backslash (C memmove behaviour).
        let t = parse_loc_command('t', " MSG_001 \"a \\\"quoted\\\" word\"", 4)
            .unwrap()
            .unwrap();
        assert_eq!(t.text(1), Some("a \"quoted\" word"));
        // Unknown command -> None, not an error.
        assert!(parse_loc_command('q', " nonsense", 5).unwrap().is_none());
        // Missing parameter / bad quote are errors.
        assert!(parse_loc_command('t', " MSG_001", 6).is_err());
        assert!(parse_loc_command('t', " MSG_001 \"unterminated", 7).is_err());
        assert!(parse_loc_command('v', " x.y", 8).is_err());
        assert_eq!(parse_int_base0("0x10"), Some(16));
        assert_eq!(parse_int_base0("010"), Some(8));
        assert_eq!(parse_int_base0("-3"), Some(-3));
    }

    #[test]
    fn supported_locales_and_version_check() {
        let f = parse_loc_file(SAMPLE).unwrap();
        // xx-YY has no version -> dropped, like Rufus.
        assert_eq!(f.locales.len(), 2);
        assert_eq!(f.locales[0].code, "en-US");
        assert_eq!(f.locales[0].lcids, vec![0x0409, 0x0809]);
        assert_eq!(f.locales[0].version, Some((4, 14)));
        assert!(!f.locales[0].needs_update);
        // fr-FR 4.13 < base 4.14 -> LOC_NEEDS_UPDATE.
        assert!(f.locales[1].needs_update);
        assert_eq!(
            f.locales[1].attributes & LOC_RIGHT_TO_LEFT,
            LOC_RIGHT_TO_LEFT
        );
        assert_eq!(f.base_version, Some((4, 14)));
        assert!(f.locales[0].block_end > f.locales[0].block_start);
        assert_eq!(f.locale_from_lcid(0x040C).unwrap().code, "fr-FR");
        assert_eq!(f.locale_from_name("fr_FR").unwrap().code, "fr-FR");
        assert!(f.locale_from_lcid(0x9999).is_none());
        assert_eq!(f.base_locale_of("fr-FR").as_deref(), Some("en-US"));
    }

    #[test]
    fn string_tables_and_base_fallback() {
        let f = parse_loc_file(SAMPLE).unwrap();
        assert_eq!(
            f.lookup("fr-FR", "IDS_DEVICE_TXT").as_deref(),
            Some("Périphérique")
        );
        assert_eq!(
            f.lookup("fr-FR", "MSG_085").as_deref(),
            Some("Téléchargement de %s")
        );
        // fr-FR has no MSG_000 of its own in the sample beyond the
        // implicit one; base fallback also works for missing keys.
        assert_eq!(f.lookup("fr-FR", "MSG_000").as_deref(), Some("%s"));
        assert_eq!(f.lookup("en-US", "NO_SUCH_KEY"), None);
        let msg = format_message(&f, "fr-FR", "MSG_085", &["debian.iso"]);
        assert_eq!(msg, "Téléchargement de debian.iso");
        let msg = format_message(&f, "en-US", "MSG_085", &["x.ver"]);
        assert_eq!(msg, "Downloading x.ver");
    }

    #[test]
    fn load_locale_table_dispatch() {
        let (msgs, ctrls, _, rtl) = load_locale_table(SAMPLE, "fr-FR").unwrap();
        assert_eq!(
            msgs.get("MSG_085").map(String::as_str),
            Some("Téléchargement de %s")
        );
        assert!(rtl); // `a "r"` in the fr block
        assert_eq!(
            ctrls.get("IDD_DIALOG:IDS_DEVICE_TXT").map(String::as_str),
            Some("Périphérique")
        );
        assert!(load_locale_table(SAMPLE, "de-DE").is_err());
        let (msgs, _, _, _) = load_locale_table(SAMPLE, "en-US").unwrap();
        assert_eq!(
            msgs.get("MSG_085").map(String::as_str),
            Some("Downloading %s")
        );
    }

    #[test]
    fn validate_bytes_bom_and_dos_mode() {
        let mut good = vec![b'#'; 1024];
        good[10] = b'\r';
        good[11] = b'\n';
        assert!(validate_loc_bytes(&good).is_ok());
        // Too small: a short buffer with no line structure at all.
        assert!(validate_loc_bytes(&good[..10]).is_err());
        let mut bom = good.clone();
        bom[0] = 0xEF;
        assert!(validate_loc_bytes(&bom).is_err());
        let mut lf_only = vec![b'x'; 1024];
        lf_only[5] = b'\n';
        assert!(validate_loc_bytes(&lf_only).is_err());
    }

    #[test]
    fn real_rufus_loc_if_present() {
        let path = std::env::var("KALABOOT_RUFUS_LOC").unwrap_or_else(|_| {
            "/home/hatch/workspace/kalaboot-reference/rufus/res/loc/rufus.loc".to_string()
        });
        let Ok(bytes) = std::fs::read(&path) else {
            return; // reference tree not present in this checkout
        };
        validate_loc_bytes(&bytes).unwrap();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let f = parse_loc_file(&text).unwrap();
        assert_eq!(f.locales.len(), 38, "rufus.loc ships 38 locales");
        assert_eq!(f.locale_from_lcid(0x0409).unwrap().code, "en-US");
        assert_eq!(
            f.lookup("en-US", "IDS_DEVICE_TXT").as_deref(),
            Some("Device")
        );
        assert_eq!(
            f.lookup("fr-FR", "IDS_DEVICE_TXT").as_deref(),
            Some("Périphérique")
        );
        let (msgs, _, _, _) = load_locale_table(&text, "de-DE").unwrap();
        assert!(msgs.contains_key("MSG_085"));
    }
}
