kind: KISS corpus re-vendored (38 dtype tokens, bind vectors)
---
Re-vendored `kiss_dtype_manifest.json` (34 -> 38 rows: `f8e4m3b15` (reserved), `f8ue5m3`, `i2`, `u2`) and `kiss_opattrs_field_types.json` from KISS `conformance/corpus` at origin/main a27d5b3. Test data only: `fireline-contract` reads dtype tables from the caller, so no library code changed. `op_facts`, `op_decomposition` and `op_identity_vectors` are byte-identical (LF-normalised). The test that pinned 34 rows now pins 38 and asserts the four new widths; `cargo test -p fireline-contract` passes.

Also vendored `bind_vectors.json` (11 cases, KISS-CONFORM-6.7-0006, same ref) and run it through `Expr::bind`. Tests only.
