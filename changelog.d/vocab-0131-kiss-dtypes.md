kind: **BREAKING**: `fireline-synth` requires `unpopped-vocab` ~0.131.0; KISS corpus re-vendored
---
`fireline-synth` now requires `unpopped-vocab` ~0.131.0 (was ~0.128.1). Its public fields name the vocabulary's types, so consumers must repin to the same minor. No source change was needed; `cargo test --workspace` and clippy with `-D warnings` pass.

Re-vendored `kiss_dtype_manifest.json` (34 -> 38 rows: `f8e4m3b15` (reserved), `f8ue5m3`, `i2`, `u2`) and `kiss_opattrs_field_types.json` from KISS `conformance/corpus` at origin/main a27d5b3. Test data only: `fireline-contract` reads dtype tables from the caller, so no library code changed. `op_facts`, `op_decomposition` and `op_identity_vectors` are byte-identical (LF-normalised). The test that pinned 34 rows now pins 38 and asserts the four new widths; `cargo test -p fireline-contract` passes.

Also vendored `bind_vectors.json` (11 cases, KISS-CONFORM-6.7-0006, same ref) and run it through `Expr::bind`. Tests only.
