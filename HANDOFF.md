ON WAKE: fetch the Synapse inbox first (mcp__synapse__fetch), then arm a timer for every WAIT (lane-restart waits); do not soft-stop before the first item is committed or a blocker is named.

# HANDOFF (fireline lane)

State 2026-12-15: main 2ca041d4, tree 0.25.1 (0.25.0 took unpopped-vocab ~0.139.0, BREAKING); crates.io has 0.24.0, the PM publishes 0.25.x (baracuda waits on it). Worktree C:/Projects/fireline-wt-lane, the launch directory. No open issues or PRs. pm-kernels audit 2026-12-15 done: vendored KISS op_facts/op_decomposition/op_identity_vectors identical to KISS fe8cfed.

**Next:** after #100 merges, delete the branch and start a fresh one.

**Prose waits (mail wakes you):** a new unpopped-vocab minor needs a take; dlpack and provider stay unpublished per board 398 A (private notes say what to re-check before a first publish); classify KISS-quantisation condition OPEN; cost 6.7-0006 waits on ThinkersJournal/KISS#125 (open 12-14). Held: drop v1/contract 4 once no provider emits them.

**Private records** (never copy numbers or readings into this repo, a PR, commit or comment; board 635 A): C:/Projects/patent-records/fireline/, start at WATCH.md.

WAIT: #100 merged | check: gh pr view 100 --json state,mergedAt | wake: 2026-12-14T18:00:00Z
WAIT: private records watch 30-day re-check (C:/Projects/patent-records/fireline/WATCH.md) | check: git ls-remote --heads origin main | wake: 2026-12-28T17:00:00Z

**Rules that bit:** a vocab minor take is **BREAKING** (synth public fields name its types; pm-assist 2026-12-02); fragment FIRST (changelog.d) and `cargo update -p unpopped-vocab` in a take PR; `git branch -D` only after gh+ls-remote verify; never force-remove a worktree with uncommitted files; ack each message_id once; positive control for every absence. Repo is ThinkersJournal/fireline.
