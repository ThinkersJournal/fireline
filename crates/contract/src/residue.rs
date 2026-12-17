// SPDX-License-Identifier: MIT OR Apache-2.0
//! The **residue-bearing category set** of a `lift_residue` entry (KISS-CONSUME-6.3-0004): exactly the two tokens
//! `unrecognized-but-expressible` and `inexpressible-residue`, spelled byte-exact. `not-a-kernel` and `wrong-op-class` are whole-input
//! typed declines (6.4-0008), never residue tags.
//!
//! **Value type only.** KISS-Contract defines no field line, schema or encoding for `lift_residue` yet, and 6.3-0008's triple (region
//! identifier, category, op-set version) fixes no widths or forms, so nothing here reads or writes a contract document. Draft-tracking:
//! expect rework when the Draft moves.

use core::fmt;

/// A refusal category a `lift_residue` entry may carry (6.3-0004).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResidueCategory {
    /// `unrecognized-but-expressible`: the region is expressible over KISS-Ops but this lifter does not recognize it (6.4-0005).
    UnrecognizedButExpressible,
    /// `inexpressible-residue`: no KISS-Ops decomposition expresses the region (6.4-0006).
    InexpressibleResidue,
}

/// A token that is not one of the two residue-bearing categories. Carries the offending text; never repaired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotAResidueCategory(pub String);

impl fmt::Display for NotAResidueCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "not a residue-bearing category (KISS-CONSUME-6.3-0004): {:?}",
            self.0
        )
    }
}

impl std::error::Error for NotAResidueCategory {}

impl ResidueCategory {
    /// Both categories, in the order 6.3-0004 lists them.
    pub const ALL: [Self; 2] = [Self::UnrecognizedButExpressible, Self::InexpressibleResidue];

    /// The byte-exact token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::UnrecognizedButExpressible => "unrecognized-but-expressible",
            Self::InexpressibleResidue => "inexpressible-residue",
        }
    }

    /// Parse a token, byte-exact: no case folding, trimming or alias.
    ///
    /// # Errors
    /// [`NotAResidueCategory`] for anything but the two tokens, including `not-a-kernel` and `wrong-op-class`.
    pub fn parse(text: &str) -> Result<Self, NotAResidueCategory> {
        Self::ALL
            .into_iter()
            .find(|c| c.as_str() == text)
            .ok_or_else(|| NotAResidueCategory(text.to_owned()))
    }
}
