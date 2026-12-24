// SPDX-License-Identifier: MIT OR Apache-2.0
//! The wire fields of contract versions 6 and 7 (KISS-CONTRACT-6.8-0015, 6.5-0021, 6.4-0012, 6.9-0009, 6.8-0002), each written from the clause
//! text: the accepted spelling, and every fault the clause names. The one value KISS's own corpus carries per field is diffed in
//! `golden_v7.rs` and `kiss_section_vectors.rs`.

use fireline_contract::Context;
use fireline_contract::dtypes::DtypeTable;
use fireline_contract::residue::ResidueCategory;
use fireline_contract::wire::{
    OutputExtents, Real, parse_accumulation_k, parse_lift_residue, parse_output_extents,
    parse_revision_base, parse_tiers,
};

fn dtypes() -> DtypeTable {
    DtypeTable::from_json(include_str!("data/kiss_dtype_manifest.json")).expect("vendored manifest")
}

#[test]
fn test_contract_accumulation_k_field() {
    let d = dtypes();
    let ok = parse_accumulation_k(
        "[f16/f32{k=f32:3f800000}, f32/f32{k=f64:3ff0000000000000}]",
        &d,
    )
    .expect("ascending, finite and positive");
    assert_eq!(ok.len(), 2);
    assert_eq!(ok[0].k, Real::F32(0x3f80_0000));
    for bad in [
        "[]",                                                 // a present field names a cell
        "f32/f32{k=f32:3f800000}",                            // not an array
        "[f32/f32{k=f32:00000000}]",                          // zero
        "[f32/f32{k=f32:bf800000}]",                          // negative
        "[f32/f32{k=f32:7f800000}]",                          // infinite
        "[f32/f32{k=f32:7fc00000}]",                          // NaN
        "[f32/f32{k=1.0}]",                                   // a decimal-spelled real
        "[f32/f32{k=f32:3F800000}]",                          // uppercase hex
        "[nope/f32{k=f32:3f800000}]",                         // unknown dtype
        "[f32/f32{k=f32:3f800000}, f32/f32{k=f32:3f800000}]", // duplicate
        "[f32/f32{k=f32:3f800000}, f16/f32{k=f32:3f800000}]", // out of order
        "[f32/f32 {k=f32:3f800000}]",                         // whitespace
        "[f32{k=f32:3f800000}]",                              // no accumulator
    ] {
        assert!(parse_accumulation_k(bad, &d).is_err(), "{bad}");
    }
}

#[test]
fn test_contract_output_extents_field() {
    let ctx = Context::new().with_rank(2);
    let got = parse_output_extents("[extents(n,4), -]", Some(2), 2, &ctx).expect("one per output");
    assert_eq!(
        got,
        vec![
            OutputExtents::Axes(vec!["n".to_owned(), "4".to_owned()]),
            OutputExtents::Undetermined
        ]
    );
    assert!(parse_output_extents("[ceil_extents]", None, 2, &ctx).is_err());
    for (bad, outputs) in [
        ("[extents(n,4)]", 2),           // too few elements: never padded
        ("[extents(n,4), -, -]", 2),     // too many: never truncated
        ("[extents(n)]", 1),             // arity differs from rank
        ("[extents(n,4,2)]", 1),         // arity differs from rank
        ("[extents(n, 4)]", 1),          // whitespace
        ("[extents(n+ 1,4)]", 1),        // whitespace inside an expression
        ("[extents(n+,4)]", 1),          // not the grammar
        ("[extents(007,4)]", 1),         // a literal that is not canonical decimal
        ("[extents(extents0[5],4)]", 1), // subscript past the rank
        ("[ extents(n,4)]", 1),
        ("extents(n,4)", 1), // not an array
    ] {
        assert!(
            parse_output_extents(bad, Some(outputs), 2, &ctx).is_err(),
            "{bad}"
        );
    }
    // A comma inside `ceil_div(a,b)` is the function's own, not an axis separator.
    assert!(parse_output_extents("[extents(ceil_div(n,4),4)]", Some(1), 2, &ctx).is_ok());
}

#[test]
fn test_contract_lift_residue_field() {
    assert_eq!(parse_lift_residue("[]"), Ok(Vec::new()));
    let v = "[Residue{[1, 2]; unrecognized-but-expressible; r0}, Residue{[5]; inexpressible-residue; r7}]";
    let got = parse_lift_residue(v).expect("ascending");
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].region, vec![1, 2]);
    assert_eq!(got[1].category, ResidueCategory::InexpressibleResidue);
    for bad in [
        "Residue{[1]; inexpressible-residue; r0}",  // not an array
        "[Residue{[]; inexpressible-residue; r0}]", // empty region
        "[Residue{[2, 1]; inexpressible-residue; r0}]", // region not ascending
        "[Residue{[1, 1]; inexpressible-residue; r0}]", // repeated node
        "[Residue{[01]; inexpressible-residue; r0}]", // not canonical decimal
        "[Residue{[4294967296]; inexpressible-residue; r0}]", // past 32 bits
        "[Residue{[1]; not-a-kernel; r0}]",         // not a residue category
        "[Residue{[1]; inexpressible-residue; }]",  // empty ops_version
        "[Residue{[1]; inexpressible-residue; r 0}]", // whitespace in version
        "[Residue{[1]; inexpressible-residue; r,0}]", // forbidden byte
        "[Residue{[3]; inexpressible-residue; r0}, Residue{[1]; inexpressible-residue; r0}]", // entries out of order
        "[Residue{[1, 2]; inexpressible-residue; r0}, Residue{[2, 3]; inexpressible-residue; r0}]", // a node twice
        "[Residue{[1]; inexpressible-residue}]", // two fields
        "[Residue{[1]; inexpressible-residue; r0},Residue{[2]; inexpressible-residue; r0}]", // `,` without the space
    ] {
        assert!(parse_lift_residue(bad).is_err(), "{bad}");
    }
}

#[test]
fn test_contract_revision_base_array() {
    assert_eq!(
        parse_revision_base("[r0, r0, r0, r0]"),
        Ok(["r0", "r0", "r0", "r0"].map(str::to_owned))
    );
    for bad in [
        "r0",
        "[r0, r0, r0]",
        "[r0, r0, r0, r0, r0]",
        "[r0, , r0, r0]",
        "[r0, r 0, r0, r0]",
        "[r0,r0,r0,r0]",
    ] {
        assert!(parse_revision_base(bad).is_err(), "{bad}");
    }
}

#[test]
fn test_contract_tier_entry_needs_a_quantity_in_pinned_form() {
    let ok = parse_tiers("[cuda:sm89{max_ulp=2,max_relative=f32:3f800000}, cpu:x86{max_absolute=f64:3ff0000000000000}]").expect("pinned");
    assert_eq!(ok[0].max_ulp, Some(2));
    assert!(ok[1].max_absolute.is_some());
    assert_eq!(parse_tiers("[]"), Ok(Vec::new()));
    for bad in [
        "[cuda:sm89{}]", // no quantity is not a tier
        "[cuda:sm89{max_ulp=abc}]",
        "[cuda:sm89{max_ulp=007}]",
        "[cuda:sm89{max_relative=0.5}]", // a decimal-spelled real
        "[cuda:sm89{max_relative=f32:3f800000,max_ulp=1}]", // out of order
        "[cuda:sm89{max_ulp=1,max_ulp=2}]", // twice
        "[cuda:sm89{max_what=1}]",
        "[{max_ulp=1}]",
        "cuda:sm89{max_ulp=1}",
    ] {
        assert!(parse_tiers(bad).is_err(), "{bad}");
    }
}
