kind: **BREAKING**: `unpopped-vocab` ~0.143.7 in `fireline-synth`
---
`fireline-synth` now depends on `unpopped-vocab` `~0.143.7` (was `~0.139.0`), so its public fields name 0.143 vocabulary types and a consumer on `unpopped` 0.143 builds one copy of the crate. `fireline-grammar` has no vocab dependency and is unchanged. Verified at 0.143.7 from crates.io: `cargo check`, `cargo test --workspace` and `cargo clippy --workspace --all-targets -D warnings` all pass with no source changes; no 0.143 form needed a spelling decline.
