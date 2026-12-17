// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS-CONSUME-6.3-0004: the residue-bearing category set of a `lift_residue` entry is exactly the two tokens
//! `unrecognized-but-expressible` and `inexpressible-residue`, spelled byte-exact; `not-a-kernel` and `wrong-op-class` are whole-input
//! typed declines and never residue tags. Written from the clause text (KISS origin/main spec/consume.md). Value type only: KISS-Contract
//! defines no field line or encoding for `lift_residue` yet, so nothing here is on the wire (6.3-0008 is held on that).
//! Draft-tracking: expect rework when the Draft moves.

use fireline_contract::residue::ResidueCategory;

#[test]
fn the_two_residue_tokens_parse_and_spell_byte_exact() {
    for (text, want) in [
        (
            "unrecognized-but-expressible",
            ResidueCategory::UnrecognizedButExpressible,
        ),
        (
            "inexpressible-residue",
            ResidueCategory::InexpressibleResidue,
        ),
    ] {
        assert_eq!(ResidueCategory::parse(text), Ok(want));
        assert_eq!(want.as_str(), text);
    }
}

#[test]
fn the_whole_input_declines_are_never_residue_tags() {
    for text in ["not-a-kernel", "wrong-op-class"] {
        assert!(
            ResidueCategory::parse(text).is_err(),
            "{text} must not be a residue tag"
        );
    }
}

#[test]
fn near_misses_are_declined_not_repaired() {
    for text in [
        "",
        "Unrecognized-but-expressible",
        "INEXPRESSIBLE-RESIDUE",
        "inexpressible_residue",
        " inexpressible-residue",
        "inexpressible-residue ",
        "inexpressible-residue\n",
        "unrecognized-but-expressible,inexpressible-residue",
        "none",
    ] {
        assert!(
            ResidueCategory::parse(text).is_err(),
            "{text:?} must decline"
        );
    }
}

#[test]
fn the_set_is_exactly_two_tokens() {
    assert_eq!(ResidueCategory::ALL.len(), 2);
    for c in ResidueCategory::ALL {
        assert_eq!(ResidueCategory::parse(c.as_str()), Ok(c));
    }
}
