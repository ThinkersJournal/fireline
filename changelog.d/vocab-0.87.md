kind: **BREAKING**: unpopped-vocab ~0.87 in fireline-synth
---
`fireline-synth` takes `unpopped-vocab` `~0.87` (lock 0.87.0, the newest on crates.io, read 2026-12-10). The `src/` of the published 0.75.0 and 0.87.0 crates is identical (`diff -r`, exit 0), so no code changes. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.75 must move to 0.87 together with it. Verified: fmt, clippy `-D warnings`, build, test (359 passed, 0 failed, 0 ignored), doc `-D warnings` and the tilde lint pass; `cargo tree -i unpopped-vocab` shows one copy (0.87.0).

ROADMAP: the crate table's `fireline-synth` row names this take, and the owed patent-sweep row is marked scheduled, ranked low.
