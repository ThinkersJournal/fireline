kind: **BREAKING**: unpopped-vocab ~0.68 in fireline-synth
---
`fireline-synth` takes `unpopped-vocab` `~0.68`. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.67 must move to 0.68 together with it. Unpopped 0.68 adds `QualOp::Cos`; `fireline-synth` does not use `QualOp`. A PR baracuda waits on.

ROADMAP: the crate table now reads tree 0.15.0 (published 0.14.3) and `unpopped-vocab` ~0.67 as of 2026-12-03 UTC, before this take.
