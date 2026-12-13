# Roadmap

Started 2026-10-28 on CireSnave's ruling (board 295: "Start now. Spin them out immediately."). Order: seam inventory, a one-page extraction
plan with the Fuel, baracuda, Unpopped and KISS lanes, then move the Fuel-to-producer seam crates (fuel-kernel-seam, -types, -announce) first.

## Where each crate stands (2026-12-05 UTC, origin/main cb84b2f plus this take, tree 0.18.0; published versions read from crates.io that day)

One crate per interface (CireSnave board 295, 395). "Diffed" means checked against a KISS corpus vector; every other test is written from the clause text and is ours. Only `kiss_section_vectors.tsv`, `kiss_op_dag_vectors.tsv`, `kiss_op_facts.json`, `kiss_dtype_manifest.json` and `kiss_op_decomposition.json` are vendored under `crates/contract/tests/data`; the announce, `contract_vectors` and `slot_overlap_vectors` cases are copied into test code from the cited KISS commit, not loaded from a vendored file.

| Crate | In tree | On crates.io | What it is | Open |
|---|---|---|---|---|
| `fireline-announce` | 0.18.0 | 0.18.0 | the 56-byte `SeamHello` envelope, role-aware negotiation; the `SAVL`, `CYRQ`, `CRSP`, `CDEC`, `DVRQ`, `DVRS`, `DVDC` frames (6.3, 6.4, 6.6), diffed against `announce_vectors.json` | the frames and device module are published at 0.8.0 (crates.io, read 2026-11-26) |
| `fireline-grammar` | 0.18.0 | 0.18.0 | the region grammar | none known |
| `fireline-synth` | 0.18.0 | 0.18.0 | the JIT-on-request envelope; requires `unpopped-vocab` ~0.128.1 (one copy of the vocabulary; this take; 0.22.0, published and tagged `v0.22.0`, requires ~0.116.8) | each new `unpopped-vocab` minor needs a take here before consumers can repin |
| `fireline-classify` | 0.18.0 | 0.18.0 | the MX element dtypes (CLASSIFY-6.1-0014..-0016), FDX V4 | **the 2026-11-15 hold on classify is lifted for the crate (PM instruction 2026-11-17, "Classify release: publish ONLY fireline-classify", then published 0.5.5 on 2026-11-18, tag `fireline-classify-v0.5.5` on ee5c038; 0.6.0 and 0.7.0 on 2026-11-24, 0.8.0 on 2026-11-26).** **PM ruling 2026-11-26 (via pm-kernels): the 2026-11-17 task lifted the classify hold explicitly; 0.8.0 changes only the dependency line, so the hold does not re-arm and 0.8.0 stands (no yank).** The hold's condition (KISS's quantisation group settled, and the KISS lane tells fireline) is **NOT treated as met: it is OPEN**, and applies to any future change to classify's quantisation surface (6.1-0014..-0016), which waits for the KISS lane's word. **The `fireline` root crate: PM ruled A (via pm-kernels, 2026-11-26): keep.** crates.io has `fireline` 0.0.0 (2026-10-28, the name reservation) and 0.8.0, published by the PM on 2026-11-26 with the workspace. Its "Placeholder" description is replaced in the next release. |

| `fireline-contract` | 0.18.0 | 0.18.0 | the Dispatch expression evaluator and bind-time checks (6.6, 6.12); document framing (6.11); field schemas; Identity, cross-section, typed-value and layout rules (6.3 to 6.9, 6.5); `read_contract`; slot overlap (6.5-0019); diffed against `contract_vectors.json` and `slot_overlap_vectors.json` | see below |
| `fireline-dlpack` | 0.18.0 | not published | FDX, the DLPack extension; cannot retire yet (V3, V8, V9, V12, V13 wait on Fuel's window formula; V5, V6, V18 to V21 have no clause); fixes only | none |
| `fireline-provider` | not started | no | the provider callable and handshake definitions (KISS-Provision, board 395) | held (CireSnave board 398) |

**`fireline-contract` is published** (CireSnave board 442, 2026-11-14). crates.io has contract 0.2.6 and 0.2.9 (2026-11-14), then 0.3.1, 0.4.0, 0.4.2, 0.4.5 and 0.5.0 (2026-11-15), each tagged on its merge commit and created minutes after it (`git tag`; crates.io API, read 2026-11-17); the later versions were released as workspace publishes, so `fireline-announce`, `fireline-grammar` and `fireline-synth` went out at 0.3.1 onward with it. No version is yanked.

**Built, was waiting on KISS:** `in_place` typed (6.5-0009, KISS#813); the ULP-tier consistency rules (6.7-0005, 6.8); the op DAG and cell class against the named op (6.3-0006, 6.4-0002, 6.11-0007) in `read_contract`, with the KISS-Ops op facts and dtype widths passed in (0.5.0, `KissTables`); diffed against KISS's 39 `op_dag_vectors` and, for `op_resolve`, KISS's `op_decomposition.json` outcome vectors.

**Waiting on KISS, not on us:**
- Vectors requested for the rows not built: the cost expressions (6.7-0006, board 449: CireSnave ruled outside-view metrics, options note pending; **status 2026-11-26: not built, no reader or docs work until KISS has rules and vectors.** KISS-Contract #44 (the "untestable as written" finding) is closed, and KISS-Contract #125, "cost should be a small VECTOR of expressions plus a declared/measured provenance", is still OPEN (read 2026-11-26), so the clause is not settled) and (built and merged, fireline#71) the value types of the `op_identity` forms (6.3-0003, 6.3-0004, board 451: all 43 KISS vectors are decided; `check_values` reads KISS#838's `opattrs_field_types.json`, kind, vocabulary, accepted dtypes and the bounds written in each rule's text, with no table kept here). Resolution to the primitive floor (6.4-0005, 6.4-0010) is built (`op_resolve`, KISS#833 vectors). KISS#811 (0.16.0) changed window-op OpAttrs.
- Vectors: kiss accepted five requests (a strided document with V11, the five-field Dispatch, `output_layouts` and `human_annotation` present, `in_place` aliasing, one decline per field schema); where they do not exist yet those cases are ours.

**Fuel's wave 2 (2026-11-11):** the contract, then the provider, first proof CPU `gemm`, then Vulkan, then AOCL.
