// SPDX-License-Identifier: MIT OR Apache-2.0
//! KISS's `bind_vectors.json` (kiss origin/main a27d5b3, KISS-CONFORM-6.7-0006), vendored as `tests/data/kiss_bind_vectors.json`, run
//! through the public evaluator. A unit test so that it can use the crate's private JSON reader. Draft-tracking: re-copy when kiss moves.

use crate::json::{self, Value};
use crate::{Environment, Expr, ParseError};

const DATA: &str = include_str!("../tests/data/kiss_bind_vectors.json");

fn int(v: &Value) -> i64 {
    match v {
        Value::Num(s) => s.parse().expect("an i64"),
        _ => panic!("not a number"),
    }
}

fn ints(v: &Value) -> Vec<i64> {
    v.as_arr().expect("an array").iter().map(int).collect()
}

/// The bound symbols of one case; a `null` scalar is a symbol the launch does not assign. A key this function does not know panics, so
/// that a new one in kiss is not silently left unbound.
fn bound(v: &Value) -> Environment {
    let Value::Obj(entries) = v else {
        panic!("environment is not an object")
    };
    let mut out = Environment::new();
    for (key, value) in entries {
        match (key.as_str(), value) {
            (_, Value::Null) => {}
            ("rank" | "n" | "ws_bytes", _) => {
                out.set_scalar(key, int(value));
            }
            ("extents" | "strides" | "idx_extents", _) => {
                for (i, a) in value.as_arr().expect("an array").iter().enumerate() {
                    out.set_array(&format!("{key}{i}"), &ints(a));
                }
            }
            ("off" | "param", _) => {
                for (i, x) in ints(value).into_iter().enumerate() {
                    out.set_scalar(&format!("{key}{i}"), x);
                }
            }
            _ => panic!("unknown environment key `{key}`"),
        }
    }
    out
}

#[test]
fn kiss_bind_vectors() {
    let doc = json::parse(DATA).expect("vendored JSON");
    let cases = doc.get("cases").and_then(Value::as_arr).expect("cases");
    assert_eq!(cases.len(), 11);
    for case in cases {
        let text = |k: &str| case.get(k).and_then(Value::as_str).expect("a string");
        let name = text("name");
        let launch = case.get("environment").expect("environment");
        let rank = usize::try_from(int(launch.get("rank").expect("rank"))).expect("a rank");
        let parsed = Expr::parse_with_rank(text("expr"), rank);
        // CireSnave 2026-12-17 (board 677, KISS#886 a): a constant that overflows is a build-time fault. The vendored vector
        // `min_over_minus_one` (a symbol-free `i64::MIN / -1`) still says `affine_overflow` until KISS edits it; this is the one
        // expected divergence, pinned so that a second one cannot hide.
        if name == "min_over_minus_one" {
            assert_eq!(parsed, Err(ParseError::ConstantOverflow), "{name}");
            continue;
        }
        let got = parsed.expect(name).bind(&bound(launch), None);
        match text("expect") {
            "ok" => assert_eq!(got, Ok(int(case.get("value").expect("value"))), "{name}"),
            code => assert_eq!(got.map_err(|e| e.code()), Err(code), "{name}"),
        }
    }
}
