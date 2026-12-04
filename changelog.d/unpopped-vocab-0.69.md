kind: **BREAKING**: unpopped-vocab ~0.69 in fireline-synth
---
`fireline-synth` takes `unpopped-vocab` `~0.69` (lock 0.69.1, the newest on crates.io, read 2026-12-04). The `src/` of the published 0.68.1 and 0.69.1 crates is identical (`diff -r`, exit 0), so no code changes. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.68 must move to 0.69 together with it. Verified: fmt, clippy `-D warnings`, build, test (359 passed, 0 failed, 0 ignored), doc `-D warnings` and the tilde lint pass; `cargo tree -i unpopped-vocab` shows one copy (0.69.1).

ROADMAP: the crate table now reads 0.16.0, published and tagged `v0.16.0`.
