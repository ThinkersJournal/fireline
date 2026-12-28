kind: **BREAKING** fireline-synth now takes unpopped-vocab ~0.168.1
---
fireline-synth depends on unpopped-vocab 0.168.1 (was 0.166.9), so the request types its Synthesizer trait exposes come from that release. Consumers must move their other unpopped-vocab users to 0.168 in the same step.
