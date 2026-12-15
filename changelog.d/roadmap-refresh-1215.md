kind: docs: ROADMAP header and versions refreshed; vendored KISS corpus re-checked
---
`ROADMAP.md`'s crate table now reads tree 0.25.0 at origin/main 26cd7b5 and crates.io 0.24.0 (dlpack unpublished). The vendored `kiss_op_facts.json`, `kiss_op_decomposition.json` and `kiss_op_identity_vectors.json` were re-diffed (line endings normalised) against KISS origin/main fe8cfed `conformance/corpus/` and are identical; a control diff of two different corpus files reported a difference.
