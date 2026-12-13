kind: **BREAKING**: `fireline-synth` requires `unpopped-vocab` ~0.128.1
---
`fireline-synth` now depends on `unpopped-vocab` `~0.128.1` (was `~0.116.8`), the newest published (crates.io, read 2026-12-13). Its public fields name vocabulary types, so a consumer must repin to the same 0.128 copy. The lockfile also takes the newest compatible releases of the other dependencies.

Internal records are no longer kept in this repository; documentation wording is updated to match.
