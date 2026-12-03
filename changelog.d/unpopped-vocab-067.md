kind: **BREAKING**: unpopped-vocab ~0.67 in fireline-synth
---
`fireline-synth` takes `unpopped-vocab` `~0.67` (0.67.0, the newest on crates.io, read 2026-12-02). `unpopped-vocab`'s `src/` is identical in the published 0.66.0 and 0.67.0 crates (`diff -r`, no output), so no code changes. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.66 must move to 0.67 together with it. Unpopped 0.67.0 adds `Stmt::LaunchGrid` and `max_depth`; `fireline-synth` has no `Stmt` and generates no target code (it uses only `ArchSku`, `ElementKind`, `OperandDesc` and `TargetId` from the vocabulary), so it has nothing to decline. Verified: fmt, clippy `-D warnings`, doc, `cargo test` and the tilde lint pass; `cargo tree -i unpopped-vocab` shows one copy (0.67.0). A PR baracuda waits on.

Also: the ROADMAP crate table was brought to 0.14.3.
