kind: **BREAKING**: `fireline-synth` requires `unpopped-vocab` ~0.112
---
`fireline-synth` now depends on `unpopped-vocab` `~0.112` (was `~0.87`), the newest published (crates.io, read 2026-12-11). Its public fields name vocabulary types, so a consumer must repin to the same 0.112 copy. No source change was needed: `cargo check -p fireline-synth --all-targets` and the synth tests pass.
