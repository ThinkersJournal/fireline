ON WAKE: fetch the Synapse inbox first (mcp__synapse__fetch); do not soft-stop before the first item is committed or a blocker is named.

# HANDOFF (fireline lane)

State 2026-12-13: #99 merged (34271be7, 0.23.0; publish is the PM's, asked as needed-now; baracuda waits on the crate). Branch `lane/fireline-next-1213` (worktree C:/Projects/fireline-wt-lane, the launch directory) is pushed with the KISS dtype re-vendor (38 tokens) and its fragment, no PR yet (one PR per day).

**Next, unblocked:** diff the unused KISS corpus files against our readers, `conformance/corpus/bind_vectors.json` (contract bind-time evaluator) first, then `grammar_vectors.json` (fireline-grammar); then see which of opattrs_value_vectors, opattrs_vectors, packed_reduction_vectors, atomic_add_band_vectors, structure_key_derivation_vectors apply. Commit on this branch.

**Prose waits (mail wakes you):** a new unpopped-vocab minor needs a take; dlpack and provider stay unpublished per board 398 A (private notes say what to re-check before a first publish); classify KISS-quantisation condition OPEN; cost 6.7-0006 waits on ThinkersJournal/KISS#125 (open 12-13). Held: drop v1/contract 4 once no provider emits them.

**Private records** (never copy numbers or readings into this repo, a PR, commit or comment; board 635 A): C:/Projects/patent-records/fireline/, start at WATCH.md.

WAIT: open the PR for lane/fireline-next-1213 (fragment present; then READY to pm-assist cc pm-kernels) | check: git ls-remote --heads origin lane/fireline-next-1213 | wake: 2026-12-14T12:00:00Z
WAIT: private records watch 30-day re-check (C:/Projects/patent-records/fireline/WATCH.md) | check: git ls-remote --heads origin main | wake: 2026-12-28T17:00:00Z

**Rules that bit:** a vocab minor take is **BREAKING** (synth public fields name its types; pm-assist 2026-12-02); fragment FIRST (changelog.d) and `cargo update -p unpopped-vocab` in a take PR; `git branch -D` only after gh+ls-remote verify; never force-remove a worktree with uncommitted files; ack each message_id once; positive control for every absence. Repo is ThinkersJournal/fireline.
