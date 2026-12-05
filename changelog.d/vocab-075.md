kind: **BREAKING**: unpopped-vocab ~0.75 in fireline-synth
---
`fireline-synth` takes `unpopped-vocab` `~0.75` (lock 0.75.0, the newest on crates.io, read 2026-12-05). The `src/` of the published 0.73.1 and 0.75.0 crates is identical (`diff -r`, exit 0), so no code changes. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.73 must move to 0.75 together with it. `fireline-grammar` has no dependencies and changes only by the version stamp. Verified: fmt, clippy `-D warnings`, build, test (359 passed, 0 failed, 0 ignored), doc `-D warnings` and the tilde lint pass; `cargo tree -i unpopped-vocab` shows one copy (0.75.0).

ROADMAP: the crate table now reads 0.18.0, published and tagged `v0.18.0`.
