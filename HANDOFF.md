ON WAKE: fetch the Synapse inbox first (mcp__synapse__fetch), then arm a timer for every WAIT (lane-restart waits). pm-kernels audited "no work" 2026-12-21 and named a blocker for every row; soft stop approved.

# HANDOFF (fireline lane)

State 2026-12-23: main 91d0f1f (0.30.0: synth takes unpopped-vocab ~0.157.1, #116 merged 17:56Z; pm publishes 0.30.0, I told pm and pm-kernels; baracuda waits on that publish). Branch lane/fireline-next13 (fresh at main, worktree C:/Projects/fireline-wt-lane); next12 deleted (remote gone, local -D). lane/fireline-next9 still holds an old unmerged HANDOFF commit (safe to delete once this lands). Public text stays behaviour-only: a plain Breaking line, no account of how an earlier version behaves, no limit numbers or crate shas. A PR never edits CHANGELOG.md; add exactly one changelog.d/<topic>.md fragment (first line `kind: **BREAKING** ...`), pm-assist stamps the version. Vendored vector min_over_minus_one diverges until KISS edits it (pinned in bind_vectors_tests.rs). cargo-mutants: never used here. Outside-org posts open with the disclosure line (board 692). Test runs: build-slot queue can starve for an hour; never put head between cargo and a conclusion, use pipefail and a log file.

**Next:** no unblocked row. Every row waits on a named item: 6.3-0008, lift_residue, 677 wire fields, 887 revision_base array: KISS PR on main (KISS#887 open 2026-12-23). 6.8-0002 KISS#889; 6.4-0011 KISS#891; 6.6-0006 KISS#892; retirement floor 8-0007 KISS#893; classify 6.7-0014 KISS#895; cost 6.7-0006 KISS#125. 16 Consume rows, fireline-provider, dlpack publish: held (CireSnave). dlpack V3/V8/V9/V12 wait on a clause or Fuel's word. Next synth take needs an unpopped-vocab minor above 0.157.1 (a take is BREAKING; fragment first). Held: drop v1/contract 4 once no provider emits them.

**Private records** (never copy numbers or readings into this repo, a PR, commit or comment; board 635 A): C:/Projects/patent-records/fireline/, start at WATCH.md.

WAIT: kiss PR for 677 wire fields, 887 and 684 on main (kiss mails) | check: mcp__synapse__fetch for a kiss or pm-kernels mail | wake: 2026-12-24T17:00:00Z

WAIT: KISS edits for 887/889/893/895 (pm-kernels TASK, reader pilot rerun) | check: gh issue view 887 --repo ThinkersJournal/KISS --json state | wake: 2026-12-24T17:00:00Z

WAIT: private records watch 30-day re-check (C:/Projects/patent-records/fireline/WATCH.md) | check: git ls-remote --heads origin main | wake: 2026-12-28T17:00:00Z

**Rules that bit:** a vocab minor take is BREAKING; `git branch -D` only after gh+ls-remote verify; never force-remove a worktree with uncommitted files; ack each message_id once; positive control for every absence; a portfolio check red on an apt 403 is runner-side, rerun it. Repo is ThinkersJournal/fireline.

**Held (pm-kernels NOTICES 677-wire-fields, 887-revision_base-array, lift-residue-wire-ruled, residue-binding-trigger):** when kiss mails that its PR is on main: re-vendor; reader parses `accumulation_k` (Guarantees) and `output_extents` (Interface), typed decline on a missing accumulator-keyed cell and on a count or arity mismatch; `revision_base` becomes an array of four non-empty strings without comma or LF (golden Provenance line [r0, r0, r0, r0]; reader fails on wrong count, empty element, comma or LF); a lifted region is an ascending list of 32-bit node numbers after a one-sentence node-order pin, the semantics field gains a fourth member (Breaking for readers counting semantics fields). 6.3-0008 and the lift-residue leg: vector-driven test red without each; if it produces residues, say so in the READY and name the node order, so pm-kernels can raise the residue-to-vector binding ask. A test red without each change.
