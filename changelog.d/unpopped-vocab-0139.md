kind: **BREAKING**: `fireline-synth` requires `unpopped-vocab` ~0.139.0
---
`fireline-synth`'s `unpopped-vocab` requirement moves from `~0.131.0` to `~0.139.0`, and `Cargo.lock` follows (0.131.0 to 0.139.0). Its public fields name vocabulary types, so a consumer must repin to 0.139 to keep one copy of the vocabulary (baracuda's `TargetId`/`ArchSku` mismatched against the old pin). Verified: `cargo test --workspace` passes on 0.139.0 with no source changes.
