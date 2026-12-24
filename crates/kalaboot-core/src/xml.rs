//! Small XML parser — 1:1 behaviour port of Rufus `xml.c` / `xml.h`
//! (ezxml, Aaron Voisine, MIT-licensed in the original; this file is
//! a fresh Rust implementation of the same behaviour, GPLv3).
//!
//! Rufus uses ezxml only to read WIM metadata XML
//! (`PopulateWindowsVersionFromXml`, `PopulateWindowsVersion`, and the
//! edition/language lists in `wue.c`), so this port covers exactly
//! what that needs plus the general ezxml surface:
//!
//! * elements, attributes (single/double quotes), character content
//! * `<!-- comments -->`, `<![CDATA[...]]>`, `<?...?>` processing
//!   instructions, `<!DOCTYPE ...>` (skipped; internal DTD `<!ENTITY>`
//!   declarations are honoured)
//! * entity decoding: `&amp; &lt; &gt; &quot; &apos;`,
//!   `&#NN;` / `&#xNN;`, and DTD-defined entities
//!   (`ezxml_decode`, `ezxml_ent_ok`, `ezxml_internal_dtd`)
//! * UTF-16 input is converted to UTF-8 (`ezxml_str2utf8`)
//! * errors: root tag missing, unclosed tag/comment/CDATA/PI/DOCTYPE,
//!   missing `>` / missing quote, unexpected `<`, mismatched close
//!   tag (`ezxml_err`)
//! * serialisation back to XML with `&` encoding (`ezxml_toxml`,
//!   `ezxml_ampencode`)
//!
//! Differences from ezxml: the tree is owned (`Vec<XmlNode>`, no
//! `next`/`sibling`/`ordered` linked lists — `child` returns the
//! first match and `children_named` iterates the rest, which covers
//! every `ezxml_child` / `ezxml_idx` / `ezxml_get` use in Rufus);
//! text is stored decoded; there is no in-place mutation of the
//! input. Pure `std`, no dependencies. GPLv3.

use std::collections::HashMap;

/// One XML element — `struct ezxml` (`xml.h`).
#[derive(Debug, Clone, PartialEq)]
pub struct XmlNode {
    /// Tag name (`name`).
    pub name: String,
    /// Attributes as (name, value) pairs, in document order (`attr`).
    pub attrs: Vec<(String, String)>,
    /// Character content, entity-decoded (`txt`).
    pub text: String,
    /// Child elements, in document order (`child` chain).
    pub children: Vec<XmlNode>,
    /// Processing instructions seen inside this element, as
    /// (target, data) pairs (`ezxml_pi`).
    pub pis: Vec<(String, String)>,
}

impl XmlNode {
    /// The first child element with `name` — `ezxml_child`.
    pub fn child(&self, name: &str) -> Option<&XmlNode> {
        self.children.iter().find(|c| c.name == name)
    }

    /// All children with `name`, in document order.
    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a XmlNode> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// The text of the first child with `name` — `ezxml_child_val`.
    /// Returns `None` when there is no such child.
    pub fn child_val(&self, name: &str) -> Option<&str> {
        self.child(name).map(|c| c.text.as_str())
    }

    /// The Nth child with the same name as `self` would be found by
    /// `ezxml_idx` — here, the Nth child of the parent is the
    /// caller's job; this helper returns the Nth element of a slice.
    pub fn attr(&self, attr: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == attr)
            .map(|(_, v)| v.as_str())
    }

    /// Serialise this node (and its subtree) back to XML —
    /// `ezxml_toxml`.
    pub fn to_xml(&self) -> String {
        let mut out = String::new();
        self.write_xml(&mut out);
        out
    }

    fn write_xml(&self, out: &mut String) {
        out.push('<');
        out.push_str(&self.name);
        for (n, v) in &self.attrs {
            out.push(' ');
            out.push_str(n);
            out.push_str("=\"");
            out.push_str(&amp_encode(v));
            out.push('"');
        }
        if self.children.is_empty() && self.text.is_empty() {
            out.push_str("/>");
            return;
        }
        out.push('>');
        if !self.text.is_empty() {
            out.push_str(&amp_encode(&self.text));
        }
        for child in &self.children {
            child.write_xml(out);
        }
        out.push_str("</");
        out.push_str(&self.name);
        out.push('>');
    }
}

impl XmlNode {
    /// Build a new empty element — `ezxml_new`.
    pub fn new(name: &str) -> Self {
        XmlNode {
            name: name.to_string(),
            attrs: Vec::new(),
            text: String::new(),
            children: Vec::new(),
            pis: Vec::new(),
        }
    }

    /// Set (or add) an attribute — `ezxml_set_attr`.
    /// Returns the previous value, if the attribute existed.
    pub fn set_attr(&mut self, name: &str, value: &str) -> Option<String> {
        for (n, v) in &mut self.attrs {
            if n == name {
                let old = std::mem::replace(v, value.to_string());
                return Some(old);
            }
        }
        self.attrs.push((name.to_string(), value.to_string()));
        None
    }

    /// Remove an attribute — `ezxml_set_attr(xml, name, NULL)`.
    /// Returns the removed value, if it existed.
    pub fn remove_attr(&mut self, name: &str) -> Option<String> {
        if let Some(i) = self.attrs.iter().position(|(n, _)| n == name) {
            Some(self.attrs.remove(i).1)
        } else {
            None
        }
    }

    /// Replace the character content — `ezxml_set_txt`.
    pub fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
    }

    /// Append a child element — `ezxml_add_child`.
    pub fn insert_child(&mut self, child: XmlNode) {
        self.children.push(child);
    }

    /// Remove the first child with `name` — `ezxml_remove`.
    /// Returns the removed node, if any.
    pub fn remove_child(&mut self, name: &str) -> Option<XmlNode> {
        if let Some(i) = self.children.iter().position(|c| c.name == name) {
            Some(self.children.remove(i))
        } else {
            None
        }
    }

    /// All descendant elements with `name`, depth-first —
    /// the recursive form of `ezxml_get` path traversal.
    pub fn descendants_named<'a>(&'a self, name: &'a str) -> Vec<&'a XmlNode> {
        let mut out = Vec::new();
        self.collect_descendants(name, &mut out);
        out
    }

    fn collect_descendants<'a>(&'a self, name: &'a str, out: &mut Vec<&'a XmlNode>) {
        for child in &self.children {
            if child.name == name {
                out.push(child);
            }
            child.collect_descendants(name, out);
        }
    }
}

/// One step of an `ezxml_get` path: a tag name, optionally followed
/// by an index (the Nth element with that name).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathSeg<'a> {
    /// First element with this name.
    Name(&'a str),
    /// Nth element with this name (0-based).
    Indexed(&'a str, usize),
}

/// Traverse the tree — `ezxml_get` / `ezxml_vget`.
///
/// `path` is a sequence like `[Name("IMAGE"), Indexed("WINDOWS", 0),
/// Name("VERSION"), Name("MAJOR")]`, mirroring the varargs call
/// `ezxml_get(pxml, "IMAGE", index, "WINDOWS", 0, "VERSION", 0,
/// "MAJOR", -1)` in `PopulateWindowsVersionFromXml`. Returns `None`
/// when any step is missing.
pub fn xml_get<'a>(mut node: &'a XmlNode, path: &[PathSeg<'a>]) -> Option<&'a XmlNode> {
    for seg in path {
        let (name, idx) = match *seg {
            PathSeg::Name(n) => (n, 0),
            PathSeg::Indexed(n, i) => (n, i),
        };
        node = node.children_named(name).nth(idx)?;
    }
    Some(node)
}

/// Same as [`xml_get`] but returns the text — `ezxml_get_val`.
pub fn xml_get_val<'a>(node: &'a XmlNode, path: &[PathSeg<'a>]) -> Option<&'a str> {
    xml_get(node, path).map(|n| n.text.as_str())
}

/// The Nth element with the same name as `node` among `siblings` —
/// `ezxml_idx` (index 0 returns the element itself).
pub fn xml_idx(siblings: &[XmlNode], idx: usize) -> Option<&XmlNode> {
    siblings.get(idx)
}

/// Processing instructions for `target` — `ezxml_pi`.
pub fn xml_pi<'a>(node: &'a XmlNode, target: &str) -> Vec<&'a str> {
    node.pis
        .iter()
        .filter(|(t, _)| t == target)
        .map(|(_, d)| d.as_str())
        .collect()
}

/// Encode `&`, `<`, `>`, `"` (and `'` as `&apos;` is left alone —
/// ezxml only encodes what it must) — `ezxml_ampencode`.
pub fn amp_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Parser — `ezxml_parse_str`
// ---------------------------------------------------------------------------

struct Parser {
    /// Input as chars (already UTF-8; see `decode_input`).
    chars: Vec<char>,
    pos: usize,
    /// DTD-defined entities (`ezxml_internal_dtd`).
    entities: HashMap<String, String>,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn starts_with(&self, s: &str) -> bool {
        for (i, ch) in (self.pos..).zip(s.chars()) {
            if self.chars.get(i).copied() != Some(ch) {
                return false;
            }
        }
        true
    }
    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }
    fn error<T>(&self, msg: &str) -> Result<T, String> {
        Err(format!("XML parse error at offset {}: {}", self.pos, msg))
    }

    /// Decode `&...;` sequences in `s` (`ezxml_decode` with `t='&'`).
    fn decode_text(&self, s: &str) -> Result<String, String> {
        decode_entities_in(s, &self.entities, 0)
            .ok_or_else(|| "XML parse error: unknown entity".to_string())
    }

    /// Parse an element starting at `<` (pos points at `<`).
    /// Returns the node, or an error.
    fn parse_element(&mut self) -> Result<XmlNode, String> {
        debug_assert_eq!(self.peek(), Some('<'));
        self.pos += 1;
        let name = self.parse_name()?;
        let mut node = XmlNode {
            name,
            attrs: Vec::new(),
            text: String::new(),
            children: Vec::new(),
            pis: Vec::new(),
        };
        loop {
            self.skip_ws();
            match self.peek() {
                Some('/') => {
                    // Self-closing tag: `/>`.
                    self.pos += 1;
                    if self.peek() != Some('>') {
                        return self.error("missing >");
                    }
                    self.pos += 1;
                    return Ok(node);
                }
                Some('>') => {
                    self.pos += 1;
                    break;
                }
                Some(_) => {
                    // Attribute.
                    let attr_name = self.parse_name()?;
                    self.skip_ws();
                    if self.peek() != Some('=') {
                        return self.error("missing = in attribute");
                    }
                    self.pos += 1;
                    self.skip_ws();
                    let quote = self.peek().ok_or("missing attribute quote")?;
                    if quote != '"' && quote != '\'' {
                        return self.error("missing attribute quote");
                    }
                    self.pos += 1;
                    let mut raw = String::new();
                    loop {
                        match self.peek() {
                            None => return self.error("missing closing quote"),
                            Some(c) if c == quote => {
                                self.pos += 1;
                                break;
                            }
                            Some(c) => {
                                raw.push(c);
                                self.pos += 1;
                            }
                        }
                    }
                    let value = self.decode_text(&raw)?;
                    node.attrs.push((attr_name, value));
                }
                None => return self.error("missing >"),
            }
        }
        // Content: text, children, CDATA, comments, PIs, close tag.
        loop {
            match self.peek() {
                None => return self.error(&format!("unclosed tag <{}>", node.name)),
                Some('<') => {
                    if self.starts_with("<!--") {
                        self.skip_comment()?;
                    } else if self.starts_with("<![CDATA[") {
                        self.pos += "<![CDATA[".len();
                        let start = self.pos;
                        loop {
                            if self.pos >= self.chars.len() {
                                return self.error("unclosed <![CDATA[");
                            }
                            if self.starts_with("]]>") {
                                break;
                            }
                            self.pos += 1;
                        }
                        // CDATA is literal: no entity decoding
                        // (`ezxml_char_content` with `t='c'`).
                        let raw: String = self.chars[start..self.pos].iter().collect();
                        node.text.push_str(&raw);
                        self.pos += 3;
                    } else if self.starts_with("</") {
                        self.pos += 2;
                        let close = self.parse_name()?;
                        self.skip_ws();
                        if self.peek() != Some('>') {
                            return self.error("missing >");
                        }
                        self.pos += 1;
                        if close != node.name {
                            return self.error(&format!(
                                "mismatched close tag </{}> for <{}>",
                                close, node.name
                            ));
                        }
                        return Ok(node);
                    } else if self.starts_with("<?") {
                        self.parse_pi(&mut node)?;
                    } else if self.starts_with("<!") {
                        // DOCTYPE / other declarations inside an
                        // element: skip to the next `>`.
                        self.skip_declaration()?;
                    } else {
                        let child = self.parse_element()?;
                        node.children.push(child);
                    }
                }
                Some(_) => {
                    let start = self.pos;
                    while let Some(c) = self.peek() {
                        if c == '<' {
                            break;
                        }
                        self.pos += 1;
                    }
                    let raw: String = self.chars[start..self.pos].iter().collect();
                    let decoded = self.decode_text(&raw)?;
                    node.text.push_str(&decoded);
                }
            }
        }
    }

    fn parse_name(&mut self) -> Result<String, String> {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_alphanumeric() || matches!(c, '_' | ':' | '-' | '.') {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return self.error("expected a tag or attribute name");
        }
        Ok(self.chars[start..self.pos].iter().collect())
    }

    fn skip_comment(&mut self) -> Result<(), String> {
        debug_assert!(self.starts_with("<!--"));
        self.pos += 4;
        loop {
            if self.pos >= self.chars.len() {
                return self.error("unclosed <!--");
            }
            if self.starts_with("-->") {
                self.pos += 3;
                return Ok(());
            }
            self.pos += 1;
        }
    }

    fn skip_declaration(&mut self) -> Result<(), String> {
        // Skip `<!...>` honouring `[...]` sections (DOCTYPE).
        let mut bracket = 0i32;
        while let Some(c) = self.peek() {
            match c {
                '[' => bracket += 1,
                ']' => bracket -= 1,
                '>' if bracket <= 0 => {
                    self.pos += 1;
                    return Ok(());
                }
                _ => {}
            }
            self.pos += 1;
        }
        self.error("unclosed <!DOCTYPE")
    }

    fn parse_pi(&mut self, node: &mut XmlNode) -> Result<(), String> {
        debug_assert!(self.starts_with("<?"));
        self.pos += 2;
        let target = self.parse_name().unwrap_or_default();
        let start = self.pos;
        loop {
            if self.pos >= self.chars.len() {
                return self.error("unclosed <?");
            }
            if self.starts_with("?>") {
                break;
            }
            self.pos += 1;
        }
        let data: String = self.chars[start..self.pos].iter().collect();
        node.pis.push((target, data.trim().to_string()));
        self.pos += 2;
        Ok(())
    }

    /// Parse the internal DTD subset for `<!ENTITY>` declarations
    /// (`ezxml_internal_dtd`).
    fn parse_internal_dtd(&mut self) {
        // pos is just past `[` of `<!DOCTYPE ... [`; scan to `]`.
        while self.pos < self.chars.len() && self.peek() != Some(']') {
            if self.starts_with("<!ENTITY") {
                self.pos += "<!ENTITY".len();
                self.skip_ws();
                // Optional `%` (parameter entity) — skipped.
                if self.peek() == Some('%') {
                    self.pos += 1;
                    self.skip_ws();
                }
                if let Ok(name) = self.parse_name() {
                    self.skip_ws();
                    let quote = self.peek().unwrap_or(' ');
                    if quote == '"' || quote == '\'' {
                        self.pos += 1;
                        let mut val = String::new();
                        while let Some(c) = self.peek() {
                            if c == quote {
                                break;
                            }
                            val.push(c);
                            self.pos += 1;
                        }
                        self.entities.insert(name, val);
                    }
                }
            } else {
                self.pos += 1;
            }
        }
    }
}

/// Decode entities in `s`, recursing at most a few levels to avoid
/// entity-expansion loops (`ezxml_ent_ok`).
fn decode_entities_in(s: &str, entities: &HashMap<String, String>, depth: usize) -> Option<String> {
    if depth > 8 {
        return None;
    }
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '&' {
            let mut j = i + 1;
            while j < chars.len() && chars[j] != ';' && j - i <= 32 {
                j += 1;
            }
            if j >= chars.len() || chars[j] != ';' {
                return None;
            }
            let name: String = chars[i + 1..j].iter().collect();
            let decoded = match name.as_str() {
                "amp" => "&".to_string(),
                "lt" => "<".to_string(),
                "gt" => ">".to_string(),
                "quot" => "\"".to_string(),
                "apos" => "'".to_string(),
                _ => {
                    if let Some(num) = name.strip_prefix('#') {
                        let code = if let Some(hex) =
                            num.strip_prefix('x').or_else(|| num.strip_prefix('X'))
                        {
                            u32::from_str_radix(hex, 16).ok()?
                        } else {
                            num.parse::<u32>().ok()?
                        };
                        char::from_u32(code)?.to_string()
                    } else {
                        let v = entities.get(&name)?;
                        decode_entities_in(v, entities, depth + 1)?
                    }
                }
            };
            out.push_str(&decoded);
            i = j + 1;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    Some(out)
}

/// Convert raw input bytes to UTF-8 text — `ezxml_str2utf8`.
/// UTF-16LE/BE (BOM or NUL-separated ASCII) is decoded; anything
/// else is treated as UTF-8 (lossy, like ezxml's fallback).
fn decode_input(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        // UTF-16LE BOM.
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if bytes.len() >= 2 && bytes[1] == 0 && bytes[0] != 0 {
        // UTF-16LE without BOM (ASCII text shows as `X\0X\0...`).
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    String::from_utf8_lossy(bytes).into_owned()
}

/// Parse an XML document from a string — `ezxml_parse_str`.
/// Returns the root element, or an error string (`ezxml_error`).
pub fn parse_str(input: &str) -> Result<XmlNode, String> {
    parse_bytes(input.as_bytes())
}

/// Parse an XML document from raw bytes (UTF-8 or UTF-16) —
/// `ezxml_parse_str` after `ezxml_str2utf8`.
pub fn parse_bytes(bytes: &[u8]) -> Result<XmlNode, String> {
    let text = decode_input(bytes);
    let mut p = Parser {
        chars: text.chars().collect(),
        pos: 0,
        entities: HashMap::new(),
    };
    // Skip leading whitespace / BOM char.
    loop {
        p.skip_ws();
        if p.peek() == Some('\u{feff}') {
            p.pos += 1;
            continue;
        }
        break;
    }
    // Prolog: `<?xml ...?>`, `<!-- ... -->`, `<!DOCTYPE ...>`.
    loop {
        if p.starts_with("<?") {
            let mut dummy = XmlNode {
                name: String::new(),
                attrs: Vec::new(),
                text: String::new(),
                children: Vec::new(),
                pis: Vec::new(),
            };
            p.parse_pi(&mut dummy)?;
            p.skip_ws();
        } else if p.starts_with("<!--") {
            p.skip_comment()?;
            p.skip_ws();
        } else if p.starts_with("<!DOCTYPE") {
            p.pos += "<!DOCTYPE".len();
            // Scan for `[` (internal subset) or `>`.
            let mut bracket = false;
            while let Some(c) = p.peek() {
                match c {
                    '[' => {
                        p.pos += 1;
                        p.parse_internal_dtd();
                        bracket = true;
                        // Skip to the closing `>` of the DOCTYPE.
                        while let Some(c2) = p.peek() {
                            p.pos += 1;
                            if c2 == '>' {
                                break;
                            }
                        }
                        break;
                    }
                    '>' => {
                        p.pos += 1;
                        break;
                    }
                    _ => p.pos += 1,
                }
            }
            let _ = bracket;
            p.skip_ws();
        } else {
            break;
        }
    }
    if p.peek() != Some('<') || p.starts_with("</") {
        return Err("XML parse error: root tag missing".to_string());
    }
    let root = p.parse_element()?;
    Ok(root)
}

/// Parse an XML document from a file — `ezxml_parse_file`.
/// (File I/O only; no network or device access.)
pub fn parse_file(path: &std::path::Path) -> Result<XmlNode, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("XML read error: {e}"))?;
    parse_bytes(&bytes)
}

// ---------------------------------------------------------------------------
// WIM metadata helpers — `wue.c`
// ---------------------------------------------------------------------------

/// Windows version from a WIM `<IMAGE>` entry —
/// `PopulateWindowsVersionFromXml` (`wue.c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WinVersion {
    pub major: u16,
    pub minor: u16,
    pub build: u16,
    pub spbuild: u16,
}

/// Read MAJOR / MINOR / BUILD / SPBUILD of the `index`-th `<IMAGE>`
/// (0-based) from WIM metadata XML — `PopulateWindowsVersionFromXml`.
///
/// The XML looks like:
/// `<WIM><IMAGE INDEX="1"><WINDOWS><VERSION><MAJOR>10</MAJOR>...`
/// Missing fields read as 0, exactly like the C code's `atoi(NULL)`.
pub fn windows_version_from_xml(xml: &str, index: usize) -> Option<WinVersion> {
    let root = parse_str(xml).ok()?;
    let image = root.children_named("IMAGE").nth(index)?;
    let windows = image.child("WINDOWS")?;
    let version = windows.child("VERSION")?;
    let num = |name: &str| -> u16 {
        version
            .child_val(name)
            .and_then(|v| v.trim().parse::<u16>().ok())
            .unwrap_or(0)
    };
    Some(WinVersion {
        major: num("MAJOR"),
        minor: num("MINOR"),
        build: num("BUILD"),
        spbuild: num("SPBUILD"),
    })
}

/// One `<IMAGE>` entry of WIM metadata, as used by
/// `PopulateWindowsVersion` / the edition picker in `wue.c`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WimImageInfo {
    /// `INDEX` attribute.
    pub index: String,
    /// `<NAME>` text.
    pub name: String,
    /// `<DISPLAYNAME>` text, falling back to `<DESCRIPTION>`.
    pub display_name: String,
    /// `<DESCRIPTION>` text.
    pub description: String,
    /// First `<LANGUAGE>` under `<LANGUAGES>`, if present.
    pub language: Option<String>,
}

/// List every `<IMAGE>` in WIM metadata XML — the loop in
/// `PopulateWindowsVersion` (`wue.c`).
pub fn wim_images_from_xml(xml: &str) -> Result<Vec<WimImageInfo>, String> {
    let root = parse_str(xml)?;
    let mut out = Vec::new();
    for image in root.children_named("IMAGE") {
        let name = image.child_val("NAME").unwrap_or("").to_string();
        let description = image.child_val("DESCRIPTION").unwrap_or("").to_string();
        let display_name = match image.child_val("DISPLAYNAME") {
            Some(v) if !v.is_empty() => v.to_string(),
            _ => description.clone(),
        };
        let language = image
            .child("WINDOWS")
            .and_then(|w| w.child("LANGUAGES"))
            .and_then(|l| l.child_val("LANGUAGE"))
            .map(|s| s.to_string());
        out.push(WimImageInfo {
            index: image.attr("INDEX").unwrap_or("").to_string(),
            name,
            display_name,
            description,
            language,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIM_XML: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<WIM>
  <IMAGE INDEX="1">
    <NAME>Windows 11 Pro</NAME>
    <DISPLAYNAME>Windows 11 Pro</DISPLAYNAME>
    <DESCRIPTION>Windows 11 Pro Edition</DESCRIPTION>
    <WINDOWS>
      <VERSION><MAJOR>10</MAJOR><MINOR>0</MINOR><BUILD>22621</BUILD><SPBUILD>1</SPBUILD></VERSION>
      <LANGUAGES><LANGUAGE>en-US</LANGUAGE></LANGUAGES>
    </WINDOWS>
  </IMAGE>
  <IMAGE INDEX="2">
    <NAME>Windows 11 Home</NAME>
    <DESCRIPTION>Windows 11 Home Edition</DESCRIPTION>
    <WINDOWS>
      <VERSION><MAJOR>10</MAJOR><MINOR>0</MINOR><BUILD>22621</BUILD><SPBUILD>1</SPBUILD></VERSION>
    </WINDOWS>
  </IMAGE>
</WIM>"#;

    #[test]
    fn parses_wim_metadata() {
        let root = parse_str(WIM_XML).unwrap();
        assert_eq!(root.name, "WIM");
        assert_eq!(root.children_named("IMAGE").count(), 2);
        let first = root.children_named("IMAGE").next().unwrap();
        assert_eq!(first.attr("INDEX"), Some("1"));
        assert_eq!(first.child_val("NAME"), Some("Windows 11 Pro"));
        // ezxml_get path: IMAGE 1, WINDOWS 0, VERSION 0, MAJOR.
        let major = xml_get_val(
            &root,
            &[
                PathSeg::Indexed("IMAGE", 1),
                PathSeg::Name("WINDOWS"),
                PathSeg::Name("VERSION"),
                PathSeg::Name("MAJOR"),
            ],
        );
        assert_eq!(major, Some("10"));
        assert_eq!(xml_get(&root, &[PathSeg::Name("NOPE")]), None);
    }

    #[test]
    fn windows_version_from_xml_matches_wue() {
        let v = windows_version_from_xml(WIM_XML, 0).unwrap();
        assert_eq!(
            v,
            WinVersion {
                major: 10,
                minor: 0,
                build: 22621,
                spbuild: 1
            }
        );
        let v = windows_version_from_xml(WIM_XML, 1).unwrap();
        assert_eq!(v.build, 22621);
        assert!(windows_version_from_xml(WIM_XML, 5).is_none());
        // Missing fields read as 0.
        let v = windows_version_from_xml("<WIM><IMAGE INDEX=\"1\"><WINDOWS><VERSION><MAJOR>11</MAJOR></VERSION></WINDOWS></IMAGE></WIM>", 0).unwrap();
        assert_eq!(v.major, 11);
        assert_eq!(v.minor, 0);
    }

    #[test]
    fn wim_images_list_with_displayname_fallback() {
        let images = wim_images_from_xml(WIM_XML).unwrap();
        assert_eq!(images.len(), 2);
        assert_eq!(images[0].display_name, "Windows 11 Pro");
        // Second image has no DISPLAYNAME: falls back to DESCRIPTION.
        assert_eq!(images[1].display_name, "Windows 11 Home Edition");
        assert_eq!(images[0].language.as_deref(), Some("en-US"));
        assert_eq!(images[1].language, None);
    }

    #[test]
    fn entities_comments_cdata_and_pi() {
        let xml = r#"<root a="x &amp; y"><!-- a comment --><![CDATA[raw <>&amp; text]]><child>Tom &amp; Jerry &#65;&#x42;</child><?target some data?></root>"#;
        let root = parse_str(xml).unwrap();
        assert_eq!(root.attr("a"), Some("x & y"));
        assert_eq!(root.text, "raw <>&amp; text");
        assert_eq!(root.child_val("child"), Some("Tom & Jerry AB"));
        assert_eq!(root.pis.len(), 1);
        assert_eq!(root.pis[0].0, "target");
        assert_eq!(xml_pi(&root, "target"), vec!["some data"]);
    }

    #[test]
    fn dtd_entity_is_honoured() {
        let xml =
            r#"<!DOCTYPE greeting [<!ENTITY name "KalaBoot">]><greeting>Hello &name;!</greeting>"#;
        let root = parse_str(xml).unwrap();
        assert_eq!(root.text, "Hello KalaBoot!");
    }

    #[test]
    fn unknown_entity_is_an_error() {
        assert!(parse_str("<a>&nosuchentity;</a>").is_err());
        assert!(parse_str("<a>&amp</a>").is_err());
    }

    #[test]
    fn malformed_documents_are_rejected() {
        assert!(parse_str("").is_err()); // root tag missing
        assert!(parse_str("hello").is_err());
        assert!(parse_str("<a><b></a></b>").is_err()); // mismatched close
        assert!(parse_str("<a><b>").is_err()); // unclosed tag
        assert!(parse_str("<a><!-- oops</a>").is_err()); // unclosed comment
        assert!(parse_str("<a><![CDATA[oops</a>").is_err()); // unclosed CDATA
        assert!(parse_str("<a><?pi oops</a>").is_err()); // unclosed PI
        assert!(parse_str("<a b='x></a>").is_err()); // missing quote
        assert!(parse_str("<a b=x></a>").is_err()); // missing quote
        assert!(parse_str("<a").is_err()); // missing >
    }

    #[test]
    fn self_closing_and_nested_children() {
        let root = parse_str("<a><b/><c>x</c><c>y</c></a>").unwrap();
        assert_eq!(root.children.len(), 3);
        assert_eq!(root.children[0].name, "b");
        // ezxml_idx: second <c> is index 1 among the <c> siblings.
        let cs: Vec<&XmlNode> = root.children_named("c").collect();
        assert_eq!(
            xml_idx(&cs.iter().map(|n| (*n).clone()).collect::<Vec<_>>(), 1)
                .map(|n| n.text.as_str()),
            Some("y")
        );
        assert_eq!(
            xml_idx(&root.children, 1).map(|n| n.name.as_str()),
            Some("c")
        );
    }

    #[test]
    fn to_xml_roundtrip_escapes() {
        let root = parse_str("<a x=\"1\">Tom &amp; Jerry</a>").unwrap();
        assert_eq!(root.to_xml(), "<a x=\"1\">Tom &amp; Jerry</a>");
        let root = parse_str("<a><b/></a>").unwrap();
        assert_eq!(root.to_xml(), "<a><b/></a>");
    }

    #[test]
    fn utf16_input_is_decoded() {
        let text = "<a>hi</a>";
        let mut bytes: Vec<u8> = vec![0xFF, 0xFE];
        for u in text.encode_utf16() {
            bytes.extend_from_slice(&u.to_le_bytes());
        }
        let root = parse_bytes(&bytes).unwrap();
        assert_eq!(root.name, "a");
        assert_eq!(root.text, "hi");
    }

    #[test]
    fn parse_file_roundtrip() {
        let dir = std::env::temp_dir().join("kalaboot-xml-test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("wim.xml");
        std::fs::write(&path, WIM_XML).unwrap();
        let root = parse_file(&path).unwrap();
        assert_eq!(root.children_named("IMAGE").count(), 2);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn mutation_and_descendants() {
        let mut root = XmlNode::new("WIM");
        root.set_attr("VERSION", "1");
        assert_eq!(root.attr("VERSION"), Some("1"));
        assert_eq!(root.set_attr("VERSION", "2"), Some("1".to_string()));
        assert_eq!(root.remove_attr("VERSION"), Some("2".to_string()));
        assert_eq!(root.remove_attr("VERSION"), None);
        let mut image = XmlNode::new("IMAGE");
        image.set_attr("INDEX", "1");
        image.set_text("x");
        let mut win = XmlNode::new("WINDOWS");
        win.insert_child(XmlNode::new("VERSION"));
        image.insert_child(win);
        root.insert_child(image);
        assert_eq!(root.descendants_named("VERSION").len(), 1);
        assert_eq!(
            root.to_xml(),
            "<WIM><IMAGE INDEX=\"1\">x<WINDOWS><VERSION/></WINDOWS></IMAGE></WIM>"
        );
        let removed = root.remove_child("IMAGE").unwrap();
        assert_eq!(removed.name, "IMAGE");
        assert!(root.children.is_empty());
        assert!(root.remove_child("IMAGE").is_none());
    }
}
