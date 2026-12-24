// SPDX-License-Identifier: MIT OR Apache-2.0
//! The **wire fields of contract versions 6 and 7**, each read from the value text of a field line [`crate::fields::parse_contract`] already
//! placed by its schema: the Guarantees `accumulation_k` (6.8-0015), the Interface `output_extents` (6.5-0021), the Semantics
//! `lift_residue` (6.4-0012), the Provenance `revision_base` array (6.9-0009) and the strict accuracy-tier entry (6.8-0002).
//!
//! Every reader returns a typed [`WireError`] naming the field and the clause, never a panic, and never pads, truncates or repairs.
//! The value is exact bytes (6.0-0001): `, ` between array elements, no other whitespace, canonical decimals (6.11-0001).

use core::fmt;
use std::collections::BTreeSet;

use crate::dtypes::DtypeSource;
use crate::residue::ResidueCategory;
use crate::{Context, Expr};

/// A wire field whose value its clause does not allow. Each is a typed decline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireError {
    /// The field line's key.
    pub field: &'static str,
    /// The clause that states the rule.
    pub clause: &'static str,
    /// What was wrong, naming the offending text.
    pub detail: String,
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}): {}", self.field, self.clause, self.detail)
    }
}

impl std::error::Error for WireError {}

fn err(field: &'static str, clause: &'static str, detail: impl Into<String>) -> WireError {
    WireError {
        field,
        clause,
        detail: detail.into(),
    }
}

/// The elements of a `[a, b, c]` array value (6.11-0001): `[`, elements separated by exactly `, `, `]`; `[]` is no element.
fn array(field: &'static str, clause: &'static str, value: &str) -> Result<Vec<String>, WireError> {
    let inner = value
        .strip_prefix('[')
        .and_then(|v| v.strip_suffix(']'))
        .ok_or_else(|| err(field, clause, format!("not an array: {value:?}")))?;
    Ok(if inner.is_empty() {
        Vec::new()
    } else {
        split_top(inner)
    })
}

/// Split on the top-level `, ` only: a `, ` inside `(...)`, `[...]` or `{...}` belongs to the element.
fn split_top(s: &str) -> Vec<String> {
    let (mut depth, mut start, mut out) = (0i32, 0usize, Vec::new());
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 0 && b.get(i + 1) == Some(&b' ') => {
                out.push(s[start..i].to_owned());
                start = i + 2;
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    out.push(s[start..].to_owned());
    out
}

/// A canonical decimal (6.11-0001): `0`, or a digit `1`-`9` then digits.
fn canonical_u64(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) || (s.len() > 1 && s.starts_with('0'))
    {
        return None;
    }
    s.parse().ok()
}

/// A real (6.11-0010): `f32:` and eight, or `f64:` and sixteen, lowercase hex digits; the IEEE bits.
fn real(s: &str) -> Option<Real> {
    let hex = |h: &str, n: usize| {
        (h.len() == n && h.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
            .then(|| u64::from_str_radix(h, 16).ok())
            .flatten()
    };
    if let Some(h) = s.strip_prefix("f32:") {
        return hex(h, 8).map(|b| Real::F32(b as u32));
    }
    hex(s.strip_prefix("f64:")?, 16).map(Real::F64)
}

/// A real of 6.11-0010, held as its bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Real {
    /// `f32:<8 hex>`.
    F32(u32),
    /// `f64:<16 hex>`.
    F64(u64),
}

impl Real {
    /// Whether the value is finite and greater than zero.
    #[must_use]
    pub fn is_finite_positive(self) -> bool {
        match self {
            Self::F32(b) => {
                let v = f32::from_bits(b);
                v.is_finite() && v > 0.0
            }
            Self::F64(b) => {
                let v = f64::from_bits(b);
                v.is_finite() && v > 0.0
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------------
// Guarantees `accumulation_k` (6.8-0015)
// ---------------------------------------------------------------------------------------------------------------------------------

/// One element of `accumulation_k`: the per-cell constant `k(S, A)` for compute dtype `S` and accumulation type `A`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccumulationK {
    /// The compute dtype token `S`.
    pub compute: String,
    /// The accumulation type token `A`.
    pub accumulator: String,
    /// The constant, finite and positive.
    pub k: Real,
}

/// Read the Guarantees `accumulation_k` value: `[<S>/<A>{k=<real>}, ...]`, each dtype a KISS-Classify token, each `k` a finite positive
/// real, the elements ascending by the bytes of `<S>/<A>` with no duplicate key. A present field names at least one cell.
///
/// # Errors
/// A [`WireError`] for any other spelling, an unknown dtype, a `k` that is not finite and positive, a duplicate or an out-of-order array.
pub fn parse_accumulation_k(
    value: &str,
    dtypes: &dyn DtypeSource,
) -> Result<Vec<AccumulationK>, WireError> {
    const F: &str = "accumulation_k";
    const C: &str = "6.8-0015";
    let elements = array(F, C, value)?;
    if elements.is_empty() {
        return Err(err(F, C, "an empty array names no cell"));
    }
    let mut out: Vec<AccumulationK> = Vec::new();
    for el in &elements {
        let bad = || err(F, C, format!("not `<S>/<A>{{k=<real>}}`: {el:?}"));
        let body = el.strip_suffix('}').ok_or_else(bad)?;
        let (key, k) = body.split_once("{k=").ok_or_else(bad)?;
        let (s, a) = key.split_once('/').ok_or_else(bad)?;
        for t in [s, a] {
            if dtypes.storage_bits(t).is_none() {
                return Err(err(F, C, format!("unknown dtype token {t:?}")));
            }
        }
        let k = real(k).ok_or_else(|| err(F, C, format!("not a real: {k:?}")))?;
        if !k.is_finite_positive() {
            return Err(err(F, C, format!("k is not finite and positive: {el:?}")));
        }
        if let Some(prev) = out.last() {
            let before = format!("{}/{}", prev.compute, prev.accumulator);
            if before == key {
                return Err(err(F, C, format!("duplicate key {key:?}")));
            }
            if before.as_bytes() > key.as_bytes() {
                return Err(err(F, C, format!("{key:?} is out of order")));
            }
        }
        out.push(AccumulationK {
            compute: s.to_owned(),
            accumulator: a.to_owned(),
            k,
        });
    }
    Ok(out)
}

/// Whether the cell is **accumulator-keyed** (6.8-0012): a reduction (`rdc`), a contraction (`ctr`) or a scan cell by its `structure_key`
/// class, or a cell whose `op_dag` has an `Op` combining by `atomic-add` (the floating-point `atomic-add` cell). Such a cell MUST carry
/// `accumulation_k` (6.8-0015).
#[must_use]
pub fn accumulator_keyed(accept_predicate: &str, dag: &crate::op_dag::OpDag<'_>) -> bool {
    let by_key = matches!(
        accept_predicate.split('|').nth(1),
        Some("rdc" | "ctr" | "scn")
    );
    by_key
        || dag.nodes.iter().any(|n| {
            matches!(n, crate::op_dag::Node::Op { op_attrs, .. }
                if op_attrs.iter().any(|(k, v)| *k == "combine" && *v == "atomic-add"))
        })
}

// ---------------------------------------------------------------------------------------------------------------------------------
// Interface `output_extents` (6.5-0021)
// ---------------------------------------------------------------------------------------------------------------------------------

/// What the Interface states about one output operand's extents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutputExtents {
    /// `-`: no extents are stated; the shape check is **undetermined** for this output, never inconsistent (6.4-0011).
    Undetermined,
    /// One 6.6-0006 expression per axis, spelled without whitespace.
    Axes(Vec<String>),
}

/// Read the Interface `output_extents` value: an array with exactly one element per output operand, in canonical operand order; each `-`
/// or `extents(<e0>,<e1>,...)` with exactly `rank` expressions, each valid in the 6.6-0006 grammar over this contract's launch-scalar
/// vocabulary `context`. Never pads or truncates. `outputs` is the number of output operands when the caller knows it (the
/// `positional_signature` of a contract may not name them); `None` checks every other rule and takes the array's own length.
///
/// # Errors
/// A [`WireError`] for a count that differs from `outputs`, an `extents(...)` whose expression count differs from `rank`, an element
/// carrying whitespace, or an expression the grammar declines.
pub fn parse_output_extents(
    value: &str,
    outputs: Option<usize>,
    rank: usize,
    context: &Context,
) -> Result<Vec<OutputExtents>, WireError> {
    const F: &str = "output_extents";
    const C: &str = "6.5-0021";
    let elements = array(F, C, value)?;
    if let Some(outputs) = outputs.filter(|&n| n != elements.len()) {
        return Err(err(
            F,
            C,
            format!("{} elements for {outputs} output operands", elements.len()),
        ));
    }
    elements
        .iter()
        .map(|el| {
            if el.contains(char::is_whitespace) {
                return Err(err(F, C, format!("whitespace in {el:?}")));
            }
            if el == "-" {
                return Ok(OutputExtents::Undetermined);
            }
            let body = el
                .strip_prefix("extents(")
                .and_then(|b| b.strip_suffix(')'))
                .ok_or_else(|| err(F, C, format!("not `-` or `extents(...)`: {el:?}")))?;
            let exprs: Vec<&str> = if body.is_empty() {
                Vec::new()
            } else {
                split_commas(body)
            };
            if exprs.len() != rank {
                return Err(err(
                    F,
                    C,
                    format!("{} expressions for rank {rank}: {el:?}", exprs.len()),
                ));
            }
            for e in &exprs {
                Expr::parse_in(e, context)
                    .map_err(|p| err(F, C, format!("expression {e:?}: {p:?}")))?;
            }
            Ok(OutputExtents::Axes(
                exprs.into_iter().map(str::to_owned).collect(),
            ))
        })
        .collect()
}

/// Split on commas that sit outside parentheses and brackets (the `ceil_div(a,b)` comma is inside).
fn split_commas(s: &str) -> Vec<&str> {
    let (mut depth, mut start, mut out) = (0i32, 0usize, Vec::new());
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

// ---------------------------------------------------------------------------------------------------------------------------------
// Semantics `lift_residue` (6.4-0012)
// ---------------------------------------------------------------------------------------------------------------------------------

/// One `Residue{<region>; <category>; <ops_version>}` entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResidueEntry {
    /// The node numbers of one maximal connected component of un-lifted nodes, strictly ascending.
    pub region: Vec<u32>,
    /// The residue-bearing category (KISS-CONSUME-6.3-0004).
    pub category: ResidueCategory,
    /// The KISS-Ops revision token the determination was made under: non-empty, free of whitespace and of `,;[]{}`.
    pub ops_version: String,
}

/// Read the Semantics `lift_residue` value: `[]`, or entries `Residue{<region>; <category>; <ops_version>}` separated by `, `, each region
/// a strictly ascending array of canonical decimal 32-bit node numbers, the entries strictly ascending by the first node of their region,
/// no node number twice. A node number is a position in the input vector's own node table; the contract binds no entry to that vector.
///
/// # Errors
/// A [`WireError`] for any value that breaks one of those rules.
pub fn parse_lift_residue(value: &str) -> Result<Vec<ResidueEntry>, WireError> {
    const F: &str = "lift_residue";
    const C: &str = "6.4-0012";
    let mut out: Vec<ResidueEntry> = Vec::new();
    for el in array(F, C, value)? {
        let bad = || {
            err(
                F,
                C,
                format!("not `Residue{{<region>; <category>; <ops_version>}}`: {el:?}"),
            )
        };
        let body = el
            .strip_prefix("Residue{")
            .and_then(|b| b.strip_suffix('}'))
            .ok_or_else(bad)?;
        let parts: Vec<&str> = body.split("; ").collect();
        let [region, category, version] = parts[..] else {
            return Err(bad());
        };
        let nodes = region
            .strip_prefix('[')
            .and_then(|r| r.strip_suffix(']'))
            .filter(|r| !r.is_empty())
            .ok_or_else(|| err(F, C, format!("not a non-empty region: {region:?}")))?;
        let region = nodes
            .split(", ")
            .map(|n| {
                canonical_u64(n)
                    .and_then(|v| u32::try_from(v).ok())
                    .ok_or_else(|| err(F, C, format!("not a canonical 32-bit node number: {n:?}")))
            })
            .collect::<Result<Vec<u32>, _>>()?;
        if region.windows(2).any(|w| w[0] >= w[1]) {
            return Err(err(F, C, format!("region not strictly ascending: {el:?}")));
        }
        let category =
            ResidueCategory::parse(category).map_err(|e| err(F, C, format!("category: {e}")))?;
        if version.is_empty()
            || version
                .chars()
                .any(|c| c.is_whitespace() || ",;[]{}".contains(c))
        {
            return Err(err(F, C, format!("bad ops_version {version:?}")));
        }
        out.push(ResidueEntry {
            region,
            category,
            ops_version: version.to_owned(),
        });
    }
    if out.windows(2).any(|w| w[0].region[0] >= w[1].region[0]) {
        return Err(err(F, C, "entries not strictly ascending by first node"));
    }
    let mut seen = BTreeSet::new();
    for n in out.iter().flat_map(|e| e.region.iter()) {
        if !seen.insert(*n) {
            return Err(err(F, C, format!("node {n} appears twice")));
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------------------------
// Provenance `revision_base` (6.9-0009)
// ---------------------------------------------------------------------------------------------------------------------------------

/// Read a `revision_base` array (contract 6): exactly four elements, in order `kiss_ops_spec_version`, `recipe_grammar_version`,
/// `kiss_ref_semver`, `generator_commit`, each a non-empty string without `,`, `[`, `]`, space or LF. The per-cell Provenance and the bundle
/// envelope carry the one shape.
///
/// # Errors
/// A [`WireError`] for a bare string, a count other than four, or an empty or unspellable element.
pub fn parse_revision_base(value: &str) -> Result<[String; 4], WireError> {
    const F: &str = "revision_base";
    const C: &str = "6.9-0009";
    let inner = value
        .strip_prefix('[')
        .and_then(|v| v.strip_suffix(']'))
        .ok_or_else(|| err(F, C, format!("not an array: {value:?}")))?;
    let parts: Vec<&str> = inner.split(", ").collect();
    let [a, b, c, d] = parts[..] else {
        return Err(err(F, C, format!("{} elements, not four", parts.len())));
    };
    for p in [a, b, c, d] {
        if p.is_empty() || p.chars().any(|ch| ",[] \n".contains(ch)) {
            return Err(err(F, C, format!("bad element {p:?}")));
        }
    }
    Ok([a.to_owned(), b.to_owned(), c.to_owned(), d.to_owned()])
}

// ---------------------------------------------------------------------------------------------------------------------------------
// Guarantees `per_backend_ulp_tiers` entries (6.8-0002, contract 6)
// ---------------------------------------------------------------------------------------------------------------------------------

/// One accuracy-tier entry `<target>{<quantity>[,<quantity>...]}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TierEntry {
    /// The target token.
    pub target: String,
    /// `max_ulp`, a canonical decimal.
    pub max_ulp: Option<u64>,
    /// `max_relative`, a real.
    pub max_relative: Option<Real>,
    /// `max_absolute`, a real.
    pub max_absolute: Option<Real>,
}

/// Read the strict `per_backend_ulp_tiers` array of contract 6: entries `<target>{<q>[,<q>...]}` whose quantities are `max_ulp` (a canonical
/// decimal), `max_relative` and `max_absolute` (each a 6.11-0010 real), in that order and each at most once. An entry with none of the three
/// (`cuda:sm89{}`) is **not a tier** and is declined, as is an empty value or a quantity that is not its pinned form.
///
/// # Errors
/// A [`WireError`] naming the entry.
pub fn parse_tiers(value: &str) -> Result<Vec<TierEntry>, WireError> {
    const F: &str = "per_backend_ulp_tiers";
    const C: &str = "6.8-0002";
    array(F, C, value)?
        .iter()
        .map(|el| {
            let bad = |why: &str| err(F, C, format!("{why}: {el:?}"));
            let body = el
                .strip_suffix('}')
                .ok_or_else(|| bad("not `<target>{...}`"))?;
            let (target, qs) = body
                .split_once('{')
                .ok_or_else(|| bad("not `<target>{...}`"))?;
            if target.is_empty() || target.contains(char::is_whitespace) {
                return Err(bad("bad target"));
            }
            if qs.is_empty() {
                return Err(bad("an entry with no quantity is not a tier"));
            }
            let mut entry = TierEntry {
                target: target.to_owned(),
                max_ulp: None,
                max_relative: None,
                max_absolute: None,
            };
            let mut last = 0u8;
            for q in qs.split(',') {
                let (k, v) = q.split_once('=').ok_or_else(|| bad("not `key=value`"))?;
                let rank = match k {
                    "max_ulp" => 1,
                    "max_relative" => 2,
                    "max_absolute" => 3,
                    _ => return Err(bad("unknown quantity")),
                };
                if rank <= last {
                    return Err(bad("quantities out of order or repeated"));
                }
                last = rank;
                match rank {
                    1 => {
                        entry.max_ulp = Some(
                            canonical_u64(v)
                                .ok_or_else(|| bad("max_ulp not a canonical decimal"))?,
                        )
                    }
                    2 => {
                        entry.max_relative =
                            Some(real(v).ok_or_else(|| bad("max_relative not a real"))?)
                    }
                    _ => {
                        entry.max_absolute =
                            Some(real(v).ok_or_else(|| bad("max_absolute not a real"))?)
                    }
                }
            }
            Ok(entry)
        })
        .collect()
}
