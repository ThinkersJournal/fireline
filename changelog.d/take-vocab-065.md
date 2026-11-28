kind: unpopped-vocab ~0.65 in fireline-synth
---
`fireline-synth` takes `unpopped-vocab` `~0.65` (0.65.1, the newest on crates.io, read 2026-11-28). Unpopped 0.65.0's breaking change is `cfamily::unary_f32`/`_f64` only, which FireLine does not use, so this is a bump only. Verified: `cargo check --workspace` and `cargo test --workspace` pass; `cargo tree -d` shows `unpopped-vocab` once (v0.65.1). A PR baracuda, fuel and vulkane wait on.
