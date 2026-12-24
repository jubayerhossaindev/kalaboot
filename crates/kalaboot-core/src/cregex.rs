//! Rufus `cregex` engine — 1:1 behaviour port of `cregex_parse.c`,
//! `cregex_compile.c` and `cregex_vm.c` (`cregex.h`).
//!
//! Rufus's tiny regex engine: a shunting-yard parser producing an AST,
//! a compiler producing a Pike-VM program (SPLIT / JUMP / SAVE / MATCH),
//! and a threaded VM. This port keeps the same syntax and semantics:
//!
//! * literals, `.` (any byte except NUL/end), `[...]` / `[^...]` classes
//!   (ranges, escapes, `]` as first char is literal), `\x` escapes
//! * `*` `+` `?` `{n}` `{n,}` `{n,m}`, lazy variants with trailing `?`
//! * `|` alternation, `(...)` captures, `^` / `$` anchors
//! * unanchored patterns are searched anywhere: unless the pattern is
//!   anchored with `^`, a lazy `.*?` prefix is prepended
//!   (`cregex_compile_node` / `compile_node_with_program`)
//! * a quantifier with nothing to quantify, or a malformed `{...}`,
//!   is a literal character (`parse_context` `goto CHARACTER`)
//! * an empty alternative `a|` / `|a` becomes `a?`
//!   (`REGEX_NODE_TYPE_QUANTIFIER` 0..1)
//!
//! Differences from the C code (all deliberate, behaviour-preserving):
//! the parser is a recursive-descent parser producing the same AST the
//! shunting-yard parser produces, instructions use indices instead of
//! pointers, and each VM thread carries its own capture vector instead
//! of mutating a shared array with save/restore. The VM's `visited`
//! de-duplication (`vm_add_thread`) is preserved exactly: the first
//! thread to reach a PC at a given string position wins.
//!
//! One genuine divergence, forced by a bug in the C code:
//! `compile_node_with_program` stores the `.*?`-prepended root in a
//! compound literal whose lifetime ends before compilation, so the
//! unanchored path reads a dangling pointer (verified: gcc -O0 and
//! -O2 both compile `a+` to a 1-instruction program that matches
//! everything with no captures). This port implements the documented
//! intent instead — prepend a lazy `.*?` — which is also what the
//! code does on the MSVC builds Rufus actually ships.
//!
//! A second, deliberate safety divergence: Rufus caps nothing in
//! `parse_interval`, so `a{999999999999}` tries to allocate ~160 GiB
//! and aborts. KalaBoot caps one interval at [`MAX_REPEAT`] and the
//! whole program at [`MAX_PROGRAM_INSTRUCTIONS`]; over the cap,
//! [`compile`] returns `None` (clean error, no abort).
//!
//! Pure `std`, no dependencies. GPLv3.

/// Maximum number of capture slots the VM tracks
/// (Rufus: `REGEX_VM_MAX_MATCHES` = 64).
pub const REGEX_VM_MAX_MATCHES: usize = 64;

/// One capture group's span: (start, end) byte offsets, or `None`
/// when the group did not participate in the match.
pub type CaptureSpan = Option<(usize, usize)>;

/// All capture groups of one match (slot 0 is the whole match).
pub type Captures = Vec<CaptureSpan>;

/// Maximum repeat count in one `{n}` / `{n,}` / `{n,m}` interval.
///
/// Rufus has **no** cap here: `cregex_parse.c` `parse_interval`
/// accumulates the count into a plain `int`, so `a{999999999999}`
/// compiles into a program with billions of instructions — the
/// compiler's `Vec::with_capacity` tries to allocate ~160 GiB and
/// the process aborts (SIGABRT). KalaBoot caps a single interval at
/// 1000 repeats instead: anything larger is a malformed pattern
/// (`compile` returns `None`, a clean error, never an abort).
/// 1000 is far above anything Rufus itself uses (its callers match
/// progress lines with `{n,m}` counts in single digits).
pub const MAX_REPEAT: u32 = 1000;

/// Maximum instructions in a compiled program.
///
/// Defence in depth against *nested* repeats, which the per-interval
/// cap alone cannot stop: `(a{1000}){1000}` is 10⁶ instructions.
/// Anything above this is rejected by [`compile`] (`None`).
pub const MAX_PROGRAM_INSTRUCTIONS: usize = 100_000;

// ---------------------------------------------------------------------------
// AST — `cregex_node_t` / `cregex_node_type`
// ---------------------------------------------------------------------------

/// One parsed pattern node (`cregex_node_t`).
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    /// `REGEX_NODE_TYPE_EPSILON`
    Epsilon,
    /// `REGEX_NODE_TYPE_CHARACTER` — one literal byte.
    Character(u8),
    /// `REGEX_NODE_TYPE_ANY_CHARACTER` — `.`
    AnyCharacter,
    /// `REGEX_NODE_TYPE_CHARACTER_CLASS` — `[abc]`, raw class source
    /// (without brackets), exactly as `cregex_parse` stores `from`/`to`.
    CharacterClass(Vec<u8>),
    /// `REGEX_NODE_TYPE_CHARACTER_CLASS_NEGATED` — `[^abc]`.
    CharacterClassNegated(Vec<u8>),
    /// `REGEX_NODE_TYPE_CONCATENATION`
    Concatenation(Box<Node>, Box<Node>),
    /// `REGEX_NODE_TYPE_ALTERNATION`
    Alternation(Box<Node>, Box<Node>),
    /// `REGEX_NODE_TYPE_QUANTIFIER` — `nmax == -1` means unbounded.
    Quantifier {
        nmin: u32,
        nmax: i64,
        greedy: bool,
        quantified: Box<Node>,
    },
    /// `REGEX_NODE_TYPE_ANCHOR_BEGIN` — `^`
    AnchorBegin,
    /// `REGEX_NODE_TYPE_ANCHOR_END` — `$`
    AnchorEnd,
    /// `REGEX_NODE_TYPE_CAPTURE` — `(...)`
    Capture(Box<Node>),
}

impl Node {
    /// `node_is_anchored` (`cregex_compile.c`): true when the pattern
    /// must match at the start of the string.
    pub fn is_anchored(&self) -> bool {
        match self {
            Node::Epsilon
            | Node::Character(_)
            | Node::AnyCharacter
            | Node::CharacterClass(_)
            | Node::CharacterClassNegated(_)
            | Node::AnchorEnd => false,
            Node::Concatenation(left, _) => left.is_anchored(),
            Node::Alternation(left, right) => left.is_anchored() && right.is_anchored(),
            Node::Quantifier { quantified, .. } => quantified.is_anchored(),
            Node::AnchorBegin => true,
            Node::Capture(inner) => inner.is_anchored(),
        }
    }

    /// `count_instructions` (`cregex_compile.c`): upper bound of the
    /// instructions compiling this node needs.
    pub fn count_instructions(&self) -> usize {
        match self {
            Node::Epsilon => 0,
            Node::Character(_)
            | Node::AnyCharacter
            | Node::CharacterClass(_)
            | Node::CharacterClassNegated(_)
            | Node::AnchorBegin
            | Node::AnchorEnd => 1,
            Node::Concatenation(l, r) => l.count_instructions() + r.count_instructions(),
            Node::Alternation(l, r) => 2 + l.count_instructions() + r.count_instructions(),
            Node::Quantifier {
                nmin,
                nmax,
                quantified,
                ..
            } => {
                let num = quantified.count_instructions();
                if *nmax >= *nmin as i64 {
                    // Here nmax - nmin >= 0 by the branch condition.
                    let extra = (*nmax - *nmin as i64) as usize;
                    (*nmin as usize)
                        .saturating_mul(num)
                        .saturating_add(extra.saturating_mul(num + 1))
                } else {
                    1 + if *nmin != 0 {
                        (*nmin as usize).saturating_mul(num)
                    } else {
                        num + 1
                    }
                }
            }
            Node::Capture(inner) => 2 + inner.count_instructions(),
        }
    }
}

// ---------------------------------------------------------------------------
// Parser — `cregex_parse` (`cregex_parse.c`)
// ---------------------------------------------------------------------------

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    /// Set when an interval exceeds [`MAX_REPEAT`]: the pattern is
    /// rejected outright by [`parse_pattern`] (a clean `None`),
    /// instead of the `{` silently becoming a literal.
    too_big: bool,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }
    fn next(&mut self) -> Option<u8> {
        let b = self.peek();
        if b.is_some() {
            self.pos += 1;
        }
        b
    }

    /// Parse a character class body (after `[`, `^` already consumed).
    /// Returns the raw class bytes (between `[`/`[^` and `]`) or `None`
    /// on premature end / empty range — `parse_char_class`.
    fn parse_char_class(&mut self, negated: bool) -> Option<Node> {
        let from = self.pos;
        loop {
            let ch = self.next()?;
            match ch {
                b']' => {
                    if self.pos - 1 == from {
                        // `]` as first char is a literal member.
                        continue;
                    }
                    let raw = self.bytes[from..self.pos - 1].to_vec();
                    return Some(if negated {
                        Node::CharacterClassNegated(raw)
                    } else {
                        Node::CharacterClass(raw)
                    });
                }
                b'\\' => {
                    // Escaped char inside the class; a trailing `\`
                    // at end of pattern is an error.
                    self.next()?;
                }
                _ => {
                    if self.peek() == Some(b'-') && self.bytes.get(self.pos + 1) != Some(&b']') {
                        let hi = self.bytes.get(self.pos + 1).copied()?;
                        if hi < ch {
                            // Empty range in character class.
                            return None;
                        }
                        self.pos += 2;
                    }
                }
            }
        }
    }

    /// Parse `{n}`, `{n,}`, `{n,m}` — `parse_interval`. Returns
    /// `None` when the braces do not form a valid interval (caller
    /// then treats `{` as a literal character).
    fn parse_interval(&mut self) -> Option<(u32, i64, bool)> {
        // `self.pos` is just past `{`.
        let from = self.pos;
        let mut nmin: u32 = 0;
        while let Some(b'0'..=b'9') = self.peek() {
            nmin = nmin
                .saturating_mul(10)
                .saturating_add((self.next().unwrap() - b'0') as u32);
        }
        // Repeat cap (see MAX_REPEAT): a count above the cap is not
        // "not an interval" (literal `{`) — it rejects the pattern.
        if nmin > MAX_REPEAT {
            self.too_big = true;
            return None;
        }
        let nmax: i64;
        if self.peek() == Some(b',') {
            self.pos += 1;
            if from != self.pos - 1 && self.peek() == Some(b'}') {
                nmax = -1;
            } else {
                let mut m: u32 = 0;
                let mut any = false;
                while let Some(b'0'..=b'9') = self.peek() {
                    any = true;
                    m = m
                        .saturating_mul(10)
                        .saturating_add((self.next().unwrap() - b'0') as u32);
                }
                if m > MAX_REPEAT {
                    self.too_big = true;
                    return None;
                }
                // `{,m}` (nothing before the comma) or a missing `}`
                // or `m < n` is not an interval.
                if !any || self.peek() != Some(b'}') || (m as i64) < nmin as i64 {
                    self.pos = from;
                    return None;
                }
                nmax = m as i64;
            }
        } else if from != self.pos && self.peek() == Some(b'}') {
            nmax = nmin as i64;
        } else {
            self.pos = from;
            return None;
        }
        // Consume `}`.
        if self.peek() != Some(b'}') {
            self.pos = from;
            return None;
        }
        self.pos += 1;
        let greedy = if self.peek() == Some(b'?') {
            self.pos += 1;
            false
        } else {
            true
        };
        Some((nmin, nmax, greedy))
    }

    /// Parse one atom: literal / `.` / class / group / anchor.
    /// Returns `None` only on a hard parse error (unclosed class or
    /// group); a `{` that is not an interval is a literal.
    fn parse_atom(&mut self) -> Option<Node> {
        match self.next()? {
            b'\\' => {
                let ch = self.next().unwrap_or(b'\\');
                Some(Node::Character(ch))
            }
            b'.' => Some(Node::AnyCharacter),
            b'[' => {
                let negated = if self.peek() == Some(b'^') {
                    self.pos += 1;
                    true
                } else {
                    false
                };
                self.parse_char_class(negated)
            }
            b'(' => {
                let inner = self.parse_alt()?;
                if self.next() != Some(b')') {
                    return None; // unmatched open parenthesis
                }
                Some(Node::Capture(Box::new(inner)))
            }
            b'^' => Some(Node::AnchorBegin),
            b'$' => Some(Node::AnchorEnd),
            // A `)` or `|` here is handled by the callers; reaching
            // one means an empty element, which the caller folds.
            ch => Some(Node::Character(ch)),
        }
    }

    /// Parse one atom plus any following quantifiers — the `QUANTIFIER`
    /// arms of `parse_context`.
    fn parse_repeat(&mut self) -> Option<Node> {
        let mut node = self.parse_atom()?;
        loop {
            match self.peek() {
                Some(b'*') | Some(b'+') | Some(b'?') => {
                    let q = self.next().unwrap();
                    let (nmin, nmax) = match q {
                        b'*' => (0, -1),
                        b'+' => (1, -1),
                        _ => (0, 1),
                    };
                    let greedy = if self.peek() == Some(b'?') {
                        self.pos += 1;
                        false
                    } else {
                        true
                    };
                    node = Node::Quantifier {
                        nmin,
                        nmax,
                        greedy,
                        quantified: Box::new(node),
                    };
                }
                Some(b'{') => {
                    // Try an interval; on failure `{` is literal and
                    // parsing of this atom ends (the `{` is consumed
                    // as the next atom by the concat loop).
                    let save = self.pos;
                    self.pos += 1; // consume `{`
                    match self.parse_interval() {
                        Some((nmin, nmax, greedy)) => {
                            node = Node::Quantifier {
                                nmin,
                                nmax,
                                greedy,
                                quantified: Box::new(node),
                            };
                        }
                        None => {
                            self.pos = save;
                            break;
                        }
                    }
                }
                _ => break,
            }
        }
        Some(node)
    }

    /// Parse a concatenation up to `|` / `)` / end — `concatenate`.
    fn parse_concat(&mut self) -> Option<Node> {
        let mut nodes: Vec<Node> = Vec::new();
        loop {
            match self.peek() {
                None | Some(b'|') | Some(b')') => break,
                Some(b'*') | Some(b'+') | Some(b'?') if nodes.is_empty() => {
                    // Quantifier with nothing to quantify: literal.
                    let ch = self.next().unwrap();
                    nodes.push(Node::Character(ch));
                }
                Some(b'{') if nodes.is_empty() => {
                    // `{` with nothing to quantify: literal.
                    let ch = self.next().unwrap();
                    nodes.push(Node::Character(ch));
                }
                _ => nodes.push(self.parse_repeat()?),
            }
        }
        // Fold left, exactly like `concatenate()`; an empty
        // concatenation is EPSILON.
        let mut iter = nodes.into_iter();
        match iter.next() {
            None => Some(Node::Epsilon),
            Some(first) => {
                let mut acc = first;
                for n in iter {
                    acc = Node::Concatenation(Box::new(acc), Box::new(n));
                }
                Some(acc)
            }
        }
    }

    /// Parse an alternation — the `|` arm of `parse_context`.
    fn parse_alt(&mut self) -> Option<Node> {
        let left = self.parse_concat()?;
        if self.peek() != Some(b'|') {
            return Some(left);
        }
        self.pos += 1; // consume `|`
        let right = self.parse_alt()?;
        // Mirror the C special cases: an empty side turns the other
        // side into `(...)?`.
        if left == Node::Epsilon && right == Node::Epsilon {
            Some(Node::Epsilon)
        } else if left == Node::Epsilon {
            Some(Node::Quantifier {
                nmin: 0,
                nmax: 1,
                greedy: true,
                quantified: Box::new(right),
            })
        } else if right == Node::Epsilon {
            Some(Node::Quantifier {
                nmin: 0,
                nmax: 1,
                greedy: true,
                quantified: Box::new(left),
            })
        } else {
            Some(Node::Alternation(Box::new(left), Box::new(right)))
        }
    }
}

/// Parse a pattern into an AST — `cregex_parse`.
///
/// Returns `None` on a malformed pattern (unclosed class/group,
/// empty range, unmatched `)`).
pub fn parse_pattern(pattern: &str) -> Option<Node> {
    let mut p = Parser {
        bytes: pattern.as_bytes(),
        pos: 0,
        too_big: false,
    };
    let node = p.parse_alt()?;
    if p.too_big {
        // An interval exceeded MAX_REPEAT — clean rejection.
        return None;
    }
    if p.pos != pattern.len() {
        // Unmatched `)` (or trailing garbage the parser stopped at).
        return None;
    }
    Some(node)
}

// ---------------------------------------------------------------------------
// Compiler — `cregex_compile_node` (`cregex_compile.c`)
// ---------------------------------------------------------------------------

/// One VM instruction — `cregex_program_instr_t`, with indices
/// instead of C pointers.
#[derive(Debug, Clone)]
pub enum Instr {
    /// `REGEX_PROGRAM_OPCODE_MATCH`
    Match,
    /// `REGEX_PROGRAM_OPCODE_CHARACTER`
    Character(u8),
    /// `REGEX_PROGRAM_OPCODE_ANY_CHARACTER`
    AnyCharacter,
    /// `REGEX_PROGRAM_OPCODE_CHARACTER_CLASS`
    CharacterClass([u8; 32]),
    /// `REGEX_PROGRAM_OPCODE_CHARACTER_CLASS_NEGATED`
    CharacterClassNegated([u8; 32]),
    /// `REGEX_PROGRAM_OPCODE_SPLIT` — (first, second) targets.
    Split(usize, usize),
    /// `REGEX_PROGRAM_OPCODE_JUMP`
    Jump(usize),
    /// `REGEX_PROGRAM_OPCODE_ASSERT_BEGIN`
    AssertBegin,
    /// `REGEX_PROGRAM_OPCODE_ASSERT_END`
    AssertEnd,
    /// `REGEX_PROGRAM_OPCODE_SAVE` — capture slot index.
    Save(usize),
}

/// A compiled program — `cregex_program_t`.
#[derive(Debug, Clone)]
pub struct Program {
    /// `ninstructions` / the instruction list.
    pub instructions: Vec<Instr>,
    /// Number of capture slots used (2 per capture group + 2 for the
    /// whole match).
    pub ncaptures: usize,
}

impl Program {
    /// Run the program on `text` — `cregex_program_run`.
    /// Returns the capture spans (byte ranges; slot 0 is the whole
    /// match) on success, `None` when there is no match.
    pub fn run(&self, text: &str) -> Option<Captures> {
        vm_run(self, text.as_bytes())
    }

    /// `true` when the program matches anywhere in `text`.
    pub fn is_match(&self, text: &str) -> bool {
        self.run(text).is_some()
    }
}

struct Compiler {
    instrs: Vec<Instr>,
    ncaptures: usize,
}

impl Compiler {
    fn emit(&mut self, instr: Instr) -> usize {
        self.instrs.push(instr);
        self.instrs.len() - 1
    }

    /// Expand a character class source into a 256-bit bitmap —
    /// `compile_char_class` / `cregex_char_class_add`.
    fn class_bitmap(raw: &[u8]) -> [u8; 32] {
        let mut klass = [0u8; 32];
        let mut i = 0;
        while i < raw.len() {
            let mut ch = raw[i];
            i += 1;
            if ch == b'\\' && i < raw.len() {
                ch = raw[i];
                i += 1;
            }
            if i < raw.len() && raw[i] == b'-' && i + 1 < raw.len() && raw[i + 1] != b']' {
                let hi = raw[i + 1];
                let hi = if hi == b'\\' && i + 2 < raw.len() {
                    raw[i + 2]
                } else {
                    hi
                };
                let mut c = ch;
                while c <= hi {
                    klass[(c / 8) as usize] |= 1 << (c % 8);
                    if c == hi {
                        break;
                    }
                    c += 1;
                }
                i += 2;
                if raw.get(i - 1) == Some(&b'\\') {
                    // Escaped range end consumed one extra byte.
                    i += 1;
                }
            } else {
                klass[(ch / 8) as usize] |= 1 << (ch % 8);
            }
        }
        klass
    }

    /// `compile_context` — returns the PC index of the first
    /// instruction emitted for `node` (the C `bottom` pointer).
    fn compile(&mut self, node: &Node) -> usize {
        let bottom = self.instrs.len();
        match node {
            Node::Epsilon => {}
            Node::Character(ch) => {
                self.emit(Instr::Character(*ch));
            }
            Node::AnyCharacter => {
                self.emit(Instr::AnyCharacter);
            }
            Node::CharacterClass(raw) => {
                let klass = Self::class_bitmap(raw);
                self.emit(Instr::CharacterClass(klass));
            }
            Node::CharacterClassNegated(raw) => {
                let klass = Self::class_bitmap(raw);
                self.emit(Instr::CharacterClassNegated(klass));
            }
            Node::Concatenation(left, right) => {
                self.compile(left);
                self.compile(right);
            }
            Node::Alternation(left, right) => {
                let split = self.emit(Instr::Split(0, 0));
                let first = self.compile(left);
                let jump = self.emit(Instr::Jump(0));
                let second = self.compile(right);
                let target = self.instrs.len();
                self.instrs[split] = Instr::Split(first, second);
                self.instrs[jump] = Instr::Jump(target);
            }
            Node::Quantifier {
                nmin,
                nmax,
                greedy,
                quantified,
            } => {
                let saved_captures = self.ncaptures;
                let mut last = bottom;
                for _ in 0..*nmin {
                    self.ncaptures = saved_captures;
                    last = self.compile(quantified);
                }
                if *nmax > *nmin as i64 {
                    for _ in 0..(*nmax - *nmin as i64) {
                        self.ncaptures = saved_captures;
                        let split = self.emit(Instr::Split(0, 0));
                        let first = self.compile(quantified);
                        let second = self.instrs.len();
                        if *greedy {
                            self.instrs[split] = Instr::Split(first, second);
                        } else {
                            self.instrs[split] = Instr::Split(second, first);
                        }
                    }
                } else if *nmax == -1 {
                    let split = self.emit(Instr::Split(0, 0));
                    if *nmin == 0 {
                        let first = self.compile(quantified);
                        let jump = self.emit(Instr::Jump(0));
                        let second = self.instrs.len();
                        self.instrs[jump] = Instr::Jump(split);
                        if *greedy {
                            self.instrs[split] = Instr::Split(first, second);
                        } else {
                            self.instrs[split] = Instr::Split(second, first);
                        }
                    } else {
                        let second = self.instrs.len();
                        // `last` is the start of the final mandatory
                        // copy; loop back to it.
                        if *greedy {
                            self.instrs[split] = Instr::Split(last, second);
                        } else {
                            self.instrs[split] = Instr::Split(second, last);
                        }
                    }
                }
            }
            Node::AnchorBegin => {
                self.emit(Instr::AssertBegin);
            }
            Node::AnchorEnd => {
                self.emit(Instr::AssertEnd);
            }
            Node::Capture(inner) => {
                let capture = self.ncaptures * 2;
                self.ncaptures += 1;
                self.emit(Instr::Save(capture));
                self.compile(inner);
                self.emit(Instr::Save(capture + 1));
            }
        }
        bottom
    }
}

/// Compile a parsed pattern — `cregex_compile_node`.
///
/// Wraps the root in a capture for the whole match and, unless the
/// pattern is anchored, prepends a lazy `.*?`
/// (`compile_node_with_program`).
pub fn compile_pattern(root: &Node) -> Program {
    let wrapped = Node::Capture(Box::new(root.clone()));
    let anchored = wrapped.is_anchored();
    let effective = if anchored {
        wrapped
    } else {
        Node::Concatenation(
            Box::new(Node::Quantifier {
                nmin: 0,
                nmax: -1,
                greedy: false,
                quantified: Box::new(Node::AnyCharacter),
            }),
            Box::new(wrapped),
        )
    };
    let mut compiler = Compiler {
        instrs: Vec::with_capacity(effective.count_instructions() + 4),
        ncaptures: 0,
    };
    compiler.compile(&effective);
    compiler.emit(Instr::Match);
    Program {
        instructions: compiler.instrs,
        ncaptures: compiler.ncaptures * 2,
    }
}

/// Parse and compile a pattern in one step. Returns `None` when the
/// pattern is malformed, when a repeat exceeds [`MAX_REPEAT`], or
/// when the compiled program would exceed
/// [`MAX_PROGRAM_INSTRUCTIONS`] (nested repeats) — a clean error in
/// all three cases, never a runaway allocation.
pub fn compile(pattern: &str) -> Option<Program> {
    let root = parse_pattern(pattern)?;
    if root.count_instructions() > MAX_PROGRAM_INSTRUCTIONS {
        return None;
    }
    Some(compile_pattern(&root))
}

// ---------------------------------------------------------------------------
// VM — `cregex_program_run` (`cregex_vm.c`)
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Thread {
    pc: usize,
    /// Capture slots as byte offsets; slot pairs are (start, end).
    captures: Vec<Option<usize>>,
}

fn class_contains(klass: &[u8; 32], ch: u8) -> bool {
    klass[(ch / 8) as usize] & (1 << (ch % 8)) != 0
}

/// `vm_add_thread`: recursively add the thread at `pc` (following
/// SPLIT / JUMP / assertions / SAVE without consuming input),
/// de-duplicated by `visited[pc] == sp + 1`.
#[allow(clippy::too_many_arguments)]
fn add_thread(
    program: &Program,
    pc: usize,
    sp: usize,
    text_len: usize,
    captures: Vec<Option<usize>>,
    visited: &mut [i32],
    list: &mut Vec<Thread>,
) {
    if pc >= program.instructions.len() {
        return;
    }
    if visited[pc] == sp as i32 + 1 {
        return;
    }
    visited[pc] = sp as i32 + 1;
    match &program.instructions[pc] {
        Instr::Match
        | Instr::Character(_)
        | Instr::AnyCharacter
        | Instr::CharacterClass(_)
        | Instr::CharacterClassNegated(_) => {
            list.push(Thread { pc, captures });
        }
        Instr::Split(first, second) => {
            let (f, s) = (*first, *second);
            add_thread(program, f, sp, text_len, captures.clone(), visited, list);
            add_thread(program, s, sp, text_len, captures, visited, list);
        }
        Instr::Jump(target) => {
            add_thread(program, *target, sp, text_len, captures, visited, list);
        }
        Instr::AssertBegin => {
            if sp == 0 {
                add_thread(program, pc + 1, sp, text_len, captures, visited, list);
            }
        }
        Instr::AssertEnd => {
            if sp >= text_len {
                add_thread(program, pc + 1, sp, text_len, captures, visited, list);
            }
        }
        Instr::Save(slot) => {
            let mut caps = captures;
            if *slot < caps.len() && *slot < REGEX_VM_MAX_MATCHES {
                caps[*slot] = Some(sp);
            }
            add_thread(program, pc + 1, sp, text_len, caps, visited, list);
        }
    }
}

/// `vm_run` / `vm_run_with_threads`: run `program` over `text`
/// (bytes; a NUL byte ends the string, as in C).
///
/// Faithful to `cregex_vm.c`: the loop does NOT stop at the first
/// MATCH thread. It keeps running while threads are alive, and every
/// MATCH thread overwrites the recorded match — so the match that
/// survives is the one from the last MATCH processed. A MATCH thread
/// also truncates the rest of the current thread list
/// (`current->nthreads = 0`): threads listed after it at the same
/// string position never run. That truncation is what makes greedy
/// and lazy differ — a lazy split lists its exit branch first, so
/// its MATCH truncates the loop continuation, while a greedy split
/// lists the loop branch first, so the continuation survives and a
/// longer match overwrites the shorter one later.
fn vm_run(program: &Program, text: &[u8]) -> Option<Captures> {
    let nslots = program.ncaptures.clamp(2, REGEX_VM_MAX_MATCHES);
    let text_len = text.iter().position(|&b| b == 0).unwrap_or(text.len());
    let mut visited = vec![0i32; program.instructions.len()];
    let mut current: Vec<Thread> = Vec::new();
    add_thread(
        program,
        0,
        0,
        text_len,
        vec![None; nslots],
        &mut visited,
        &mut current,
    );
    let mut sp = 0usize;
    let mut matched: Option<Vec<Option<usize>>> = None;
    loop {
        let mut next: Vec<Thread> = Vec::new();
        for thread in &current {
            match &program.instructions[thread.pc] {
                Instr::Match => {
                    matched = Some(thread.captures.clone());
                    // Truncate the rest of this thread list.
                    break;
                }
                Instr::Character(ch) => {
                    if sp < text_len && text[sp] == *ch {
                        add_thread(
                            program,
                            thread.pc + 1,
                            sp + 1,
                            text_len,
                            thread.captures.clone(),
                            &mut visited,
                            &mut next,
                        );
                    }
                }
                Instr::AnyCharacter => {
                    if sp < text_len {
                        add_thread(
                            program,
                            thread.pc + 1,
                            sp + 1,
                            text_len,
                            thread.captures.clone(),
                            &mut visited,
                            &mut next,
                        );
                    }
                }
                Instr::CharacterClass(klass) => {
                    if sp < text_len && class_contains(klass, text[sp]) {
                        add_thread(
                            program,
                            thread.pc + 1,
                            sp + 1,
                            text_len,
                            thread.captures.clone(),
                            &mut visited,
                            &mut next,
                        );
                    }
                }
                Instr::CharacterClassNegated(klass)
                    if sp < text_len && !class_contains(klass, text[sp]) =>
                {
                    add_thread(
                        program,
                        thread.pc + 1,
                        sp + 1,
                        text_len,
                        thread.captures.clone(),
                        &mut visited,
                        &mut next,
                    );
                }
                // SPLIT / JUMP / assertions / SAVE are handled in
                // `add_thread` and never survive into a thread list.
                _ => {}
            }
        }
        current = next;
        // Done if no more threads are running or end of string reached.
        if current.is_empty() || sp >= text_len {
            break;
        }
        sp += 1;
    }
    matched.map(|caps| {
        // Pair the slots up into (start, end) spans.
        let mut out: Captures = Vec::new();
        let mut i = 0;
        while i + 1 < caps.len() {
            out.push(match (caps[i], caps[i + 1]) {
                (Some(s), Some(e)) => Some((s, e)),
                _ => None,
            });
            i += 2;
        }
        out
    })
}

impl Program {
    /// All non-overlapping matches of the program in `text`, in
    /// order — each entry is the capture spans of one match
    /// (slot 0 is the whole match). An empty match advances one
    /// byte so the scan always terminates (Pike-VM, linear time).
    pub fn find_all(&self, text: &str) -> Vec<Captures> {
        let bytes = text.as_bytes();
        let mut out = Vec::new();
        let mut from = 0usize;
        while from <= bytes.len() {
            let Some(caps) = self.run_from(text, from) else {
                break;
            };
            let whole = caps.first().and_then(|c| *c);
            match whole {
                Some((s, e)) => {
                    out.push(caps);
                    from = if e > s { e } else { s + 1 };
                }
                None => break,
            }
        }
        out
    }

    /// Run the program on the substring of `text` starting at byte
    /// offset `from` (the reported spans are absolute offsets).
    /// `None` when there is no match at or after `from`.
    pub fn run_from(&self, text: &str, from: usize) -> Option<Captures> {
        if from > text.len() {
            return None;
        }
        let sub = &text[from..];
        let caps = vm_run(self, sub.as_bytes())?;
        Some(
            caps.into_iter()
                .map(|c| c.map(|(s, e)| (s + from, e + from)))
                .collect(),
        )
    }
}

/// Find all non-overlapping matches of `pattern` in `text`.
/// Returns `None` when the pattern is malformed.
pub fn regex_find_all(pattern: &str, text: &str) -> Option<Vec<Captures>> {
    compile(pattern).map(|p| p.find_all(text))
}

/// Replace every match of `pattern` in `text` with `replacement`,
/// expanding `$1`…`$9` (and `$0` for the whole match) from the
/// capture groups — the replacement step Rufus' callers do by hand
/// after `cregex_program_run`. Returns `None` when the pattern is
/// malformed.
pub fn regex_replace_all(pattern: &str, text: &str, replacement: &str) -> Option<String> {
    let prog = compile(pattern)?;
    let mut out = String::new();
    let mut from = 0usize;
    let bytes = text.as_bytes();
    while from <= bytes.len() {
        let Some(caps) = prog.run_from(text, from) else {
            out.push_str(&text[from..]);
            break;
        };
        let Some((s, e)) = caps.first().and_then(|c| *c) else {
            out.push_str(&text[from..]);
            break;
        };
        out.push_str(&text[from..s]);
        // Expand $N references.
        let mut chars = replacement.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '$' {
                if let Some(d) = chars.peek().and_then(|c| c.to_digit(10)) {
                    chars.next();
                    let idx = d as usize;
                    if let Some(Some((gs, ge))) = caps.get(idx) {
                        out.push_str(&text[*gs..*ge]);
                    }
                } else {
                    out.push('$');
                }
            } else {
                out.push(c);
            }
        }
        from = if e > s { e } else { s + 1 };
        if from > bytes.len() {
            break;
        }
        let _ = bytes;
    }
    Some(out)
}

/// Convenience wrapper: compile `pattern` and test `text` —
/// the way Rufus uses the engine (e.g. progress-line matching in
/// `RunCommandWithProgress`).
/// Returns `None` when the pattern is malformed.
pub fn regex_search(pattern: &str, text: &str) -> Option<Option<Captures>> {
    compile(pattern).map(|p| p.run(text))
}

/// `true` when `pattern` matches anywhere in `text`.
/// Returns `None` when the pattern is malformed.
pub fn regex_is_match(pattern: &str, text: &str) -> Option<bool> {
    compile(pattern).map(|p| p.is_match(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caps_text(text: &str, caps: &[CaptureSpan], i: usize) -> Option<String> {
        caps.get(i)
            .and_then(|o| *o)
            .map(|(s, e)| text[s..e].to_string())
    }

    #[test]
    fn literal_and_unanchored_search() {
        let p = compile("boot").unwrap();
        assert!(p.is_match("rebootx64.efi"));
        assert!(!p.is_match("xyz"));
        let m = p.run("reboot").unwrap();
        assert_eq!(caps_text("reboot", &m, 0).as_deref(), Some("boot"));
    }

    #[test]
    fn anchors() {
        assert!(compile("^abc").unwrap().is_match("abcdef"));
        assert!(!compile("^abc").unwrap().is_match("xabcdef"));
        assert!(compile("abc$").unwrap().is_match("xxabc"));
        assert!(!compile("abc$").unwrap().is_match("abcx"));
        assert!(compile("^abc$").unwrap().is_match("abc"));
        assert!(!compile("^abc$").unwrap().is_match("abcd"));
    }

    #[test]
    fn dot_star_plus_question() {
        assert!(compile("a.c").unwrap().is_match("abc"));
        assert!(!compile("a.c").unwrap().is_match("ac"));
        assert!(compile("ab*c").unwrap().is_match("ac"));
        assert!(compile("ab*c").unwrap().is_match("abbbbc"));
        assert!(compile("ab+c").unwrap().is_match("abbbbc"));
        assert!(!compile("ab+c").unwrap().is_match("ac"));
        assert!(compile("colou?r").unwrap().is_match("color"));
        assert!(compile("colou?r").unwrap().is_match("colour"));
    }

    #[test]
    fn char_classes_and_ranges() {
        assert!(compile("[0-9]+").unwrap().is_match("abc123"));
        assert!(!compile("^[0-9]+$").unwrap().is_match("12a"));
        assert!(compile("[^0-9]+").unwrap().is_match("abc"));
        assert!(compile("[]a]+").unwrap().is_match("]]a"));
        assert!(compile("[a-cx-z]+").unwrap().is_match("axbyc"));
        assert!(!compile("[a-c]+").unwrap().is_match("d"));
        // Escaped `]` and `-` inside a class.
        assert!(compile(r"[\]]").unwrap().is_match("]"));
    }

    #[test]
    fn alternation_and_empty_branch() {
        let p = compile("cat|dog").unwrap();
        assert!(p.is_match("hotdog"));
        assert!(p.is_match("catfish"));
        assert!(!p.is_match("bird"));
        // `a|` means `a?` — matches the empty string.
        assert!(compile("a|").unwrap().is_match("b"));
        assert!(compile("|a").unwrap().is_match("b"));
        assert!(compile("a|").unwrap().run("b").unwrap()[0] == Some((0, 0)));
    }

    #[test]
    fn captures() {
        let p = compile("(ab)+(c)").unwrap();
        let m = p.run("xxababc").unwrap();
        assert_eq!(caps_text("xxababc", &m, 0).as_deref(), Some("ababc"));
        assert_eq!(caps_text("xxababc", &m, 1).as_deref(), Some("ab"));
        assert_eq!(caps_text("xxababc", &m, 2).as_deref(), Some("c"));
    }

    #[test]
    fn intervals() {
        assert!(compile("a{2,3}").unwrap().is_match("aa"));
        assert!(compile("a{2,3}").unwrap().is_match("aaa"));
        assert!(!compile("^a{2,3}$").unwrap().is_match("aaaa"));
        assert!(!compile("^a{2,3}$").unwrap().is_match("a"));
        assert!(compile("a{2,}").unwrap().is_match("aaaaa"));
        assert!(compile("^a{3}$").unwrap().is_match("aaa"));
        // Malformed interval is a literal `{`.
        assert!(compile("a{,3}").unwrap().is_match("a{,3}"));
        assert!(compile("a{2").unwrap().is_match("a{2"));
    }

    #[test]
    fn lazy_quantifier_prefers_shortest() {
        let p = compile("<.+?>").unwrap();
        let m = p.run("<a><b>").unwrap();
        assert_eq!(caps_text("<a><b>", &m, 0).as_deref(), Some("<a>"));
        let p = compile("<.+>").unwrap();
        let m = p.run("<a><b>").unwrap();
        assert_eq!(caps_text("<a><b>", &m, 0).as_deref(), Some("<a><b>"));
    }

    #[test]
    fn escapes_and_quantifier_as_literal() {
        assert!(compile(r"a\.b").unwrap().is_match("a.b"));
        assert!(!compile(r"a\.b").unwrap().is_match("axb"));
        // Leading `*` is a literal character.
        assert!(compile("*abc").unwrap().is_match("*abc"));
        assert!(compile(r"\(x\)").unwrap().is_match("(x)"));
    }

    #[test]
    fn malformed_patterns_are_rejected() {
        assert!(parse_pattern("(abc").is_none());
        assert!(parse_pattern("abc)").is_none());
        assert!(parse_pattern("[abc").is_none());
        assert!(parse_pattern("[z-a]").is_none());
        assert!(compile("[z-a]").is_none());
    }

    #[test]
    fn empty_pattern_matches_empty() {
        let p = compile("").unwrap();
        assert!(p.is_match("anything"));
        let m = p.run("abc").unwrap();
        assert_eq!(m[0], Some((0, 0)));
    }

    #[test]
    fn rufus_progress_line_pattern() {
        // Rufus matches oscdimg progress like `15.5% complete` with
        // `.*\r([0-9\.]+)% complete.*` — check the capture.
        let p = compile("([0-9.]+)% complete").unwrap();
        let m = p.run("15.5% complete").unwrap();
        assert_eq!(caps_text("15.5% complete", &m, 1).as_deref(), Some("15.5"));
        assert!(regex_is_match("boot[0-9]+\\.efi", "bootx64.efi") == Some(false));
        assert!(regex_is_match("bootx64\\.efi", "bootx64.efi") == Some(true));
    }

    #[test]
    fn huge_repeat_is_rejected_not_abort() {
        // P0 (100-agent run): compile("a{999999999999}") allocated
        // ~160 GiB and aborted the process. It must now be a clean
        // None — as must every other over-cap repeat.
        assert!(compile("a{999999999999}").is_none());
        assert!(compile("a{1000000}").is_none());
        assert!(compile("a{0,999999999999}").is_none());
        assert!(compile("a{999999999999,}").is_none());
        assert!(compile("a{1001}").is_none());
        // Nested repeats explode multiplicatively: the per-interval
        // cap alone cannot stop (a{1000}){1000} — the program-size
        // cap must catch it.
        assert!(compile("(a{1000}){1000}").is_none());
        assert!(compile("(a{101}){1000}").is_none());
        // The caps themselves still work: at the boundary, and just
        // under it, compilation succeeds and matches.
        assert!(compile("a{1000}").is_some());
        assert!(compile("^a{1000}$").unwrap().is_match(&"a".repeat(1000)));
        assert!(!compile("^a{1000}$").unwrap().is_match(&"a".repeat(999)));
        // The public helpers surface the same clean None.
        assert!(regex_is_match("a{999999999999}", "aaa").is_none());
        assert!(regex_find_all("a{999999999999}", "aaa").is_none());
        // count_instructions must saturate, never overflow/panic.
        let root = parse_pattern("(a{1000}){1000}").unwrap();
        assert!(root.count_instructions() > MAX_PROGRAM_INSTRUCTIONS);
    }

    #[test]
    fn no_catastrophic_backtracking_on_nested_star() {
        // Pike VM is linear-time; (a*)* on a long non-match must
        // return quickly.
        let p = compile("(a*)*b").unwrap();
        assert!(!p.is_match(&"a".repeat(200)));
        assert!(p.is_match(&format!("{}b", "a".repeat(200))));
    }

    #[test]
    fn find_all_and_replace() {
        let p = compile("[0-9]+").unwrap();
        let all = p.find_all("a12b3c456");
        assert_eq!(all.len(), 3);
        assert_eq!(caps_text("a12b3c456", &all[0], 0).as_deref(), Some("12"));
        assert_eq!(caps_text("a12b3c456", &all[2], 0).as_deref(), Some("456"));
        assert_eq!(regex_find_all("ab", "ababab").unwrap().len(), 3);
        assert_eq!(
            regex_replace_all("([0-9]+)", "a12b3", "[$1]").as_deref(),
            Some("a[12]b[3]")
        );
        assert_eq!(
            regex_replace_all("cat|dog", "hotdog cat", "pet").as_deref(),
            Some("hotpet pet")
        );
        assert_eq!(regex_replace_all("[", "x", "y"), None);
        // Empty match advances: "x*" on "ab" finds two empty matches.
        let p = compile("x*").unwrap();
        assert_eq!(p.find_all("ab").len(), 3);
    }
}
