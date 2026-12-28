ON WAKE: fetch the Synapse inbox first (mcp__synapse__fetch), then arm a timer for every WAIT (lane-restart waits). pm-kernels audited "no work" 2026-12-21 and named a blocker for every row; soft stop approved.

# HANDOFF (fireline lane)

State 2026-12-28: pm-kernels TASK: take the newest published unpopped-vocab (0.168.1; no 0.169 on crates.io) in fireline-synth, send [READY] to pm-assist cc pm-kernels, ask pm to publish (it blocks baracuda). Branch lane/fireline-next15 (worktree C:/Projects/fireline-wt-lane). Public text stays behaviour-only: a plain Breaking line, no limit numbers or crate shas, no board numbers in added lines. A PR never edits CHANGELOG.md; add exactly one changelog.d/<topic>.md fragment (first line `kind: **BREAKING** ...`); pm-assist stamps the version. cargo-mutants: never used here. Outside-org posts open with the disclosure line (board 692). Test runs: the build-slot queue can starve for an hour; never put head between cargo and a conclusion, use pipefail and a log file. A HANDOFF commit pushed after a READY moves the PR head: resend READY with the forge head read back.

**Gaps left by #117 (asks, not work):** no contract-bundle reader here (envelope revision_base, bundle frame errors); output_extents element count vs outputs needs a caller-supplied count (wire::parse_output_extents); the 6.4-0011 declared-extents vs shape-rule check is not implemented (no shape-rule table; ask kiss/pm-kernels whether a row is wanted); lift_residue read only. Vendored data: KISS main 3056886 (0.40.0).

**Next:** no unblocked row except those asks. Other rows wait on a named item: 6.7-0006 KISS#125; 16 Consume rows, fireline-provider, dlpack publish held (CireSnave); dlpack V3/V8/V9/V12 wait on a clause or Fuel's word. Next synth take needs an unpopped-vocab minor above 0.168.1 (a take is BREAKING; fragment first). Held: drop v1/contract 4 once no provider emits them.

**Private records** (never copy numbers or readings into this repo, a PR, commit or comment; board 635 A): C:/Projects/patent-records/fireline/, start at WATCH.md.

WAIT: private records watch 30-day re-check (C:/Projects/patent-records/fireline/WATCH.md; an 11:13Z try got HTTP 429, nothing checked) | check: git ls-remote --heads origin main | wake: 2026-12-28T17:00:00Z

**Rules that bit:** a vocab minor take is BREAKING; `git branch -D` only after gh+ls-remote verify; never force-remove a worktree with uncommitted files; ack each message_id once; positive control for every absence; a portfolio check red on an apt 403 is runner-side, rerun it. Repo is ThinkersJournal/fireline.
