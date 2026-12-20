kind: **BREAKING**: `fireline-synth` takes `unpopped-vocab` 0.152
---
`fireline-synth` now depends on `unpopped-vocab` `~0.152.1`. Its public fields name that crate's types, so a consumer moves to 0.152 with it. Tests: `cargo test -p fireline-synth --locked`, clippy `-D warnings`, fmt.
