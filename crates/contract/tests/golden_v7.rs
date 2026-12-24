// SPDX-License-Identifier: MIT OR Apache-2.0
//! The v7 golden document of KISS `conformance/corpus/contract_vectors.json` (KISS main 3056886, 0.40.0): framed, parsed at contract_version 7,
//! consistent, and read whole. The hex is the corpus' `bytes_hex` (1363 bytes).

use fireline_contract::consistency::check_consistency;
use fireline_contract::document::{
    LATEST_CONTRACT_VERSION, SUPPORTED_CONTRACT_VERSIONS, parse_document,
};
use fireline_contract::fields::parse_contract;
use fireline_contract::kiss_tables::KissTables;

fn golden() -> Vec<u8> {
    let hex: String = include_str!("data/kiss_golden_v7.hex")
        .split_whitespace()
        .collect();
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
        .collect()
}

#[test]
fn the_v7_golden_document_is_the_corpus_length_and_version() {
    assert_eq!(golden().len(), 1363);
    assert_eq!(LATEST_CONTRACT_VERSION, 7);
    assert_eq!(SUPPORTED_CONTRACT_VERSIONS.iter().min(), Some(&4));
}

#[test]
fn the_v7_golden_document_is_read_whole() {
    let bytes = golden();
    let doc = parse_document(&bytes, &[7]).expect("framed at v7");
    let c = parse_contract(&doc).expect("v7 fields");
    assert_eq!(c.contract_version, 7);
    assert_eq!(check_consistency(&c), Ok(()));
    KissTables::from_json(
        include_str!("data/kiss_op_facts.json"),
        include_str!("data/kiss_dtype_manifest.json"),
    )
    .expect("vendored tables")
    .read_contract(&bytes, &[7])
    .expect("every layer");
}

#[test]
fn a_reader_that_does_not_support_7_declines_it() {
    assert!(parse_document(&golden(), &[4, 5, 6]).is_err());
}
