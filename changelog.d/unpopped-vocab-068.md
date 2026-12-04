kind: **BREAKING**: unpopped-vocab ~0.68 in fireline-synth
---
`fireline-synth` takes `unpopped-vocab` `~0.68`. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.67 must move to 0.68 together with it. Unpopped 0.68 adds `QualOp::Cos`; `fireline-synth` does not use `QualOp`. The lock is at 0.68.1. Verified: fmt, clippy `-D warnings`, build, test (359 passed, 0 failed, 0 ignored), doc `-D warnings` and the tilde lint pass; `cargo tree` shows one copy; a search for `QualOp` in `crates` finds nothing, while the same search for `OperandDesc` finds uses. A PR baracuda waits on.

ROADMAP: the crate table now reads tree 0.15.0 (published 0.14.3) and `unpopped-vocab` ~0.67 as of 2026-12-03 UTC, before this take.
