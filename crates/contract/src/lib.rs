// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Bind-time obligations** of KISS-Contract: parse a Dispatch expression (KISS-CONTRACT-6.6-0006) and *bind* it against a launch
//! environment (6.12-0001), with the pinned division semantics (6.6-0009) and the typed declines of 6.12-0003..-0006.
//!
//! A contract is produced and read at **build time**; a kernel is launched at **bind time**, against a [`Environment`]. A malformed
//! expression is a build-time fault ([`ParseError`], 6.12-0002), never a bind-time decline ([`BindDecline`]).
//!
//! **Draft-tracking.** KISS-Contract §6.12 is a Draft (the freeze gate is unmet); this crate follows it, expect rework when it moves.
//! Every rule below cites its clause id. Where the Draft does not name a decline code, the code here is this crate's choice and is
//! marked `(not named by the Draft)`.
//!
//! # Hello world
//!
//! ```
//! use fireline_contract::{BindDecline, Environment, Expr};
//!
//! let expr = Expr::parse("ceil_div(n,4)*4")?;
//! let mut env = Environment::new();
//! env.set_scalar("n", 10);
//! assert_eq!(expr.bind(&env, None), Ok(12));
//!
//! // A symbol the environment does not assign declines; no zero or default is substituted (6.12-0003).
//! assert_eq!(expr.bind(&Environment::new(), None), Err(BindDecline::UnboundSymbol("n".into())));
//! # Ok::<(), fireline_contract::ParseError>(())
//! ```

#[cfg(test)]
mod bind_vectors_tests;
pub mod consistency;
pub mod document;
pub mod dtypes;
pub mod fields;
pub mod identity;
pub mod interface;
mod json;
pub mod kiss_tables;
pub mod layout;
pub mod op_dag;
pub mod op_facts;
pub mod op_identity;
pub mod op_resolve;
pub mod read;
pub mod residue;
pub mod values;
pub mod wire;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::ops::RangeInclusive;

/// Nesting limit for parentheses and calls: a hostile expression must not overflow the stack (KISS-CONTRACT-6.1-0004 spirit).
/// This limit is this crate's choice (not named by the Draft).
pub const MAX_DEPTH: usize = 128;

/// A build-time fault: the text is not an expression the §6.6-0006 grammar accepts over the launch-scalar vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// Not ASCII, an unexpected character, an unexpected end, trailing input, or an unknown function.
    Syntax(String),
    /// A name outside the launch-scalar symbol vocabulary of 6.5-0004a (6.6-0006: "MUST NOT reference a symbol absent from the vocabulary").
    UnknownSymbol(String),
    /// A scalar symbol was subscripted, or a rank-length array symbol was used without a subscript (6.6-0006).
    Subscript(String),
    /// A decimal literal that does not fit a signed 64-bit integer (not named by the Draft).
    Literal(String),
    /// Nesting deeper than [`MAX_DEPTH`].
    TooDeep,
    /// A divisor that names no launch-scalar symbol and is zero (`/`) or not positive (`ceil_div`), such as `n / 0` or `ceil_div(8, 0)`:
    /// it cannot depend on the environment, so it is a build-time fault, not a bind-time decline (CONTRACT-6.12-0007, -0008).
    ConstantDivisor(i64),
    /// A subtree that names no launch-scalar symbol and whose `+`, `-` or `*` leaves the signed 64-bit range, or is `i64::MIN / -1`,
    /// such as `9223372036854775807 + 1` or `ceil_div(1, 9223372036854775807 + 1)`: it cannot depend on the environment, so it is a
    /// build-time fault, not a bind-time `affine_overflow` (CireSnave 2026-12-17, board 677 886 a; KISS#886).
    ConstantOverflow,
    /// A subscript `sym[k]` with `k >= rank`, where the contract declares the rank (see [`Expr::parse_with_rank`]). An out-of-bounds
    /// subscript is a build-time fault: the rank is the contract's, not the launch's (KISS `Decline::SubscriptOutOfBounds`, no code name).
    SubscriptOutOfBounds {
        /// The array symbol.
        symbol: String,
        /// The literal subscript.
        index: usize,
        /// The declared rank.
        rank: usize,
    },
}

impl ParseError {
    /// The code is always `build_time`: 6.12-0002 says a malformed expression is a build-time fault.
    #[must_use]
    pub fn code(&self) -> &'static str {
        "build_time"
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax(m) => write!(f, "build_time: syntax: {m}"),
            Self::UnknownSymbol(s) => write!(
                f,
                "build_time: `{s}` is not in the launch-scalar vocabulary"
            ),
            Self::Subscript(s) => write!(f, "build_time: wrong subscript use of `{s}`"),
            Self::Literal(s) => write!(f, "build_time: literal `{s}` does not fit i64"),
            Self::TooDeep => write!(f, "build_time: nesting deeper than {MAX_DEPTH}"),
            Self::ConstantDivisor(d) => write!(f, "build_time: constant divisor {d}"),
            Self::ConstantOverflow => write!(f, "build_time: constant overflows i64"),
            Self::SubscriptOutOfBounds {
                symbol,
                index,
                rank,
            } => write!(
                f,
                "build_time: `{symbol}[{index}]` is out of bounds for rank {rank}"
            ),
        }
    }
}

impl std::error::Error for ParseError {}

/// A typed decline raised at bind time. The first failing step names the decline (6.12-0006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindDecline {
    /// `unbound_symbol` (6.12-0003): the symbol is in the vocabulary but the environment does not assign it.
    UnboundSymbol(String),
    /// `extent_out_of_range` (6.12-0004): the final value is negative or outside the declared range.
    ExtentOutOfRange(i64),
    /// `affine_overflow` (6.12-0005): `+`, `-` or `*` left the signed 64-bit range, or `i64::MIN / -1` (6.6-0009(d)).
    AffineOverflow,
    /// `division_by_zero` (CONTRACT-6.12-0007; 6.6-0009(c)): bind-time only when the divisor names a launch-scalar symbol.
    DivisionByZero,
    /// `ceil_div_divisor` (CONTRACT-6.12-0008; 6.6-0009(b)): a zero or negative `ceil_div` divisor, bind-time only when it names a symbol.
    CeilDivDivisor(i64),
    /// `subscript_out_of_range` (6.6-0006: an out-of-bounds subscript is a typed decline; KISS's reference reports it at **build** time when
    /// the contract declares the rank, see [`Expr::parse_with_rank`], so this is the case of an expression parsed without a rank, or an
    /// environment array shorter than the declared one. The Draft does not say whether it is a build-time
    /// or bind-time one, and the rank is known only from the environment, so it is raised here; code name not named by the Draft).
    SubscriptOutOfRange {
        symbol: String,
        index: usize,
        len: usize,
    },
    /// `slot_overlap` (CONTRACT-6.5-0019, 6.12-0002): two bundle slots' byte hulls intersect, bound against this launch's environment. Carries
    /// both slot names, the first overlapping pair in declaration order.
    SlotOverlap(String, String),
    /// A bundle slot whose dtype width the caller's table does not know (the Classify table is not copied here; see [`layout::check_slot_overlap`]).
    SlotDtypeWidth(String),
    /// A bundle slot expression that does not parse (a hand-built slot: slots read by [`layout::parse_layout`] were already parsed).
    SlotExpression(String),
    /// `array_length` (CONTRACT-6.5-0012): a per-operand `extents{i}` or `strides{i}` array whose length is not the contract's declared rank.
    ArrayLength {
        /// The array symbol.
        symbol: String,
        /// The declared rank.
        rank: usize,
        /// The length the environment assigned.
        len: usize,
    },
}

impl BindDecline {
    /// The decline code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnboundSymbol(_) => "unbound_symbol",
            Self::ExtentOutOfRange(_) => "extent_out_of_range",
            Self::AffineOverflow => "affine_overflow",
            Self::DivisionByZero => "division_by_zero",
            Self::CeilDivDivisor(_) => "ceil_div_divisor",
            Self::SubscriptOutOfRange { .. } => "subscript_out_of_range",
            Self::SlotOverlap(..) => "slot_overlap",
            Self::SlotDtypeWidth(_) => "slot_dtype_width",
            Self::SlotExpression(_) => "slot_expression",
            Self::ArrayLength { .. } => "array_length",
        }
    }
}

impl fmt::Display for BindDecline {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnboundSymbol(s) => write!(f, "unbound_symbol: `{s}`"),
            Self::ExtentOutOfRange(v) => write!(f, "extent_out_of_range: {v}"),
            Self::AffineOverflow => write!(f, "affine_overflow"),
            Self::DivisionByZero => write!(f, "division_by_zero"),
            Self::CeilDivDivisor(d) => write!(f, "ceil_div_divisor: {d}"),
            Self::SlotOverlap(a, b) => write!(f, "slot_overlap: `{a}` and `{b}`"),
            Self::SlotDtypeWidth(d) => write!(f, "slot_dtype_width: `{d}`"),
            Self::SlotExpression(e) => write!(f, "slot_expression: `{e}`"),
            Self::ArrayLength { symbol, rank, len } => {
                write!(
                    f,
                    "array_length: `{symbol}` has length {len}, the declared rank is {rank}"
                )
            }
            Self::SubscriptOutOfRange { symbol, index, len } => {
                write!(
                    f,
                    "subscript_out_of_range: `{symbol}[{index}]`, length {len}"
                )
            }
        }
    }
}

impl std::error::Error for BindDecline {}

/// A **bound environment** (6.12-0001): an `i64` for each assigned launch-scalar symbol and a length-`rank` array for each assigned
/// rank-length array symbol. A symbol of the vocabulary that is not assigned stays unbound.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Environment {
    scalars: BTreeMap<String, i64>,
    arrays: BTreeMap<String, Vec<i64>>,
}

impl Environment {
    /// An environment that assigns nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Assign a scalar symbol: `n`, `ws_bytes`, `off{i}` or `param{i}` (6.5-0004a classes 3, 4, 7, 8).
    ///
    /// A name outside that set is stored but no expression can reference it (`Expr::parse` rejects it).
    pub fn set_scalar(&mut self, symbol: &str, value: i64) -> &mut Self {
        self.scalars.insert(symbol.to_owned(), value);
        self
    }

    /// Assign a rank-length array symbol: `extents{i}`, `strides{i}` or `idx_extents{i}` (6.5-0004a classes 1, 2, 5).
    pub fn set_array(&mut self, symbol: &str, values: &[i64]) -> &mut Self {
        self.arrays.insert(symbol.to_owned(), values.to_vec());
        self
    }

    /// Check that every per-operand `extents{i}` and `strides{i}` array this environment assigns has exactly the contract's declared `rank`
    /// entries (CONTRACT-6.5-0012: "every per-operand `extents` / `strides` array length MUST equal `rank`"). A scalar such as `off{i}` is a
    /// single value and is not sized from `rank`; `idx_extents{i}` is sized by the index operand's own rank (6.5-0013), not the contract's, so
    /// it is not checked here. Arrays are checked in symbol order and the first mismatch names the decline.
    ///
    /// # Errors
    /// [`BindDecline::ArrayLength`] naming the first array of the wrong length.
    pub fn check_rank(&self, rank: usize) -> Result<(), BindDecline> {
        let operand_indexed = |name: &str, prefix: &str| {
            name.strip_prefix(prefix)
                .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        };
        for (symbol, values) in &self.arrays {
            let per_operand =
                operand_indexed(symbol, "extents") || operand_indexed(symbol, "strides");
            if per_operand && values.len() != rank {
                return Err(BindDecline::ArrayLength {
                    symbol: symbol.clone(),
                    rank,
                    len: values.len(),
                });
            }
        }
        Ok(())
    }
}

/// How a symbol name is classified by the launch-scalar vocabulary (6.5-0004a).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Scalar,
    Array,
}

/// `Some(kind)` for a name in the launch-scalar vocabulary of 6.5-0004a. The set is the standard's; whether a *contract's* Interface
/// declares it (6.5-0004a "the document's vocabulary") is not known here, so a name of the right shape that the environment does not
/// assign is `unbound_symbol`, never a build-time fault.
fn classify(name: &str) -> Option<Kind> {
    let indexed = |prefix: &str| {
        name.strip_prefix(prefix)
            .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
    };
    if name == "n" || name == "ws_bytes" || indexed("off") || indexed("param") {
        Some(Kind::Scalar)
    } else if indexed("extents") || indexed("strides") || indexed("idx_extents") {
        Some(Kind::Array)
    } else {
        None
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    Lit(i64),
    Scalar(String),
    Elem(String, usize),
    Bin(char, Box<Node>, Box<Node>),
    CeilDiv(Box<Node>, Box<Node>),
}

/// A parsed Dispatch expression (6.6-0006): symbols, non-negative decimal literals, `+ - * /`, `ceil_div(a,b)`, parentheses and `sym[k]`.
/// There is no unary minus. `*` and `/` bind tighter than `+` and `-`; equal precedence is left-associative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    root: Node,
}

/// What a contract tells the parser about the expression it is parsing: its declared **rank** and its own **launch-scalar vocabulary**
/// (6.5-0004a: the symbols its Interface `positional_signature` declares). Both are optional; an empty [`Context`] is [`Expr::parse`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Context {
    rank: Option<usize>,
    vocabulary: Option<BTreeSet<String>>,
}

impl Context {
    /// A context that knows nothing: the standard's vocabulary and no declared rank.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Declare the rank: a subscript `sym[k]` with `k >= rank` is then a build-time fault ([`ParseError::SubscriptOutOfBounds`]).
    #[must_use]
    pub fn with_rank(mut self, rank: usize) -> Self {
        self.rank = Some(rank);
        self
    }

    /// Declare the contract's launch-scalar vocabulary: a symbol of the standard's classes that is **not** in the set is outside this
    /// contract's vocabulary and is a build-time [`ParseError::UnknownSymbol`] (6.5-0004a, 6.6-0006: "MUST NOT reference a symbol absent
    /// from the vocabulary"), for example `strides0` in a fully packed cell.
    #[must_use]
    pub fn with_vocabulary(mut self, vocabulary: BTreeSet<String>) -> Self {
        self.vocabulary = Some(vocabulary);
        self
    }

    /// The context of an Interface: its declared rank and the vocabulary its `positional_signature` declares.
    #[must_use]
    pub fn of_interface(rank: usize, signature: &interface::Signature) -> Self {
        Self::new()
            .with_rank(rank)
            .with_vocabulary(signature.vocabulary())
    }
}

struct Parser<'a> {
    s: &'a [u8],
    at: usize,
    depth: usize,
    /// The contract's launch-scalar vocabulary, when the caller knows it: a symbol outside it is a build-time fault.
    vocabulary: Option<&'a BTreeSet<String>>,
    /// The contract-declared rank, when the caller knows it: a subscript at or past it is a build-time fault.
    rank: Option<usize>,
}

impl Parser<'_> {
    /// The next byte. An expression carries **no whitespace** (6.6-0006, contract 6): `n+1` is the one spelling, and a space is an
    /// unexpected character, so a document's bytes stay exact (6.6-0009).
    fn peek(&mut self) -> Option<u8> {
        self.s.get(self.at).copied()
    }

    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn expect(&mut self, c: u8) -> Result<(), ParseError> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(self.err(&format!("expected `{}`", c as char)))
        }
    }

    fn err(&self, m: &str) -> ParseError {
        ParseError::Syntax(format!("{m} at byte {}", self.at))
    }

    fn enter(&mut self) -> Result<(), ParseError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            Err(ParseError::TooDeep)
        } else {
            Ok(())
        }
    }

    fn expr(&mut self) -> Result<Node, ParseError> {
        self.enter()?;
        let mut lhs = self.term()?;
        while let Some(op @ (b'+' | b'-')) = self.peek() {
            self.at += 1;
            let rhs = self.term()?;
            lhs = Node::Bin(op as char, Box::new(lhs), Box::new(rhs));
        }
        self.depth -= 1;
        Ok(lhs)
    }

    fn term(&mut self) -> Result<Node, ParseError> {
        let mut lhs = self.atom()?;
        while let Some(op @ (b'*' | b'/')) = self.peek() {
            self.at += 1;
            let rhs = self.atom()?;
            lhs = Node::Bin(op as char, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }

    fn atom(&mut self) -> Result<Node, ParseError> {
        match self.peek() {
            Some(b'(') => {
                self.at += 1;
                let e = self.expr()?;
                self.expect(b')')?;
                Ok(e)
            }
            Some(c) if c.is_ascii_digit() => {
                let start = self.at;
                while self.s.get(self.at).is_some_and(u8::is_ascii_digit) {
                    self.at += 1;
                }
                let text = std::str::from_utf8(&self.s[start..self.at]).unwrap_or_default();
                // 6.6-0006 and 6.11-0001: a literal is canonical decimal, `7`, never `007`.
                if text.len() > 1 && text.starts_with('0') {
                    return Err(ParseError::Literal(text.to_owned()));
                }
                text.parse::<i64>()
                    .map(Node::Lit)
                    .map_err(|_| ParseError::Literal(text.to_owned()))
            }
            Some(c) if c.is_ascii_alphabetic() || c == b'_' => {
                let start = self.at;
                while self
                    .s
                    .get(self.at)
                    .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
                {
                    self.at += 1;
                }
                let name = std::str::from_utf8(&self.s[start..self.at])
                    .unwrap_or_default()
                    .to_owned();
                self.named(name)
            }
            Some(_) => Err(self.err("unexpected character")),
            None => Err(self.err("unexpected end")),
        }
    }

    fn named(&mut self, name: String) -> Result<Node, ParseError> {
        if name == "ceil_div" {
            self.expect(b'(')?;
            let a = self.expr()?;
            self.expect(b',')?;
            let b = self.expr()?;
            self.expect(b')')?;
            return Ok(Node::CeilDiv(Box::new(a), Box::new(b)));
        }
        let kind = classify(&name).ok_or_else(|| {
            if self.peek() == Some(b'(') {
                ParseError::Syntax(format!("unknown function `{name}`"))
            } else {
                ParseError::UnknownSymbol(name.clone())
            }
        })?;
        if let Some(v) = self.vocabulary
            && !v.contains(&name)
        {
            return Err(ParseError::UnknownSymbol(name));
        }
        let subscripted = self.eat(b'[');
        match (kind, subscripted) {
            (Kind::Scalar, false) => Ok(Node::Scalar(name)),
            (Kind::Array, true) => {
                let start = self.at;
                while self.s.get(self.at).is_some_and(u8::is_ascii_digit) {
                    self.at += 1;
                }
                let text = std::str::from_utf8(&self.s[start..self.at]).unwrap_or_default();
                // 6.6-0006: `k` is a non-negative decimal integer literal, canonical (6.11-0001).
                if text.len() > 1 && text.starts_with('0') {
                    return Err(ParseError::Literal(text.to_owned()));
                }
                let k = text
                    .parse::<usize>()
                    .map_err(|_| self.err("expected a non-negative integer subscript"))?;
                self.expect(b']')?;
                if let Some(rank) = self.rank.filter(|&r| k >= r) {
                    return Err(ParseError::SubscriptOutOfBounds {
                        symbol: name,
                        index: k,
                        rank,
                    });
                }
                Ok(Node::Elem(name, k))
            }
            _ => Err(ParseError::Subscript(name)),
        }
    }
}

impl Expr {
    /// Parse an expression. A fault here is a **build-time** fault (6.12-0002), never one of the bind-time declines.
    ///
    /// # Errors
    /// [`ParseError`] when the text is not accepted by the §6.6-0006 grammar over the launch-scalar vocabulary.
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        Self::parse_inner(text, &Context::new())
    }

    /// Parse an expression for a contract that declares its [`Context`] (its rank and its own launch-scalar vocabulary). A fault here is a
    /// **build-time** fault (6.12-0002): a symbol outside the contract's vocabulary is [`ParseError::UnknownSymbol`] even when it is one of
    /// the standard's names, and an out-of-bounds subscript is [`ParseError::SubscriptOutOfBounds`].
    ///
    /// # Errors
    /// [`ParseError`].
    pub fn parse_in(text: &str, context: &Context) -> Result<Self, ParseError> {
        Self::parse_inner(text, context)
    }

    /// Parse an expression for a contract that **declares its rank**: a subscript `sym[k]` with `k >= rank` is a build-time fault
    /// ([`ParseError::SubscriptOutOfBounds`]), not a bind-time decline, because the rank is the contract's and not the launch's. KISS's
    /// reference reports it at build time (it has no code name for it yet). With a rank, [`BindDecline::SubscriptOutOfRange`] is left
    /// only for an environment whose array is shorter than the declared rank.
    ///
    /// # Errors
    /// [`ParseError`], including [`ParseError::SubscriptOutOfBounds`].
    pub fn parse_with_rank(text: &str, rank: usize) -> Result<Self, ParseError> {
        Self::parse_inner(text, &Context::new().with_rank(rank))
    }

    fn parse_inner(text: &str, context: &Context) -> Result<Self, ParseError> {
        if !text.is_ascii() {
            return Err(ParseError::Syntax(
                "expressions are ASCII (6.6-0006)".into(),
            ));
        }
        let mut p = Parser {
            s: text.as_bytes(),
            at: 0,
            depth: 0,
            vocabulary: context.vocabulary.as_ref(),
            rank: context.rank,
        };
        let root = p.expr()?;
        if p.peek().is_some() {
            return Err(p.err("trailing input"));
        }
        fold_constants(&root)?;
        Ok(Self { root })
    }

    /// Bind the expression against `env` at **bind time** (6.12-0001).
    ///
    /// Evaluation is left to right; at each operand the symbol lookup (6.12-0003) comes first, then the arithmetic step (6.12-0005, 6.6-0009),
    /// and the first failing step names the decline (6.12-0006). The non-negative and range gate (6.12-0004) runs last, on the final value
    /// only: a negative intermediate is legal. `range` is the range the field declares, if any; it is checked before any narrowing.
    ///
    /// # Errors
    /// [`BindDecline`] naming the first failing step.
    pub fn bind(
        &self,
        env: &Environment,
        range: Option<RangeInclusive<i64>>,
    ) -> Result<i64, BindDecline> {
        let v = bind_node(&self.root, env)?;
        if v < 0 || range.is_some_and(|r| !r.contains(&v)) {
            return Err(BindDecline::ExtentOutOfRange(v));
        }
        Ok(v)
    }

    /// Bind the expression **without** the extent gate of 6.12-0004: the final value may be negative. For a quantity that is not an extent,
    /// such as a stride (6.5-0005: `< 0` is reversed). Every other step (lookup, arithmetic, overflow, division) is the same as [`Expr::bind`].
    ///
    /// # Errors
    /// [`BindDecline`] naming the first failing step.
    pub fn bind_signed(&self, env: &Environment) -> Result<i64, BindDecline> {
        bind_node(&self.root, env)
    }
}

/// Fold a subtree at build time. `Ok(Some(v))` is a subtree that names no symbol and has value `v`; `Ok(None)` names a symbol (left to
/// bind time). A symbol-free subtree is fixed at build time, so one that cannot be evaluated is a build-time fault, not a bind-time
/// decline: a zero (or, for `ceil_div`, non-positive) divisor (CONTRACT-6.12-0007, -0008) and a `+ - *` or `i64::MIN / -1` that leaves
/// the signed 64-bit range ([`ParseError::ConstantOverflow`]; CireSnave 2026-12-17, board 677 886 a). Only a divisor or an
/// intermediate that names a symbol can decline at bind time.
fn fold_constants(node: &Node) -> Result<Option<i64>, ParseError> {
    match node {
        Node::Lit(v) => Ok(Some(*v)),
        Node::Scalar(_) | Node::Elem(..) => Ok(None),
        Node::Bin(op, l, r) => {
            let (a, b) = (fold_constants(l)?, fold_constants(r)?);
            if *op == '/' && b == Some(0) {
                return Err(ParseError::ConstantDivisor(0));
            }
            let (Some(a), Some(b)) = (a, b) else {
                return Ok(None);
            };
            let v = match op {
                '+' => a.checked_add(b),
                '-' => a.checked_sub(b),
                '*' => a.checked_mul(b),
                _ => a.checked_div(b),
            };
            v.map(Some).ok_or(ParseError::ConstantOverflow)
        }
        Node::CeilDiv(l, r) => {
            let (a, b) = (fold_constants(l)?, fold_constants(r)?);
            if let Some(d) = b.filter(|d| *d <= 0) {
                return Err(ParseError::ConstantDivisor(d));
            }
            Ok(a.zip(b).map(|(a, b)| a / b + i64::from(a % b > 0)))
        }
    }
}

/// Walks the parsed arithmetic tree to an `i64`. This is a plain integer-expression walker: it never runs code, shells out or reads input.
fn bind_node(node: &Node, env: &Environment) -> Result<i64, BindDecline> {
    match node {
        Node::Lit(v) => Ok(*v),
        Node::Scalar(s) => env
            .scalars
            .get(s)
            .copied()
            .ok_or_else(|| BindDecline::UnboundSymbol(s.clone())),
        Node::Elem(s, k) => {
            let a = env
                .arrays
                .get(s)
                .ok_or_else(|| BindDecline::UnboundSymbol(s.clone()))?;
            a.get(*k)
                .copied()
                .ok_or_else(|| BindDecline::SubscriptOutOfRange {
                    symbol: s.clone(),
                    index: *k,
                    len: a.len(),
                })
        }
        Node::Bin(op, l, r) => {
            // Left operand fully, then right operand fully, then the arithmetic step (6.12-0006).
            let a = bind_node(l, env)?;
            let b = bind_node(r, env)?;
            match op {
                '+' => a.checked_add(b).ok_or(BindDecline::AffineOverflow),
                '-' => a.checked_sub(b).ok_or(BindDecline::AffineOverflow),
                '*' => a.checked_mul(b).ok_or(BindDecline::AffineOverflow),
                // `/` truncates toward zero (6.6-0009(a)); a zero divisor is a decline (c); i64::MIN / -1 is a decline (d).
                _ => {
                    if b == 0 {
                        Err(BindDecline::DivisionByZero)
                    } else {
                        a.checked_div(b).ok_or(BindDecline::AffineOverflow)
                    }
                }
            }
        }
        Node::CeilDiv(l, r) => {
            let a = bind_node(l, env)?;
            let b = bind_node(r, env)?;
            // 6.6-0009(b): the true ceiling, divisor positive; never the truncating (a + b - 1) / b.
            if b <= 0 {
                return Err(BindDecline::CeilDivDivisor(b));
            }
            let (q, r) = (a / b, a % b);
            Ok(if r > 0 { q + 1 } else { q })
        }
    }
}
