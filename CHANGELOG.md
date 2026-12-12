# Changelog

## [0.22.0] — **BREAKING**: `fireline-synth` requires `unpopped-vocab` ~0.116.8

`fireline-synth` now depends on `unpopped-vocab` `~0.116.8` (was `~0.112`), the newest published (crates.io, read 2026-12-12). Its public fields name vocabulary types, so a consumer must repin to the same 0.116 copy.

## [0.21.0] — **BREAKING**: `fireline-synth` requires `unpopped-vocab` ~0.112

`fireline-synth` now depends on `unpopped-vocab` `~0.112` (was `~0.87`), the newest published (crates.io, read 2026-12-11). Its public fields name vocabulary types, so a consumer must repin to the same 0.112 copy. No source change was needed: `cargo check -p fireline-synth --all-targets` and the synth tests pass.

## [0.20.0] — **BREAKING**: unpopped-vocab ~0.87 in fireline-synth

`fireline-synth` takes `unpopped-vocab` `~0.87` (lock 0.87.0, the newest on crates.io, read 2026-12-10). The `src/` of the published 0.75.0 and 0.87.0 crates is identical (`diff -r`, exit 0), so no code changes. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.75 must move to 0.87 together with it. Verified: fmt, clippy `-D warnings`, build, test (359 passed, 0 failed, 0 ignored), doc `-D warnings` and the tilde lint pass; `cargo tree -i unpopped-vocab` shows one copy (0.87.0).

ROADMAP: the crate table's `fireline-synth` row names this take, and the owed patent-sweep row is marked scheduled, ranked low.

## [0.19.0] — **BREAKING**: unpopped-vocab ~0.75 in fireline-synth

`fireline-synth` takes `unpopped-vocab` `~0.75` (lock 0.75.0, the newest on crates.io, read 2026-12-05). The `src/` of the published 0.73.1 and 0.75.0 crates is identical (`diff -r`, exit 0), so no code changes. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.73 must move to 0.75 together with it. `fireline-grammar` has no dependencies and changes only by the version stamp. Verified: fmt, clippy `-D warnings`, build, test (359 passed, 0 failed, 0 ignored), doc `-D warnings` and the tilde lint pass; `cargo tree -i unpopped-vocab` shows one copy (0.75.0).

ROADMAP: the crate table now reads 0.18.0, published and tagged `v0.18.0`.

## [0.18.0] — **BREAKING**: unpopped-vocab ~0.73 in fireline-synth

`fireline-synth` takes `unpopped-vocab` `~0.73` (lock 0.73.1, the newest on crates.io, read 2026-12-05). The `src/` of the published 0.69.1 and 0.73.1 crates is identical (`diff -r`, exit 0), so no code changes. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.69 must move to 0.73 together with it. Verified: fmt, clippy `-D warnings`, build, test (359 passed, 0 failed, 0 ignored), doc `-D warnings` and the tilde lint pass; `cargo tree -i unpopped-vocab` shows one copy (0.73.1).

ROADMAP: the crate table now reads 0.17.0, published and tagged `v0.17.0`.

## [0.17.0] — **BREAKING**: unpopped-vocab ~0.69 in fireline-synth

`fireline-synth` takes `unpopped-vocab` `~0.69` (lock 0.69.1, the newest on crates.io, read 2026-12-04). The `src/` of the published 0.68.1 and 0.69.1 crates is identical (`diff -r`, exit 0), so no code changes. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.68 must move to 0.69 together with it. Verified: fmt, clippy `-D warnings`, build, test (359 passed, 0 failed, 0 ignored), doc `-D warnings` and the tilde lint pass; `cargo tree -i unpopped-vocab` shows one copy (0.69.1).

ROADMAP: the crate table now reads 0.16.0, published and tagged `v0.16.0`.

## [0.16.0] — **BREAKING**: unpopped-vocab ~0.68 in fireline-synth

`fireline-synth` takes `unpopped-vocab` `~0.68`. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.67 must move to 0.68 together with it. Unpopped 0.68 adds `QualOp::Cos`; `fireline-synth` does not use `QualOp`. The lock is at 0.68.1. Verified: fmt, clippy `-D warnings`, build, test (359 passed, 0 failed, 0 ignored), doc `-D warnings` and the tilde lint pass; `cargo tree` shows one copy; a search for `QualOp` in `crates` finds nothing, while the same search for `OperandDesc` finds uses. A PR baracuda waits on.

ROADMAP: the crate table now reads tree 0.15.0 (published 0.14.3) and `unpopped-vocab` ~0.67 as of 2026-12-03 UTC, before this take.

## [0.15.0] — **BREAKING**: unpopped-vocab ~0.67 in fireline-synth

`fireline-synth` takes `unpopped-vocab` `~0.67` (0.67.0, the newest on crates.io, read 2026-12-02). `unpopped-vocab`'s `src/` is identical in the published 0.66.0 and 0.67.0 crates (`diff -r`, no output), so no code changes. **Breaking:** `fireline-synth` public fields name the vocabulary's types (`OperandDesc`, `ArchSku`, `TargetId`), so a consumer still on `unpopped-vocab` 0.66 must move to 0.67 together with it. Unpopped 0.67.0 adds `Stmt::LaunchGrid` and `max_depth`; `fireline-synth` has no `Stmt` and generates no target code (it uses only `ArchSku`, `ElementKind`, `OperandDesc` and `TargetId` from the vocabulary), so it has nothing to decline. Verified: fmt, clippy `-D warnings`, doc, `cargo test` and the tilde lint pass; `cargo tree -i unpopped-vocab` shows one copy (0.67.0). A PR baracuda waits on.

Also: the ROADMAP crate table was brought to 0.14.3.

## [0.14.3] — unpopped-vocab ~0.66 in fireline-synth

`fireline-synth` takes `unpopped-vocab` `~0.66` (0.66.0, the newest on crates.io, read 2026-11-28). Unpopped 0.66.0's breaking items are `Stmt::ScheduleHint`, the 22 new `UnaryOp`/`BinaryOp` libm members and `cfamily::binary_f32`/`_f64` returning `Result`; FireLine uses only `ArchSku`, `ElementKind`, `OperandDesc` and `TargetId` from the vocabulary (no `Stmt`, `UnaryOp`, `BinaryOp` or `cfamily`: 0 hits for `ScheduleHint|libm|binary_f32` in `crates/`; the same query on `unpopped_vocab` finds its 4 use sites), and none of those four types changes, so this is a bump only. Verified: `cargo check --workspace` and `cargo test --workspace` pass; `cargo tree -d` shows `unpopped-vocab` once (v0.66.0; the only duplicate is `syn`, unrelated). A PR baracuda and fuel wait on.

## [0.14.2] — unpopped-vocab ~0.65 in fireline-synth

`fireline-synth` takes `unpopped-vocab` `~0.65` (0.65.1, the newest on crates.io, read 2026-11-28). Unpopped 0.65.0's breaking change is `cfamily::unary_f32`/`_f64` only, which FireLine does not use, so this is a bump only. Verified: `cargo check --workspace` and `cargo test --workspace` pass; `cargo tree -d` shows `unpopped-vocab` once (v0.65.1). A PR baracuda, fuel and vulkane wait on.

## [0.14.1] — deps: unpopped-vocab ~0.64 in fireline-synth

`fireline-synth` takes `unpopped-vocab ~0.64` (0.64.0 is published, read on crates.io 2026-11-28; the lock moves 0.63.3 -> 0.64.0). Not Breaking: `crates/unpopped-vocab/src` is byte-identical between the v0.63.3 and v0.64.0 tags of Unpopped (git diff: 0 bytes; the 0.64.0 breaking change is `Stmt::Assume` in the `unpopped` crate, which fireline does not use). check and test green, one copy of unpopped-vocab in the tree (the lane). Number allocated by pm-assist.

## [0.14.0] — **BREAKING**: unpopped-vocab ~0.63 in fireline-synth

`fireline-synth` now takes `unpopped-vocab ~0.63` (0.63.3 is published; 0.63.0-0.63.3 are breaking: `Numerics` gains a spelling field, so a struct literal without `..Numerics::default()` stops compiling). FireLine builds no `Numerics` literal (`git grep Numerics` over `*.rs` at origin/main finds none; the same grep style finds `unpopped` in 3 files). Verified with `cargo check` and `cargo test`.

## [0.13.1] — docs: ROADMAP crate table brought to 0.13.0

The ROADMAP crate table read 0.8.0 and `unpopped-vocab` ~0.57.0; it now reads 0.13.0 and ~0.62 (crates.io 0.13.0 read 2026-11-27 for announce, grammar, synth, classify, contract and the root crate). The `op_identity` value types row said "built, pending PR"; it merged as fireline#71. No code change.

## [0.13.0] — **BREAKING**: `unpopped-vocab` `~0.61` to `~0.62` in `fireline-synth`

`fireline-synth`'s public API names `unpopped-vocab` types (`OperandDesc`, `ArchSku`, `TargetId` in `Synthesizer`'s request), so taking the breaking 0.62 line is breaking for fireline's consumers: those on `unpopped-vocab` 0.61 move to 0.62 (one copy of the crate per build). Unpopped 0.62.0 added `Stmt::TileLoad`, `TileMma`, `TileFill`, `TileStore` (`Stmt` is exhaustive) and `MemorySpace::Tile`; fireline matches neither type, so nothing in this workspace needed a Tile arm. Verified: `cargo check --workspace --all-targets` and `cargo test --workspace` pass.

## [0.12.1] — stamp-version moves MAJOR.MINOR path-dependency requirements

`tools/stamp-version.py` now also moves path-dependency requirements that name only MAJOR.MINOR (`version = "~0.12"`), keeping the operator, when the new version changes MAJOR.MINOR. Before, only requirements equal to the full old version were stamped, so a minor bump left `fireline-synth`'s `fireline-grammar` requirement behind and the gate had to hand-fix it (as for #80 and #83). Verified: a unit check on path, reversed-order and non-path lines (non-path untouched; a patch bump is a no-op) and a `--dry-run` 0.12.0 -> 0.13.0 on this tree.

## [0.12.0] — **BREAKING**: `unpopped-vocab` ~0.60 to ~0.61 in fireline-synth

`fireline-synth` now depends on `unpopped-vocab` `~0.61` (resolved 0.61.0, tag v0.61.0), so the vocabulary types in its public API (`OperandDesc`, `ArchSku`, `TargetId`, `crates/synth/src/lib.rs` lines 46-70) change with it and a consumer's tree holds one copy: a consumer on unpopped-vocab 0.60 gets different types. Unpopped 0.61.0 adds `UnaryOp::Popc`, `Clz` and `Brev`. No FireLine source change was needed: `git grep UnaryOp -- crates` finds 0 hits (control: `git grep unpopped-vocab -- crates` finds the synth dependency and a doc comment), so there is no exhaustive match to extend. Verified: `cargo test --workspace` exits 0. A PR others wait on (baracuda, fuel).

## [0.11.0] — **BREAKING**: `unpopped-vocab` ~0.59 to ~0.60 in fireline-synth

`fireline-synth` now depends on `unpopped-vocab` `~0.60.1` (resolved 0.60.1, published 2026-11-26, tag v0.60.1), so the vocabulary types in its public API (`JitRequest` carries `OperandDesc`/`ElementKind`) change with it and a consumer's tree holds one copy: baracuda's cuda-seam failed with type-identity errors against fireline-synth 0.10.1 (`~0.59.1`) while unpopped 0.60.1 is published. Unpopped 0.60.0 adds seven `ElementKind` variants and `KernelError::DtypeNotComputed`. No FireLine source change was needed: `git grep ElementKind -- crates` finds only `ElementKind::F32` constructions (no exhaustive match), and `fireline-contract` reads dtype widths from the vendored KISS manifest, where `op_dag.rs` already asserts `len() == 34` and the seven new widths. `fireline-synth` is the only crate pinning `unpopped` (`git grep unpopped -- '*Cargo.toml'` finds `crates/synth/Cargo.toml`; the same grep finds that line before the edit). Verified: `cargo test --workspace` passes, 0 failed. A PR others wait on (6.33(1)).

## [0.10.1] — KISS 0.24.0 corpus re-vendored (34 dtype tokens)

Re-vendored `kiss_dtype_manifest.json` (27 -> 34 rows: f128 i128 u128 i256 u256 f8e3m4 f8ue4m3) and `kiss_opattrs_field_types.json` from KISS `conformance/corpus` at origin/main e628c96 (spec text a9ad8cf; unpublished). `op_facts`, `op_decomposition` and `op_identity_vectors` are byte-identical (LF-normalised) and untouched. No fireline source carries a closed dtype list: `fireline-contract` reads widths from the manifest, so it needed no code change; the one test that pinned `len() == 27` now pins 34 and asserts the seven new widths. `cargo test --workspace` passes (47 result lines ok, 0 failed).

Doc-only: `fireline-classify`'s `MxElement::from_token` comment now counts "the other 31 of the 34" manifest tokens (was 24 of 27); no code or quantisation behaviour changed (KISS lane OK'd, 2026-11-26).

## [0.10.0] — deps: unpopped-vocab ~0.58 to ~0.59 in fireline-synth

`fireline-synth` now pins `unpopped-vocab = "~0.59.1"` (resolved 0.59.1, published; tag v0.59.1) so a consumer's build holds one copy of the vocabulary crate: with the old ~0.58 pin, baracuda's cuda-seam and vulkane's take-0.59 each saw two `unpopped` versions and `OperandDesc` as two types. Unpopped 0.59 adds `KernelError::CollectiveAfterReturn` to a `non_exhaustive` enum, so there is no compile break. `fireline-synth` is the only crate pinning it (`git grep unpopped -- '*Cargo.toml'` finds `crates/synth/Cargo.toml`; the same grep finds that line on `origin/main`, so the grep sees pins). Verified: `cargo test --workspace` passes.

## [0.9.1] — docs: patent sweep slice 3 and ROADMAP refresh

Docs only. `docs/PATENT-SWEEP.md` gains ninth-pass slice 3 (all 31 claims of US 2023/0025245 A1 read, needs more; US 2026/0147493, US 2026/0079847 and US 2025/0181351 outside as read) and a watch row for the amended claims. `ROADMAP.md` is refreshed to origin/main 3bfe2b9 (workspace 0.8.0, crates.io 0.8.0), with the 6.7-0006 cost-expression status. Verified against crates.io, `gh` and the patent text read; no source change.

## [0.9.0] — **BREAKING**: `unpopped-vocab` ~0.57 to ~0.58 in fireline-synth

`fireline-synth` now depends on `unpopped-vocab` `~0.58.0` (resolved 0.58.0, tag v0.58.0, itself a breaking line: Tcgen05Alloc/Dealloc/RelinquishPermit and `KernelTrap::TmemMisuse`, changed `Tcgen05Mma` and `Wgmma` fields), so the vocabulary types in its public API change with it and one copy of the vocabulary stays in a consumer's tree. No FireLine source change was needed: no struct literal or exhaustive match in the workspace needed fixing. The other crates (grammar, announce, contract, classify) take no `unpopped` dependency. The classify 2026-11-17 hold lift stands for this dependency-line bump; no quantisation change. Verified locally: `cargo build --workspace --all-targets` and `cargo test --workspace` pass, clippy and fmt below. A PR others wait on (6.33(1)): fuel and baracuda trees would otherwise hold two OperandDesc copies.

## [0.8.0] — **BREAKING**: `unpopped-vocab` ~0.56 to ~0.57 in fireline-synth

`fireline-synth` now depends on `unpopped-vocab` `~0.57.0` (resolved 0.57.0, published 2026-11-26, itself a breaking line), so the vocabulary types in its public API change with it and one copy of the vocabulary stays in a consumer's tree. No FireLine source change was needed: the workspace builds against 0.57.0 unchanged. Verified locally: `cargo test --workspace` all pass, `cargo clippy --workspace --all-targets -- -D warnings` clean, `cargo fmt --check` clean. Raised because baracuda's cuda-seam cannot compile until fireline publishes on 0.57.

## [0.7.2] — CI pin (CodeRipper 0.48.1) and lock-only dependency update

Pinned `portfolio.yml` in `ci.yml` to coderipper@467fd259 (installs CodeRipper 0.48.1). Lock-only update clearing SUP-015: toml 1.2.2, toml_parser 1.1.6, unpopped-vocab 0.56.12, hashbrown 0.17.2, zerocopy and zerocopy-derive 0.8.65. Not breaking; no source change. Verified locally: 359 tests passed in 47 bins, clippy -D warnings clean, fmt clean; `cargo tree -d` shows only syn 2.0.119 vs 3.0.10.

## [0.7.1] — op_facts v2 fixture and the contract v5 golden pinned

`tests/data/kiss_op_facts.json` is now the merged v2 file (KISS main be637a51) and the v5 golden document from `contract_vectors.json` (1349 bytes) is a fixture: it frames, parses at contract_version 5, passes the cross-section rules, and is refused as a v4 document. No reader change was needed; the existing readers already accepted both.

## [0.7.0] — **BREAKING**: DVRS device record gains `unnamed_types` and a strict trailing `cooperative_launch` byte; contract 4+5 and op_facts v1+v2 accepted

The announce reader now requires the DVRS trailing `cooperative_launch` byte (strict: a record without it is rejected) and reads `unnamed_types`; `DeviceRecord::pairing` added. The contract reader accepts contract_version 4 and 5 with version-gated field schemas (`requires_co_resident_launch`, `entry_exit_visibility` from 5), and op_facts v1 and v2 (`SUPPORTED_CONTRACT_VERSIONS`). Every DVRS provider must emit `unnamed_count` and `cooperative_launch`; known providers: fireline announce and KISS `conformance/tests/announce_device_query.rs`. Written against KISS#843 (still open); the v5 golden diff and swap of tests/data/kiss_op_facts.json to v2 follow its merge. Also moves the portfolio CI pin c72a6e03 -> dc45e363 (installs CodeRipper 0.47.15; coderipper main is 0.47.21). `cargo test --workspace` passes.

## [0.6.0] — **BREAKING**: fireline-synth requires unpopped-vocab ~0.56 (was ~0.47)

`fireline-synth` now depends on `unpopped-vocab` `~0.56.0` (resolved 0.56.5). No source change was needed: the workspace builds and all tests pass. `fireline-grammar` has no direct `unpopped-vocab` dependency. This unblocks consumers that hold one copy of the vocab crate (baracuda, fuel).

## [0.5.8] — patent sweep slice 4, 4b and 4c; canonical LICENSE-APACHE

Documentation and licence text only; no crate code changed. `docs/PATENT-SWEEP.md` gains ninth pass slices 4, 4b and 4c: the family members of rows 14-68 and the previously unread members (claim 1 or all independent claims, as each addendum states; no `needs-review`; several members still UNREAD and listed). `LICENSE-APACHE` is replaced by the portfolio's canonical Apache-2.0 text (CR-stripped sha256 `cfc7749b96f63bd3`, 11358 bytes; the old file was `30cb2dd1`, 10846 bytes), copied from Unpopped `origin/main`.

## [0.5.7] — op_identity value checking (all 43 KISS vectors decided)

`fireline_contract::op_identity` gains `FieldTypes::from_json` (reads KISS's `opattrs_field_types.json`, KISS#838), `check_values` and `parse_op_identity_checked`, and `IdentityDecline::BadValue` (`op-identity-bad-value`). Enum vocabularies, flags, canonical-decimal counts and their bounds, strictly ascending axis sets (exactly one axis for `prefix_scan`), vectors and accumulator and index dtypes are decided from the table, with no table kept in the crate; a rule whose text cannot be read is a load error. `parse_op_identity` itself is unchanged and still accepts a value-invalid line. Verified: the 13 accept and 30 decline vectors, including the 12 `bad-value` ones, are decided as KISS decided them; the typed file's ops and field order agree with `op_facts.json`; mutating the table moves the decision (anchors asserted to apply).

## [0.5.6] — patent sweep, ninth pass slice 2 (docs only)

`docs/PATENT-SWEEP.md` gains rows 85 to 100: the grants, continuations and EP members of 25 publications that earlier passes read as applications, with their independent claims read in full and an all-elements comparison against what `fireline-contract` does. All clear on the text as published; the two pending continuations (`US 2026/0079847 A1`, `US 2025/0181351 A1`) are watched. Dependent claims, descriptions, prosecution histories and the USPTO, EPO and WIPO records were not read. No code changed. Verified by re-running the family extraction against two patents whose family was already known.

## [0.5.5] — `fireline-classify` docs: the byte packing is NOT measured (KISS R1.26 Q4); `fireline-contract::op_identity` (structure only)

**`fireline-classify` (docs only): the byte packing is a convention, not a measured fact.** Published 0.1.0 states two packings flatly: the `f4e2m1` nibble order (low nibble = even index, inherited from `i4`/`u4`) and the 6-bit layout (four elements per three bytes, least-significant bit first), in `MxElement::pack`, `unpack` and `packed_len`, with nothing saying they were never checked. They are the KISS Draft's pin, adopted from the Unpopped lane's storage convention; OCP MX fixes neither, and they are NOT measured against CUTLASS, Mojo, Triton or hardware (KISS ROADMAP R1.26 Q4, `options-r1-26-block-scaling.md`). They may change in a breaking release. The crate docs (the first sentence of `pack`, `unpack` and `packed_len`, the crate root) and the README now say so. No code changed in `fireline-classify`.

New module `fireline_contract::op_identity`: `parse_op_identity(line, &dyn AttrSource, &dyn DtypeSource)` reads `<op>[{k=v, ...}][[role:dtype, ...]]` and declines with `IdentityDecline` (`Malformed`, `UnknownOp`, `UnknownAttr`, `DuplicateAttr`, `Incomplete`, `AttrOrder`, `BadRoleTuple`; `wire_tag()` gives KISS's `op-identity-*` tags). The ordered field names come from `AttrTable::from_json` over KISS's `op_facts.json` (`opattrs`), the dtype tokens from the existing `DtypeSource`; no table is kept in the crate. **Structure only:** the `op-identity-bad-value` decline is not produced, because a field's type, enum vocabulary and range exist in KISS only as prose in `spec/ops.md` (its reference parses the Markdown) and no corpus JSON carries them; `OpIdentity::attrs` returns the unchecked value text, and a line this accepts is structurally valid, not value-valid. Additive, not wired into `read_contract`. Verified: KISS's 43 `op_identity_vectors` (kiss 50dc005, vendored byte-identical): all 31 decidable ones (13 accept, 18 decline) decided as KISS decided them, the 12 `bad-value` ones listed by name and asserted not decided, a mutation of the incomplete check caught; tests, clippy `-D warnings`.

Docs only: ROADMAP now says what happened to `fireline-contract` (published 2026-11-14 and 2026-11-15 on CireSnave's board 442 ruling; versions 0.2.6, 0.2.9, 0.3.1, 0.4.0, 0.4.2, 0.4.5, 0.5.0; the patent sweep does not clear it) instead of "not for publishing yet", and carries a dated row for the owed sweep work. `docs/PATENT-SWEEP.md` gains a ninth-pass slice: the granted and continuation members of the four closest patents, read in full; none reads on the crate; the pending Nvidia continuation `US 2026/0147493 A1` is watched.

## [0.5.4] — docs: README and ROADMAP brought to the 0.5.3 state

Docs only, no code. README no longer says nothing is implemented. ROADMAP: workspace 0.5.3 at origin/main 440660b; resolution to the primitive floor (6.4-0005, 6.4-0010) moves from "waiting on KISS" to built (`op_resolve`, fireline#67); 6.7-0006 and 6.3-0003/-0004 now name boards 449 and 451; the "diffed" note says which KISS vector files are vendored and which cases are copied into test code. Found by a claim-by-claim check of README and ROADMAP at b1ee475 (every claim paired with the command that proves it). `HANDOFF.md` rewritten to the lane's current state.

## [0.5.3] — `fireline-contract::op_resolve` resolves ops to the primitive floor (6.4-0005, 6.4-0010) over KISS's op_decomposition.json

New module `fireline_contract::op_resolve`: `DecompTable::from_json` reads KISS's `op_decomposition.json` (schema `kiss-op-decomposition-v1`, KISS#833, kiss b84ca69, 0.18.9; no decomposition is kept in the crate). `resolve(op, unavailable)` answers `Resolved`, `Deferred(smallest unavailable op)` or `Decline` (a name outside KISS-Ops), keeping an unavailable contract distinct from a non-resolvable op (6.4-0010); a floor op needs no contract. `walk` recomputes `(level, floor)` from the `direct` edges and `check_recorded` compares it to the table's own columns; `from_json` refuses a dangling edge or one that does not strictly lower the level. `resolve_dag` applies it to every `Op` node of an `OpDag` (any decline wins, else the smallest deferred name; this aggregation is ours, not a KISS vector). Additive and not wired into `read_contract`: an unavailable contract is not a decline, so no document is newly declined. Verified: the vendored file is byte-identical to kiss b84ca69, the recorded level/floor of all 128 ops equal the walk, KISS's 11 outcome vectors (resolved, deferred, decline all present) are reproduced, a mutated level and a dangling edge are caught (anchors asserted to match once); tests, clippy `-D warnings`.

## [0.5.2] — CI only: the advisory `portfolio` job moves to CodeRipper 0.47.5

CI only: the `portfolio` job now calls coderipper `portfolio.yml` at c72a6e0 (coderipper#356), which installs CodeRipper 0.47.5. The rule-id migration tool found nothing to rename here (no `.coderipper.toml` check or blocking names, no `--skip-rule` uses). No code changed.

## [0.5.1] — ROADMAP refreshed to the 0.5.0 state; `fireline-classify` and the `fireline` root crate publish held

Docs only. The ROADMAP table now shows the crates.io column at 0.5.0 for the four published crates, moves `in_place` typing, the ULP-tier rules and the op DAG with cell class out of "waiting on KISS", and names the trigger for publishing `fireline-classify` (KISS quantisation group settles and the KISS lane tells this lane). No code changed; every crate moves to 0.5.1 in lockstep.

## [0.5.0] — **BREAKING**: `read_contract` runs the Semantics `op_dag` layer and takes the KISS-Ops op facts and dtype widths

**Who is affected:** every caller of `fireline_contract::read::read_contract`, and every producer of KISS-Contract documents read through it. **What changed:** `read_contract(bytes, supported_versions)` becomes `read_contract(bytes, supported_versions, &dyn OpFactSource, &dyn DtypeSource)`, and after the Identity layer it runs `op_dag::check_semantics`: `semantics_kind` is one of the two values; the `op_dag` is well formed (children strictly earlier, one root, last; `Source` nodes spelled exactly, a `const`'s `dtype` a dtype token with `bits` zero-padded to its width); every `Op` name is a KISS-Ops op; the root is the op `op_identity` names (6.4-0002); and the cell class of the `accept_predicate` is met by some `Op` node (6.3-0006: `ctr` a contraction, `ndx` the index-operand role, `rdc` a declared reduce axis). A `machine-checkable-IR` document with an empty `op_dag` is declined; a `declared-op-tag` one may be empty and is then exempt. New `ReadError::Semantics(SemanticsError)`, and `Checked::op_dag`. These documents were accepted before and are declined now: an unknown or attribute-carrying op name, a second root, a `const` of the wrong width, a root that is not the identity's op, a cell class no op supports, an empty `machine-checkable-IR` DAG. **Migration:** pass the two tables, or take the one-line path `KissTables::from_json(op_facts_json, dtype_manifest_json)?.read_contract(bytes, versions)` (new module `kiss_tables`); vendor `conformance/corpus/op_facts.json` and `dtype_manifest.json` from KISS, since the crate bakes in no KISS data. A match on `ReadError` needs an arm for `Semantics` (the enum is `#[non_exhaustive]`). Verified: KISS's 39 `op_dag_vectors` through the whole reader (declines arrive as `ReadError::Semantics` with the vector's section and tag), the golden document and KISS's `section_vectors` still pass, tests, clippy `-D warnings`.

## [0.4.5] — `fireline-contract::op_dag` agrees with KISS's op_dag vectors (KISS#828, #829); `dtypes` and a shared JSON reader

`check_semantics(contract, &dyn OpFactSource, &dyn DtypeSource)` replaces `check_contract_cell_class` and `read_op_dag` (both 0.4.4, never published): it checks `semantics_kind`, the `op_dag`, the root against `op_identity` (by bare op name) and 6.3-0006 in KISS's order, and returns `SemanticsError` (`wire_tag()`, `section()` carry the vectors' stable tags). Aligned to the rulings: an empty `op_dag` declines (`op-dag-empty`) under `machine-checkable-IR` and is exempt under `declared-op-tag`; an op name outside KISS-Ops (including a name carrying attributes) is `op-dag-unknown-op`; a node nothing uses but the last is `op-dag-multiple-roots`; a `const` must name a dtype token and zero-pad its bits to the dtype width. New `fireline_contract::dtypes` (`DtypeSource`, `DtypeTable::from_json` over KISS's `dtype_manifest.json`) supplies the widths; no table is kept here. The private JSON reader moves to its own module and reads arrays and numbers. Additive over 0.4.0 (the last published). Not wired into `read_contract` (0.5.0). Verified: all 39 `op_dag_vectors` (10 accept, 29 decline) decided as KISS decided them, vendored as `tests/data/kiss_op_dag_vectors.tsv`; tests, clippy `-D warnings`.

## [0.4.4] — `fireline-contract::op_dag` reads the Semantics `op_dag` (6.4-0002, 6.11-0007) and runs 6.3-0006 over a contract

New module `fireline_contract::op_dag`: `parse_op_dag` reads the `op_dag` array (`Op{name; attrs; [children]}`, `Bind(i)`, `Source{tag; attrs}`) with children strictly earlier, the root last, the closed `Source` tag set and each tag's attribute keys; `read_op_dag` also checks the root against `op_identity` (6.4-0002); `check_contract_cell_class` runs `op_facts::check_cell_class_supported` over every `Op` node of a contract's DAG, exempting a `declared-op-tag` contract with no node. Additive and not wired into `read_contract`: wiring it would newly decline documents (a 0.5.0 question for the PM). Not checked: a `const`'s bit width against its dtype, whether an op name is a KISS-Ops op (the op-facts source's `UnknownOp`), resolution to the primitive floor (6.4-0005, 6.4-0010). Verified: golden `op_dag = [Op{add; ; []}]`, fusion, nested attribute values, the fault forms, tests, clippy `-D warnings`.

## [0.4.3] — `fireline-contract::op_facts` reads `declares_reduce_axis`, so `rdc` is decided for inner-carrier ops

Re-vendors KISS's op-facts sidecar (kiss cc73ec4, 0.18.4, KISS#827) and reads its `declares_reduce_axis` fact instead of a non-null `reduce_axes`. The scan ops (`cumsum`, `cumprod`, `cummax`), `argmax`/`argmin` and the pools now meet class `rdc` through their inner carrier (KISS-OPS 6.19-0036), and `matmul` does too (it declares a reduce axis as well as being a contraction; `ctr` and `rdc` are separate classes decided separately). Removes the 0.4.2 known gap. Additive: no document is newly declined (the op_dag reader, 6.4-0002, is not built). Verified: vendored file byte-identical to KISS cc73ec4, 128 ops, tests, clippy `-D warnings`.

## [0.4.2] — `fireline-contract::op_facts` reads KISS's op-facts sidecar and decides 6.3-0006

`FactTable::from_json` loads KISS's generated `conformance/corpus/op_facts.json` (schema `kiss-op-facts-v1`, KISS#825, 0.18.3) with a small built-in JSON reader, so the crate stays dependency-free; it replaces the provisional `FactTable::parse_tsv` (never published). `check_cell_class_supported` (KISS-CONTRACT 6.3-0006: `ctr` needs a contraction, `ndx` the index-operand role, `rdc` a declared reduce axis; any op of a fusion's DAG suffices) now runs over the real facts, vendored as `tests/data/kiss_op_facts.json` with its provenance. New `FactsError` (`Json(offset)`, `Schema(reason)`). Additive: no document is newly declined, because the Semantics `op_dag` reader (6.4-0002) that would feed it is not built. Known gap: a non-carrier scan op (`cumsum`, `cumprod`, `cummax`) resolves its axis from its inner carrier (6.19-0036), which the sidecar does not carry, so `rdc` declines for them. Verified: 128 ops load, the vendored file is byte-identical to KISS 96c8ca8, tests, clippy `-D warnings`.

## [0.4.1] — `fireline-contract::op_facts`: skeleton for the cell-class-vs-op assertion (6.3-0006)

New module `fireline_contract::op_facts`: `check_cell_class_supported(accept_predicate, ops, &dyn OpFactSource)` decides KISS-CONTRACT 6.3-0006 from facts the op declares (KISS-OPS 6.13-0009 contraction for `ctr`, 6.11-0012 index role for `ndx`, 6.19-0036 reduce axis for `rdc`); `ew1`..`ew3` and `oth` impose nothing; a fusion passes if any op of its DAG has the fact. The crate carries no per-op table: the facts come from an `OpFactSource`. `FactTable::parse_tsv` is a provisional loader (tests only), to be replaced by KISS's op-facts sidecar loader once kiss ships one. Additive; no existing behaviour changes. All crates 0.4.1. Lane-carried version, no fragment (as #47, #56, #57, #58). Not to be published on its own until the sidecar loader lands (PM).

## [0.4.0] — **BREAKING**: `fireline-contract` `check_consistency` declines a `precision_class` that contradicts the tiers

**Who is affected:** producers of KISS-Contract documents (and anything that calls `check_consistency` / `read_contract`) whose Capabilities `precision_class` is outside the five KISS-OPS-6.8-0007 tokens, or differs from the label KISS-OPS-6.8-0008 derives from `per_backend_ulp_tiers` and `bit_stability`, or that declares `reduced-mantissa-permitted` with no tier (KISS-CONTRACT 6.8-0002, KISS-OPS-6.17-0012). Those documents were accepted by 0.3.1 and are now declined. **Fix:** derive `precision_class` from the tiers (tier 0 is `strict` under `bit_stability = portable`, else `correctly-rounded`; `max_ulp > 0` is `bounded-ulp`; only `max_relative`/`max_absolute` is `bounded-tolerance`; no tier is `unbounded`; the loosest tier governs) and give a reduced-mantissa cell a tier.

`check_consistency` now checks the Capabilities `precision_class` (KISS-CONTRACT 6.7-0005): one of the five tokens (`PRECISION_CLASSES`) and equal to the derived label; `per_backend_ulp_tiers` is read as `target{key=value,...}` entries. New `ConsistencyError` variants `PrecisionClass`, `Tiers`, `ReducedMantissaNeedsTier`. Tests `precision_class_is_derived_from_the_tiers`, `a_reduced_mantissa_cell_declares_a_tier`; the golden and the kiss accept vectors still pass. All crates are unified at 0.4.0 (PM ruling: a check that newly declines documents is breaking, so pre-1.0 it takes the second number); `fireline-synth` requires `fireline-grammar` as `~0.4`, README require-lines are `~0.4`. Lane-carried version, no fragment (as #47, #56, #57).

## [0.3.1] — `fireline-synth` requires `unpopped-vocab` `~0.47.0`; **0.3.0 was never published**

`fireline-synth` moves its `unpopped-vocab` requirement from `~0.46.2` to `~0.47.0` (Unpopped's sk8 release 0.47.0 is BREAKING and excludes `~0.46`; PM [TASK] 2026-11-14: one publish instead of two). **0.3.0 (the entry below) was merged but never published to crates.io**; the first published release of the 0.3 line is 0.3.1, so published `fireline-announce`, `fireline-grammar`, `fireline-synth` and `fireline-contract` go from their last published versions straight to 0.3.1. All workspace crates carry 0.3.1; `fireline-classify` and the root `fireline` crate stay unpublished at 0.3.1 by PM ruling. `fireline-synth` compiles and its tests pass unchanged against the published `unpopped-vocab` 0.47.0. ROADMAP: `fireline-contract` on crates.io is 0.2.9. Lane-carried version PR, no fragment (as #47, #56).

## [0.3.0] — **BREAKING**: `fireline-synth` requires `unpopped-vocab` `~0.46`; interface crates unified at 0.3.0

`fireline-synth` moves its `unpopped-vocab` requirement from `^0.45.12` to `~0.46` (PM [TASK] 2026-11-14: Baracuda found 0.2.0 excludes unpopped 0.46, so a consumer of both gets two copies of the vocabulary). A changed vocabulary requirement is breaking for synth consumers, so by the pre-1.0 rule the project number is 0.3.0 and `fireline-announce`, `fireline-grammar`, `fireline-synth`, `fireline-classify`, `fireline-contract` and `fireline-dlpack` all carry it. README require-lines are `~0.3`; `fireline-synth` requires `fireline-grammar` as `~0.3`. No source change. Lane-carried version PR, no fragment (as #47).

## [0.2.10] — patch

Re-vendored the Appendix C golden document from KISS `conformance/corpus/contract_vectors.json` at `11407f72` (KISS 0.18.0, sk8 per-operand dtype key: now `len=1304 crc32=2854c69d`, 1349 bytes, was 1325). The 13 decline vectors are byte-identical to the corpus. `cargo test -p fireline-contract --locked` passes. Also re-vendored `tests/data/kiss_section_vectors.tsv` (6 accept + 49 decline `section_vectors`; new keys and lengths). No code change.

## [0.2.9] — patch

`docs/PATENT-SWEEP.md` gains the eighth pass: the twelve off-subject memory-protection, initialization and shift numbers the third pass listed (US 7,275,143, WO 2017/120517 A1, US 9,779,786, US 8,862,828, US 7,500,074, US 7,068,545, US 6,877,158, US 10,725,908, US 7,353,367, US 6,839,266, US 6,393,512, US 9,442,846) read on their independent claims. All clear (memory controllers, OS and hypervisor memory management, an ISA shift instruction, DRAM wiring, a bank-conflict circuit); no `needs-review`. Every number the sweep named is now read; the crate README risk note says so (eight passes) and keeps the limits: independent claims only, search tool limits, no attorney. Docs only.

## [0.2.8] — patch

`docs/PATENT-SWEEP.md` gains the seventh pass: the Cambricon descriptor family (US 11,886,880, US 11,385,895, US 12,346,697), US 8,860,743 B2, US 2021/0271587 A1 and CN 103399780 A, read on their independent claims. All six are clear (instruction-decoding processors, processor synchronisation, texture lookups, a classifier, binary translation); no `needs-review`. The earlier "unread" lists are updated to match, and the crate README risk note no longer calls the classify and Cambricon lists unread (seven passes; only the off-subject titles remain). Docs only.

## [0.2.7] — patch

`docs/PATENT-SWEEP.md` gains the sixth pass: the seven classify-list patents (US 10,242,423, US 10,338,919, US 2023/0359694 A1, US 12,705,167, US 8,874,794, US 7,216,138, US 11,442,696) read on their independent claims. All seven are clear on an all-elements reading (datapaths, circuits, a compression process); the nearest vocabulary is US 8,874,794 B2 (block exponents, but it claims exponent-difference token coding) and US 12,705,167 B2 ("blocked data formats", but it claims a processing-in-memory shift circuit). No `needs-review`. Docs only; this does not clear any crate for publishing.

## [0.2.6] — patch

Publication risk note for `fireline-contract` (board 442, CireSnave 2026-11-14: "442: A."): a "Patent risk note" section in the crate README and a "Publication risk note" section in `docs/PATENT-SWEEP.md`, stating the limits of the five sweep passes (dependent claims, descriptions, USPTO/EPO records and continuations unread; off-subject, classify and Cambricon lists unread; no layout-algebra patent surfaced; no attorney review), naming the US 12,423,007 B1 tripwire, and listing the crates to publish (only `fireline-contract`, no ordering). Docs only; no code change.

## [0.2.5] — patch

Patent sweep: fifth pass for `fireline-contract` (docs only): 14 more patents read on their independent claims (memory shapes, DMA descriptors, strength reduction, sparse matrix, tensor memory access); none needs review. Does not clear the crate for publishing.

## [0.2.4] — patent sweep, `fireline-contract` fourth pass (slot-allocation families); no-attorney wording

`docs/PATENT-SWEEP.md` gains the fourth pass: the independent claims of the four slot-allocation families the third pass had not read (US 12,430,110 B1, US 12,423,007 B1, US 11,720,993 B2, US 12,541,813 B2) and three older unread numbers (US 7,581,141 B2, US 10,242,196 B2, US 8,433,927 B2). All seven are clear on their independent claims; the only note is that US 12,423,007 B1 claims lifetime-based reuse of tensor memory, which the slot check is the opposite of, so it is re-read first if slots ever share bytes. The third pass's two "hand to a lawyer" items are rewritten as the vocabulary question and a self-serve path (keep the crate's own terms and cite the source), because there is no attorney and none is planned. **This does not clear `fireline-contract` for publishing**; the PM puts that verdict to CireSnave. No code change.

## [0.2.3] — patent sweep, `fireline-contract` third pass (layout and swizzle families)

`docs/PATENT-SWEEP.md` gains the claim-language pass owed for ideas 9 to 11 (the seven output-layout forms with nested `shape:stride` and a swizzle, named output slots, the slot byte-hull overlap check): nine claim-phrased queries (Q20 to Q28; the search tool cannot filter by CPC or claim text, and four queries returned only papers) and fourteen patents read on their independent claims, including those the second pass had surfaced and not read. Every one reads on a processor, memory controller, DMA or DRAM circuit or an executed memory access, which the crate is not, so none is `needs-review`; two (US 2012/0092356 A1 and WO 2020/263588 A1) are flagged for a lawyer on claim vocabulary. **This does not clear `fireline-contract` for publishing**: dependent claims and descriptions were not read, the slot-allocation patent families (US 12,430,110, US 12,423,007, US 11,720,993, US 12,541,813) are still unread, and no layout-algebra patent surfaced, which is not evidence that none exists. The PM decides. No code change.

## [0.2.2] — diff against KISS `section_vectors` (6 accept docs, 50 declines)

New test `tests/kiss_section_vectors.rs` with its data file `tests/data/kiss_section_vectors.tsv` (the `section_vectors` of `contract_vectors.json` on kiss origin/main 2c1e2cfa, KISS#818, 0.17.4): every accept document reads cleanly through `read_contract`, and all 49 declines are refused by the layer and variant kiss's tag names (all seven section schemas, the five-field Dispatch, V11's class-2-declared-scalar, `in_place` spellings, `output_layouts` and `human_annotation` order). kiss dropped its own extra `in-place-no-such-input` after our finding. No library change.

## [0.2.1] — `Signature::check_complete`: the positional_signature binds without outside information (6.5-0002)

`Signature::check_complete(operands)` checks a parsed `positional_signature` against the operand count: exactly `operands` typed `ptr` descriptors, all before any launch scalar; `extents{i}` for every operand; `n` exactly once; no per-operand scalar past the operand list; `off{i}` for every operand if any (6.5-0006); `ws_ptr` with `ws_bytes` or neither. New `SignatureError` variants carry each decline. Whether a pointer's dtype is its operand's own needs the op's operand list (KISS-Ops) and is not checked: only that a dtype is declared. No vector exists for this clause (the golden's signature is empty): the tests are this crate's own and the `off{i}` all-operands rule is this crate's reading. Verified with `cargo test`, `clippy -D warnings`, `cargo doc -D warnings`.

## [0.2.0] — **BREAKING**: interface crates unified at 0.2.0

Every interface crate now carries the one project number (CireSnave's one-number-per-project rule; the portfolio sweep's version-consistency finding at a 0.x project number with x >= 1, which the 0.1.0 allocation for #44 crossed and turned main's CI red). `fireline-announce` and `fireline-grammar` move from their unpublished tree version 0.1.1 to 0.2.0 (`fireline-synth` was already published at 0.2.0); the workspace and `fireline-classify`, `fireline-contract`, `fireline-dlpack` move from 0.1.0; `fireline-synth` requires `fireline-grammar` as `~0.2`; the README require-lines read `~0.2`. No source change; carried by the lane at the PM's ruling (a PR that bumps a version cannot also carry a fragment). Verified with `cargo build --locked --all-targets` (no `collision`) and `cargo test --locked`.

— lane: fireline

## [0.1.0] — **BREAKING** (unpublished `fireline-contract`): `in_place` typed, golden re-diffed to KISS 0.17.1

KISS#813 pinned Contract 6.5-0009: `in_place` is exactly `none` or `input:<k>` (`k` a 0-based input index, canonical decimal). `values::InterfaceValues.in_place` was text and is now `InPlace::{None, Input(u32)}`; `interface_values` declines anything else, `false` included, with the new `ValueError::InPlace`. `InterfaceValues` lost its lifetime. The golden document of `contract_vectors.json` (now `in_place = none`, `len=1280 crc32=79f503e4`, 1325 bytes) is re-pasted in the six test files and passes. The `none`, `input:0/7/10` and decline cases (`false`, `input:`, `input:-1`, `input:01`, `input:x`, `Input:0`, `None`, overflow) are this crate's own: the corpus has one value. Verified with `cargo test`, `clippy -D warnings` and `cargo doc -D warnings`.

## [0.0.42] — `fireline-contract` bind-time rank check of an `Environment`'s arrays (KISS-CONTRACT 6.5-0012)

New `Environment::check_rank(rank)` (additive): every per-operand `extents{i}` and `strides{i}` array the environment assigns must have exactly the contract's declared `rank` entries (6.5-0012: "every per-operand `extents` / `strides` array length MUST equal `rank`"); a mismatch is the new `BindDecline::ArrayLength { symbol, rank, len }` (code `array_length`), the first in symbol order. A scalar such as `off{i}` is one value and is not sized from `rank`, and `idx_extents{i}` is sized by the index operand's own rank (6.5-0013), so neither is checked here. This is the bind-time half of the rank rule: with a declared rank, `Expr::parse_with_rank` and `parse_in` already refuse an out-of-bounds subscript at build time, and an environment that passes this check can no longer reach `BindDecline::SubscriptOutOfRange` through a rank-checked expression. No KISS vector covers it (the corpus has no second value of any field and no bind environment for this clause), so the new test is written from the clause text and is this crate's own. Draft, unfrozen: expect rework. Verified with `cargo test -p fireline-contract --locked`, workspace clippy `-D warnings`, fmt and doc `-D warnings`.

— lane: fireline

## [0.0.41] — ROADMAP: where each crate stands

`ROADMAP.md`, which had one paragraph and no rows, gains a status table: each crate's in-tree and crates.io versions (read from `Cargo.toml` and the crates.io API on 2026-11-14), what it is, and what is open; the reason `fireline-contract` is not for publishing yet (a claim-language and CPC patent pass is owed); what waits on KISS (the `in_place` pin in KISS#813, the clauses that need KISS-Ops tables, the vector requests kiss accepted); and Fuel's wave-2 order. Documentation only; no code change.

— lane: fireline

## [0.0.40] — `fireline-contract` `read_contract`: one call over every layer

New `fireline_contract::read::read_contract(bytes, supported_versions)` (additive) runs every layer of the crate over a document's bytes and stops at the first fault, naming the layer in `ReadError` (`Document`, `Fields`, `Identity`, `Consistency`, `Values`, `Signature`): the framing (`document`), the field schemas (`fields`), the Identity rules (`identity`), the cross-section rules and vocabularies (`consistency`), the typed Interface scalars and the `launch_scalars` tail (`values`), the `positional_signature` (`interface`) and the Dispatch expressions in the contract's own vocabulary and rank. It returns `Checked` (the document, the `Contract` fields, the typed `InterfaceValues`, the parsed `Signature`, and the parse `Context`, usable straight away with `Expr::parse_in`). It adds no rule of its own. Not run (each needs input this call lacks): the strides rule (needs whether the cell is packed and the operand count), `output_layouts` (needs the output-operand count and the Classify dtype table), bind-time checks, and anything needing KISS-Ops tables. The golden document of KISS `contract_vectors.json` (origin/main 73c341b5) passes end to end; the layer-naming tests (2 more) are written from the module docs and are this crate's own. The crate README's stale "first slice only" bullet is replaced by what is actually here. Draft, unfrozen: expect rework. Verified with `cargo test -p fireline-contract --locked`, workspace clippy `-D warnings`, fmt and doc `-D warnings`.

— lane: fireline

## [0.0.39] — `fireline-contract` cross-section rules and closed vocabularies (KISS-CONTRACT 6.7, 6.8, 6.9)

New `fireline_contract::consistency::check_consistency(&Contract)` (additive), over a `Contract` whose field schemas `parse_contract` checked: the copies that must agree byte for byte (Capabilities `accept_predicate` with Identity's, 6.7-0002; Provenance `revision_hash` with Identity's, 6.9-0003; Capabilities `determinism_class` with Guarantees', 6.7-0004; Provenance `cost_provenance` with Guarantees', 6.9-0006); the closed vocabularies (`determinism_class` as KISS-Ops spells it, 6.8-0003; `math_fidelity` as `bit-stable` or `reduced-mantissa-permitted:<n>` with `n` a canonical decimal 1 to 52 and the bare spelling declined, 6.8-0004a; `bit_stability` in `{portable, same-hardware, none}` with the rule that `order-invariant/nondeterministic` never declares `portable`, 6.8-0013; `cost_provenance` in `{declared, measured}`, 6.8-0006; `index_width`, 6.7-0003); the opaque-blob encoding `<n>:<hex>` (exactly 2n lowercase hex digits; `0:` is empty) of `revision_hash` and `negotiation_metadata` (6.11-0001, 6.9-0008); and the `audited_status` derivation (6.8-0008..-0010). Typed `ConsistencyError` (non-exhaustive). The golden document of KISS `contract_vectors.json` (origin/main 73c341b5) passes; it has one value per field, so the other 7 tests are written from the clause text and are this crate's own. **Two readings stated:** 6.7-0003 says `index_width` is one of `{idx32, idx64}` but the golden document writes `ix32` (the `structure_key` code), so `ix32` and `ix64` are accepted (reported to kiss); and "a bounded precision against a named `reference_function`" (6.8-0009/-0010) is read as a non-empty `reference_function` and a non-empty `per_backend_ulp_tiers` array. Not here (needs KISS-Ops tables): the precision-class set and its agreement with the ULP tiers (6.7-0005), the tiers' contents, and the cost expressions (6.7-0006, 6.8-0007). Draft, unfrozen: expect rework. Verified with `cargo test -p fireline-contract --locked`, workspace clippy `-D warnings`, fmt and doc `-D warnings`.

— lane: fireline

## [0.0.38] — `fireline-contract` typed Interface scalars, launch_scalars tail and Dispatch expression check (KISS-CONTRACT 6.5-0008..-0012, 6.11-0008)

New `fireline_contract::values` module (additive), over a `Contract` whose field schemas `parse_contract` checked: `interface_values` reads `rank` (6.5-0012: a canonical non-negative decimal), `count_unit` (6.5-0008: `elements` or `vectors_x<w>` with no delimiter and a canonical positive width) and `alignment_bytes` (6.5-0010: a canonical positive decimal) into `InterfaceValues`; `check_launch_scalars` checks that `launch_scalars` equals, entry for entry, the launch-scalar tail of the `positional_signature` (6.5-0011; both parsed with the `interface` module, so descriptors and the pinned class order are checked too); `check_dispatch` checks that each Dispatch geometry field is an expression the Dispatch grammar accepts over the contract's own vocabulary and rank (6.11-0008, via `Expr::parse_in`). Typed `ValueError` (non-exhaustive). **`in_place` is returned as text, not interpreted:** 6.5-0009 says it names the input operand the output aliases or none, but the Draft pins no spelling: the golden document of KISS `contract_vectors.json` writes `in_place = false`, the spec's own example text says `in_place = none`, and no spelling exists for "aliases input i" (reported to kiss). The golden document passes (rank 2, `elements`, alignment 1, empty signature and launch scalars); it carries one value per field, so the other 6 tests are written from the clause text and are this crate's own. Not here: the rank-length check of an `Environment`'s arrays at bind time (6.5-0012), and `positional_signature` completeness against the operands (6.5-0002, needs the operand list). Draft, unfrozen: expect rework. Verified with `cargo test -p fireline-contract --locked`, workspace clippy `-D warnings`, fmt and doc `-D warnings`.

— lane: fireline

## [0.0.37] — `fireline-contract` Identity section rules (KISS-CONTRACT 6.3-0002, -0007, -0009, -0011)

New `fireline_contract::identity::check_identity(&Contract)` (additive), for a contract whose field schemas `parse_contract` already checked: the Identity `contract_kind` and `contract_version` equal the transport header's byte for byte, the header authoritative (6.3-0009); the `accept_predicate` is a printable, LF-free `structure_key` token (`sk<digits>|<class>|<dtype>|<target>|...`, 6.3-0002); the `target_capability` is a namespaced `<namespace>:<capability-set>` descriptor with no space or control character (6.3-0007); and the `accept_predicate`'s target component, its fourth `|`-separated component (true of every `structure_key` of KISS `structure_key_vectors.json`, `sk3` to `sk9`), equals the `target_capability` byte for byte, with no ordering, prefix or case folding (6.3-0011). Typed `IdentityError` (non-exhaustive). The golden document of KISS `contract_vectors.json` (origin/main 73c341b5) passes; it carries one value per Identity field, so the 5 fault tests are written from the clause text and are this crate's own. Not here: the cell-class-versus-op consistency (6.3-0006), which needs KISS-Ops' structural facts per op, and the `op_identity` forms (6.3-0003, -0004, KISS-Grammar tags). One edge stated: `Document` keeps the header's version as a number, not its text, so the check compares the Identity copy to the canonical decimal of that number: a header and an Identity copy that both spell the version `04` would be rejected here though they are byte-equal. Draft, unfrozen: expect rework. Verified with `cargo test -p fireline-contract --locked`, workspace clippy `-D warnings`, fmt and doc `-D warnings`.

— lane: fireline

## [0.0.36] — **BREAKING**: `fireline-synth` requires `unpopped-vocab` 0.45.12 (was 0.43.2)

`fireline-synth` now depends on `unpopped-vocab` 0.45.12, the newest published (crates.io, read 2026-11-13). The published `fireline-synth` 0.1.0 pins 0.43.2, so a consumer that has moved to Unpopped 0.45.12 builds two copies of the vocabulary and `OperandDesc` (and `ArchSku`, `TargetId`, `ElementKind`) are then two different types at the seam; this repin gives one copy. **Why BREAKING:** the vocabulary types appear in `fireline-synth`'s public signatures (`JitRequest` and the `Synthesizer` trait use `OperandDesc`, `ArchSku` and `TargetId`), so their type identity moves with the pin: a consumer on `unpopped-vocab` 0.43.x can no longer pass them to this version. Pre-1.0 that is the second number: release as **`fireline-synth` 0.2.0** (the PM allocates; the crate version is set to 0.2.0 here at the PM's request, so the PM can publish 0.2.0 from the merge SHA and tag `fireline-synth-v0.2.0`; no other in-tree crate depends on `fireline-synth`). No source change was needed: the workspace builds, `cargo test --workspace --locked` passes (3 synth tests, the `synth_hello_world` example runs), clippy `-D warnings` and `cargo doc` are clean, there is no example-name collision, and `cargo tree -i unpopped-vocab` shows the single copy 0.45.12. `Cargo.lock` changes only the `unpopped-vocab` entry (version and checksum). The stale "requires 0.43.2" line in `docs/PUBLISHING.md` is updated. Not verified: whether Unpopped's own types changed shape between 0.43.2 and 0.45.12 (the build and tests passing is the check made; no consumer was built here).

— lane: fireline

## [0.0.35] — `fireline-contract` section field lines and field schemas (KISS-CONTRACT 6.11-0001, -0005, 6.3-0001..6.9-0001)

New `fireline_contract::fields` module (additive): `parse_contract` takes the seven sections a framed `Document` split out (the `document` module) and reads each section's field lines (`<key> = <value>`, one LF-terminated UTF-8 line, one space either side of the `=`, 6.11-0001) and checks each against its field schema, returning `Contract { contract_version, sections }` as ordered `key`/`value` pairs: the Identity, Semantics (with `human_annotation` optional and last), Interface (with `output_layouts` optional and last), Capabilities, Guarantees and Provenance schemas (exact keys, exact order, nothing missing, unknown, repeated or out of place, 6.1-0006), and the Dispatch section as exactly one of its two alternatives (the five geometry fields or the single `dispatch_model = geometry-agnostic` line, 6.6-0001). Typed `FieldError` (non-exhaustive). Values stay text: the typed parsers of the other modules (`interface`, `layout`, `Expr`) read them. **Diffed against KISS `contract_vectors.json` `golden_document` (origin/main 73c341b5):** the golden document's seven sections parse with exactly the schemas' keys in order and the values spot-checked; that document carries one value per field, so every fault case (6 more tests) is written from the clause text and is this crate's own (kiss confirmed 2026-11-13 that no corpus vector has a second value of any field). Not here: per-field value encodings and meanings (6.3-0002 onwards), and the cross-section consistency clauses. Draft, unfrozen: expect rework. Verified with `cargo test -p fireline-contract --locked`, workspace clippy `-D warnings`, fmt and doc `-D warnings`.

— lane: fireline

## [0.0.34] — patent sweep, second pass, for `fireline-contract`

`docs/PATENT-SWEEP.md` gains a second `fireline-contract` addendum covering what the crate gained since the first (document framing, the Interface signature and its pinned launch-scalar order, the parse context, the seven output-layout forms with the CuTe-style nested layout and swizzle spelling, and the bind-time slot-overlap byte-hull check): five ideas, four queries, five patents read (NVIDIA US 2023/0289398 A1, US 2019/0278593 A1 and US 11,080,051 B2, AMD US 10,067,710 B2, Intel US 2024/0104013 A1), all read as clear (none reads on a claim). It records provenance (no CuTe code or text is copied and none of CuTe's layout algebra is implemented; the CRC-32 is written from its definition; the overlap check follows KISS's own MIT OR Apache-2.0 implementation and vectors) and what stays owed: a claim-language and CPC-class pass over the shared-memory layout and swizzle families, so `fireline-contract` is still not cleared for publishing by this alone. Documentation only; no code change.

— lane: fireline

## [0.0.33] — `fireline-contract` bind-time slot overlap (KISS-CONTRACT 6.5-0019, 6.12-0002, FDX V10)

New `fireline_contract::layout::check_slot_overlap(slots, env, bits)` (additive): the bind-time check of a bundle's slots. A slot's byte hull is `[offset + its lowest element, offset + its highest element + 1)`; a sub-byte dtype rounds the hull outward, a swizzle rounds its end up to the `2^(B+M)` window, a zero extent is an empty slot that overlaps nothing, and two slots overlap when their hulls intersect (conservative: interleaved slots are refused, as KISS pins for v1). The first overlapping pair in declaration order is named in the new `BindDecline::SlotOverlap` (code `slot_overlap`); the new `SlotDtypeWidth` and `SlotExpression` declines cover a dtype width the caller's table lacks and a hand-built slot with an unparseable expression. New `Expr::bind_signed` binds without the extent gate, for strides (negative = reversed). Arithmetic is checked (`AffineOverflow`), never wrapping. The dtype width comes from a caller-supplied `bits` function (the Classify table is not copied). **Byte-diffed against KISS `conformance/corpus/slot_overlap_vectors.json` (origin/main 73c341b5):** all six cases give the corpus's verdict, including the pinned conservative interleaved refusal; 6 more tests are mine (the hull arithmetic the vectors do not reach: sub-byte widths, swizzle windows, reversed strides, empty slots, declaration order, unbound symbols). Built on the layout module (#33). Draft, unfrozen: expect rework. Verified with `cargo test -p fireline-contract --locked`, workspace clippy `-D warnings`, fmt and doc `-D warnings`.

— lane: fireline

## [0.0.32] — `fireline-contract` output layout forms (KISS-CONTRACT 6.5-0014..-0019)

New `fireline_contract::layout` module (additive): `parse_layout` and `parse_output_layouts` for the Interface `output_layouts` field: the seven closed forms (`dense`, `dense_order(..)`, `same_as(i)`, `strided(..)`, a nested layout `shape:stride` with an optional `swz(B,M,S)`, `bundle(slot,..)`, `none`) plus the per-output `-` ("no guarantee: the layout the caller supplied"), with the canonical-text rules (no space, canonical integers), the permutation, input-index and rank checks of 6.5-0016, the nesting rules of 6.5-0017 (congruent profiles, shape leaves at least 1, stride leaves at least 0, depth at most 16) and 6.5-0018, and the bundle slot checks of 6.5-0019 (unique `[a-z0-9_]+` names, a Classify dtype via a caller predicate, a slot layout other than bundle and none whose stated rank equals the shape's, stride and slot expressions parsed in the contract's vocabulary with `Expr::parse_in`). An unknown form refuses only that output's guarantee (read as `none`, the head recorded), not the contract (6.5-0015); a count mismatch declines with no padding or truncating (6.5-0014). `Layout` re-spells to the canonical text (`Display`). **Byte-diffed against KISS `conformance/corpus/contract_vectors.json` `output_layout_vectors` (origin/main 73c341b5): all nine Interface blocks (supplied, dense, dense_order, same_as, strided, nested, nested_swizzled, bundle, none) parse and re-spell identically.** Not here: the bind-time `slot_overlap` check (6.5-0019, 6.12-0002; V10, next) and `byte hull` arithmetic. Built on `Context` (#32). Draft, unfrozen: expect rework. Verified with `cargo test -p fireline-contract --locked` (7 new tests), workspace clippy `-D warnings`, fmt and doc `-D warnings`.

Tag note (PM 2026-11-13): the repo tag `v0.1.0` is the 2026-11-08 publish set (`fireline-announce`, `fireline-grammar`, `fireline-synth` 0.1.0), tagged on the `fireline-dlpack` 0.1.0 commit c623a8f; the publish commits cannot be recovered from the `.crate` files (they carry no `.cargo_vcs_info.json`). Tags are crate-scoped, `<crate>-v<version>`, from now on (`fireline-classify-v0.1.0` is the first).

— lane: fireline

## [0.0.31] — `fireline-contract` parse in the contract's vocabulary and rank (KISS-CONTRACT 6.5-0004a, 6.6-0006)

New `fireline_contract::Context` and `Expr::parse_in(text, &Context)` (additive; `parse` and `parse_with_rank` are unchanged): a context carries the contract's declared rank and its own launch-scalar vocabulary, `Context::of_interface(rank, &Signature)` builds both from the Interface's `positional_signature` (the `interface` module of #30). A symbol of the standard's classes that the contract's Interface does not declare (`strides0` in a fully packed cell, `ws_bytes` without a workspace pointer) is outside that contract's vocabulary and is a build-time `ParseError::UnknownSymbol` (6.5-0004a, 6.6-0006: "MUST NOT reference a symbol absent from the vocabulary"); the vocabulary is checked before the subscript, and a subscript at or past the declared rank is `SubscriptOutOfBounds` (the rank rule of the previous slice). An unassigned declared symbol is still a bind-time `unbound_symbol`. No KISS vector covers this: the tests (4 new) are written from the clause text and are this crate's own. Verified with `cargo test -p fireline-contract --locked`, workspace clippy `-D warnings`, fmt and doc `-D warnings`. Draft, unfrozen: expect rework.

— lane: fireline

## [0.0.30] — patent sweep, first pass, for `fireline-classify`

`docs/PATENT-SWEEP.md` gains an addendum for `fireline-classify` 0.1.0 (the MX element dtypes `f4e2m1`, `f6e2m3`, `f6e3m2`, their packing and the never-an-accumulator rule), on the PM's task: five ideas, three queries, four patents read (NVIDIA US 2024/0160406 A1, Matx US 12,632,219 B2, NVIDIA US 2025/0291873 A1, Intel US 8,280,936 B2), all read as clear (none reads on a claim). It records provenance with the licence READ (PM follow-up 2026-11-13): the value rule and constants come from the OCP Microscaling Formats Specification v1.0 (format numbers and a formula only, no text or code; v1.1 read and its three element tables are identical); the 6-bit packing is the Unpopped lane's convention (neither OCP version specifies packing); the Open Web Foundation Modified Final Specification Agreement (OWFa 1.0) template is quoted (copyright grant 2.1, attribution 2.2, patent promise 3.1.1, licence commitment 3.2, termination 3.1.2.1, Permitted Uses 8.6, Granted Claims 8.4), the credit it asks for is added to the crate README and root docs, and the reading is that the patent promise probably does not cover this crate (it is not an implementation of all required portions of the Specification), so patent cover rests on the sweep alone; no executed copy was seen. A first pass: it does not clear the crate for publishing on its own. Documentation only; no code change.

— lane: fireline

## [0.0.29] — `fireline-contract` positional_signature, launch-scalar order and strides rule (KISS-CONTRACT 6.11-0006, 6.5-0004a/c/d, 6.5-0005, FDX V11)

New `fireline_contract::interface` module (additive): `Signature::parse` reads the Interface `positional_signature` value (6.11-0006: `(<arg_kind>, <launch_class>, <arg_name>, <type_token>, <dtype>, <array_len_kind>)`, the `idesc` index descriptor with its `<rank>@<binding>` slot) and checks the pinned launch-scalar class order, grouping and operand order (6.5-0004a, -0004c, -0004d) and that an `idx_extents{i}` follows the descriptor that binds it (6.5-0013); `Signature::check_strides(operands, fully_packed)` is the V11 rule (6.5-0005: a cell that is not fully packed carries `strides{i}` for every operand; a fully packed one carries none, class 2 being present exactly when the cell is not fully packed); `Signature::vocabulary()` returns the contract's own launch-scalar symbol set (6.5-0004a). Typed `SignatureError` (non-exhaustive). **No vectors:** KISS's `contract_vectors.json` has an empty signature in its golden document and nothing for these clauses (kiss, 2026-11-13), so the tests are written from the clause text and are this crate's own; two readings are this crate's choice and are documented (operand pointers are accepted anywhere among the scalars; canonical operand order is ascending `{i}`). Not here: evaluating "fully packed" (KISS-Classify's contiguous-layout predicate, the caller's), the other Interface fields, and wiring the vocabulary into `Expr::parse`. Draft, unfrozen: expect rework. Verified with `cargo test -p fireline-contract --locked` (7 new tests), workspace clippy `-D warnings`, fmt and doc `-D warnings`.

— lane: fireline

## [0.0.28] — `fireline-contract` out-of-bounds subscript is a build-time fault when the rank is declared

Follows KISS (kiss 2026-11-12, origin/main 73c341b5): an out-of-bounds subscript is reported at **build** time, because the rank is declared by the contract and not by the launch (`Decline::SubscriptOutOfBounds`, no code name yet). New `Expr::parse_with_rank(text, rank)` rejects `sym[k]` with `k >= rank` as the new `ParseError::SubscriptOutOfBounds { symbol, index, rank }` (code `build_time`, 6.12-0002). `Expr::parse` is unchanged (no rank known), so the bind-time `subscript_out_of_range` decline remains for an expression parsed without a rank and for an environment array shorter than the declared rank. Additive apart from the new `ParseError` variant (the crate is unpublished). Verified with `cargo test -p fireline-contract --locked` (a new test covers declared-rank, rank 0, unchanged `parse`, and a short environment array), workspace clippy `-D warnings`, fmt and doc `-D warnings`. Draft, unfrozen: the decline's name is KISS's to give.

— lane: fireline

## [0.0.27] — new crate `fireline-classify` 0.1.0: MX element dtypes (KISS-CLASSIFY 6.1-0014..-0016, FDX V4)

New interface crate `fireline-classify` (PM-ruled 2026-11-12: one crate per interface; the name was verified free on crates.io and claimed at 0.0.0 by the PM). It versions by its own interface, so no root bump. Scope is CLASSIFY-6.1-0014..-0016 only: `MxElement` (`f4e2m1`, `f6e2m3`, `f6e3m2`) with the value rule (`decode`: exact in f64, no infinity, no NaN, `-0` a code of its own), the byte packing (`pack` and `unpack`: two per byte low nibble first, as `i4`/`u4`; four per three bytes least-significant bit first, `ceil(6n/8)` bytes, nonzero trailing bits declined) and `check_accumulator` (an MX element in an accumulator position is `element_dtype_as_accumulator`, KISS's `ElementDtypeAsAccumulator`, distinct from the unknown and reserved token declines). This maps FDX V4 to its KISS clauses and keeps it out of `fireline-dlpack`. Tests check the clauses' own numbers (the OCP limits they quote), the packing worked by hand, and the token and width rows of KISS `conformance/corpus/dtype_manifest.json` (origin/main 73c341b5). Not here: the other 24 dtypes, the `structure_key` grammar, float conversion into these formats (KISS-Ops/Emit), the `f8e8m0` scale operand. Draft, unfrozen: expect rework. Dependency-free. Verified with `cargo test -p fireline-classify --locked`, workspace clippy `-D warnings`, fmt, doc `-D warnings` and no example-name collision.

— lane: fireline

## [0.0.25] — `fireline-announce` device-query frames DVRQ, DVRS, DVDC (Draft-tracking)

New `fireline_announce::device` module (additive): encoders and decoders for the device-query request `DVRQ` (KISS-ANNOUNCE-6.6-0003), the device response `DVRS` with its device and accuracy records (6.6-0004, -0006, -0007, -0008) and the device decline `DVDC` (6.6-0005), sharing `FrameError` and the correlation field with `frames`. `FrameError` (non-exhaustive) gains the device-record variants. Every bound of 6.6-0004 and -0006 is checked before allocating; dtype sets must be strictly ascending, `compute_dtypes` a subset of `store_dtypes`, accuracy records strictly ascending by `(op, math_fidelity, dtype)` with a fidelity of 1 or 2 and a dtype the device computes on. The Classify dtype table is not copied: each coder takes an `is_dtype` predicate, so "a spelling of the Classify table, not reserved" (6.6-0007) is the caller's to answer. The three frames are byte-diffed against KISS `conformance/corpus/announce_vectors.json` (origin/main 73c341b5) in `tests/device.rs`. Draft, unfrozen: expect rework. Not covered: 6.6-0009 and -0010 (a consumer's pairing rules), which are not frames. Verified with `cargo test -p fireline-announce --locked`, clippy `-D warnings`, fmt and doc `-D warnings`.

— lane: fireline

## [0.0.26] — `fireline-contract` document framing (KISS-CONTRACT 6.11, FDX V1)

New `fireline_contract::document` module (additive): `parse_document` frame-checks a contract document and splits it into its seven sections, and `encode_document` frames a body, following KISS-CONTRACT-6.11-0002 (the pinned `KISC <kind> <version> len=<N> crc32=<HHHHHHHH>` header line, LF only), -0003 (inner length and CRC-32), -0003a (the 2^24 length cap, checked before any work keyed on `N`), -0003b (a CRC is not a signature) and -0004 (the seven heading lines in order), with the loud-failure rules of 6.1-0002, -0003 and -0004 and 6.1-0008 (the supported `contract_version` set is declared by the reader, never inferred from an order). Typed `DocumentError` with KISS's stable category tags (`wire_tag`). The golden document and all 13 single-fault decline vectors of KISS `conformance/corpus/contract_vectors.json` (origin/main 73c341b5) are byte-diffed in `tests/document.rs`: the golden document parses and re-frames to the same bytes, and each decline matches its category. This maps FDX V1 to its KISS clauses. Not covered: the field lines inside each section (6.11-0005 onwards), which are returned as raw bytes. Draft, unfrozen: expect rework. Verified with `cargo test -p fireline-contract --locked`, clippy `-D warnings`, fmt and doc `-D warnings`.

— lane: fireline

## [0.0.24] — patent sweep, first pass, for `fireline-contract`

`docs/PATENT-SWEEP.md` gains an addendum for `fireline-contract` (six ideas, three queries, two patents read: Fujitsu US 8,595,701 B2 and Intel US 12,242,973 B2, both read as clear). It is a first pass and does not clear the crate for publishing. Documentation only; no code change.

— lane: fireline

## [0.0.23] — `fireline-announce` message frames SAVL, CYRQ, CRSP, CDEC (Draft-tracking)

New `fireline_announce::frames` module (additive; the envelope API is untouched): encoders and decoders for the availability list `SAVL` (KISS-ANNOUNCE-6.3-0011, -0012, -0005), the contract-query request `CYRQ` (6.4-0001), the contract response `CRSP` (6.4-0004) and the decline response `CDEC` (6.4-0007), with the identity block (6.4-0011, 6.3-0013), the correlation field (6.4-0013) and the `decline_code` constants (6.4-0009). Decoders take the extent from the message alone, ignore bytes after it, check every declared length and count against the bytes left before allocating, and return a typed `FrameError` (6.2-0014..-0017). KISS-Announce is a Draft and its wire is not frozen, so expect rework. The four frames are byte-diffed against KISS `conformance/corpus/announce_vectors.json` (origin/main 73c341b5) in `tests/frames.rs`; the device-query frames DVRQ, DVRS and DVDC (6.6) are not built yet. Verified with `cargo test -p fireline-announce --locked`, clippy `-D warnings` and `cargo fmt`.

— lane: fireline

## [0.0.21] — `fireline-dlpack` clippy 1.100 `needless_range_loop` fix

Rust 1.100's clippy rejects three index loops over `a.terms` in `crates/dlpack/src/validate.rs` (the affine-term checks of the extent validator and the V17 evaluation), which failed `cargo clippy -D warnings` on every PR's CI from 2026-11-12. The loops now iterate the slices (`a.terms[..tc]`, `a.terms[tc..FDX_AFFINE_MAX_TERMS]`, `a.terms[..term_count]`), which panic on exactly the inputs the indexing did and preserve the order of checks and errors. No behaviour change. Verified with `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test -p fireline-dlpack --locked` (96 unit tests pass) on rustc 1.100.0.

— lane: fireline

## [0.0.20] — `fireline-contract` constant divisors are a build-time fault

Tracks KISS#800 (CONTRACT-6.12-0007, -0008, origin/main@73c341b5). `division_by_zero` and `ceil_div_divisor` are now ratified codes and stay bind-time declines only when the divisor names a launch-scalar symbol. A divisor with no symbol that is zero (`/`) or not positive (`ceil_div`), such as `n / 0` or `ceil_div(8, 0)`, now fails `Expr::parse` with the new `ParseError::ConstantDivisor` (code `build_time`) instead of declining at bind time. `subscript_out_of_range` is still unnamed by the Draft and stays a bind-time decline here (kiss reports it at build time; the rank is only known from the environment). Verified with `cargo test -p fireline-contract --locked` (8 integration tests and the doctest pass).

— lane: fireline

## [0.0.19] — fireline-contract 0.1.0 (first slice, Draft-tracking)

New crate `fireline-contract` (crates/contract, 0.1.0, its own `[[interface]]` entry): parse a Dispatch expression (KISS-CONTRACT-6.6-0006) and bind it against a launch environment with the typed declines of 6.12-0001..-0006 and the division rules of 6.6-0009. Follows the KISS Draft at `origin/main` `2d7f20e` on CireSnave's 2026-11-12 ruling ("working toward the draft version is the best we have. Proceed."); expect rework when it moves. Decline codes the Draft does not name (`division_by_zero`, `ceil_div_divisor`, `subscript_out_of_range`) are this crate's choice and marked so. Not in this slice: wire frames, the mapped FDX rows V1/V4/V10/V11, V3/V5/V6/V8/V9/V12/V13/V18..V21. Verified: 8 clause tests plus the doctest and the hello world pass; clippy `-D warnings`, fmt, doc and `build --all-targets` (no `collision`) are clean. **Patent sweep for this crate is not done** (unread is never "clear"); not for publishing until it is.

## [0.0.18] — CI pin

CI only: the advisory `portfolio` job now calls coderipper `portfolio.yml` at 33cc3b7 (coderipper#307), which installs CodeRipper 0.43.49 (read back: `CODERIPPER_VERSION: 0.43.49` at that SHA, 0.43.49 on crates.io). No crate change.

## [0.0.17] - 2026-11-12

- Tooling only: adopt the PM's changelog-fragment kit (`tools/stamp-version.py`, `tools/check-fragment.py`, `.github/workflows/changelog-fragment.yml`, `changelog.d/README.md`). From here a PR carries one `changelog.d/<topic>.md` fragment and no version edit; the PM stamps the number at merge. Verified: a throwaway fragment and `stamp-version.py 99.99.99 --dry-run` listed `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md` (the 0.1.x interface crates are not touched). No crate change. The root version here is provisional.

## [0.0.16] - 2026-11-11

- CI only: the advisory `portfolio` job now calls coderipper `portfolio.yml` at 4bcf55e (coderipper#303), which installs CodeRipper 0.43.41; the old pin installed 0.10.x and predates `[[interface]]`. No crate change. The root version here is the PM's stamp.

## [0.0.15] - 2026-11-09

- Docs only: `docs/EXTRACTION-PLAN.md` sections 9, 10 and 12 follow CireSnave's 2026-11-09 clarification of the seam (FireLine owns the seam definitions; the two sides may talk directly; a run-time hop only where it is the best design) and the board 395 rulings (providers in their own projects, Fuel's built-in CPU path stays, first proof CPU `gemm` then Vulkan then AOCL, KISS owns the standards). The FDX spec-home question is closed: FDX is phased out for a KISS standard, with a retirement row for `fireline-dlpack`. The root version here is provisional.

## [0.0.14] - 2026-11-09

- `.coderipper.toml` declares the four interface crates (`fireline-announce`, `-grammar`, `-synth`, `-dlpack`) with `[[interface]]`, so CodeRipper's version-consistency check (per-interface mode, coderipper#278, with the 0.0.z fix in #288) no longer reports them against the project number. No crate change. The root version here is provisional.

## [0.0.13] - 2026-11-09

- Lockfile only: `syn` 3.0.9 to 3.0.10 (CodeRipper dependency-freshness). No crate change. The root version here is provisional.

## [0.0.12] - 2026-11-08

- Publish-metadata fixes (PM): `rust-version = "1.88"` on `fireline-announce`, `fireline-grammar` and `fireline-synth`, and `categories` on `fireline-synth`; the three crates go 0.1.0 to 0.1.1 (metadata only, no code change). 0.1.0 of all three is on crates.io. The root version here is provisional; the PM restamps at the gate.

## [0.0.11] - 2026-11-07

- New crate `fireline-dlpack` 0.1.0, **unpublished by decision** (`publish = false`): FDX, the DLPack extension (C-ABI structs, codes, sidecar, V-numbered validators, the co-maintained C header), moved from Fuel's `fuel-ir/src/dlpack`. It implements FDX only, not the final quantisation sidecar. Patent section added to `docs/PATENT-SWEEP.md`. The root version here is provisional; the crate versions by its own interface.

## [0.0.10] - 2026-11-07

- Publishing prep for the wave-1 crates: `publish = false` is removed from `fireline-announce`, `fireline-grammar` and `fireline-synth`, `cargo package` verifies all three together, and `docs/PUBLISHING.md` has the checked order and commands. Nothing is published; that waits on CireSnave (board 398) and the PM. The root version here is provisional.

## [0.0.9] - 2026-11-07

- New crate `fireline-synth` 0.1.0 (not published): the kernel-seam JIT-on-request envelope, the `Synthesizer` trait and the `JitRequest`, `JitBudget`, `JitResponse`, `SynthArtifact` and `LinkEntry` types, moved from Fuel's `fuel-kernel-seam`. It depends on `fireline-grammar ~0.1` and `unpopped-vocab 0.43.2`. The root version here is provisional; the crate versions by its own interface.

## [0.0.8] - 2026-11-07

- New crate `fireline-grammar` 0.1.0 (not published): the kernel-seam region grammar (`OpTag`, `OpAttrs` with canonical bytes, `RegionKey`, `PatternNode`, the shape-expression codec), moved from Fuel's `fuel-kernel-seam-types` with a guard that keeps `PatternNode` a closed enum. The root version here is provisional; the crate versions by its own interface.

## [0.0.7] - 2026-11-07

- New crate `fireline-announce` 0.1.0 (not published): the kernel-seam handshake, the frozen 56-byte `SeamHello`, capability bits and role-aware negotiation, merged from Fuel's `fuel-kernel-seam-announce` and baracuda's `baracuda-seam`. The root version here is provisional; the crate versions by its own interface.

## [0.0.6] - 2026-11-07

- Patent sweep addendum (ideas 4 and 11 searched, two more patents read), plan section 12 (`fireline-dlpack` whole-tree findings and the open FDX-spec-home decision), and the lane HANDOFF. Docs only.

## [0.0.5] - 2026-11-07

- Tilde lint: `[patch]` tables are scanned, untracked manifests are included, requirement versions are validated strictly, and a manifest listed but missing on disk is reported instead of aborting the run (reviewer findings on #3, each reproduced first). Tool only; nothing published.

## [0.0.4] - 2026-11-07

- Extraction plan (`docs/EXTRACTION-PLAN.md`, sections 1-11) and the lane HANDOFF.
- Patent sweep record, first pass, for `fireline-announce`, `fireline-grammar` and `fireline-synth` (`docs/PATENT-SWEEP.md`, replacing the root placeholder). It says what was not read.
- The root package and `fireline-tilde-lint` now share one `[workspace.package]` version, so they cannot drift apart (CodeRipper version-consistency); interface crates will not inherit it.

## [0.0.3] - 2026-11-07

- Workspace skeleton and `fireline-tilde-lint` (not published): fails when a manifest requires a FireLine crate with a caret, a bare version, a range or a `git` source. CI runs it on this repo; consumers run it on theirs. No FireLine crate exists yet, so nothing is published.

## [0.0.2] - 2026-11-07

- Seam inventory (`docs/SEAM-INVENTORY.md`). Docs only.

## [0.0.1] - 2026-10-28

- HANDOFF for the new FireLine lane. Docs only.

## [0.0.0] - 2026-10-28

- Name reserved with an empty placeholder crate.
