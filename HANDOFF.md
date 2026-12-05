ON WAKE: fetch the Synapse inbox first (mcp__synapse__fetch); do not soft-stop before the first item is committed or a blocker is named.

# HANDOFF (fireline lane)

State 2026-12-05: 0.18.0 published and tagged `v0.18.0` (main cb84b2f8). dlpack unpublished.

**In flight:** PR from `lane/fireline-1205b` (unpopped-vocab ~0.75, BREAKING; TASK from pm-kernels 12-05; baracuda then fuel wait). [READY] to pm-assist cc pm-kernels; after merge delete the branch (gh + ls-remote verify) and start a fresh one in C:/Projects/fireline-wt-lane. KISS#125 open.

**Prose waits (mail wakes you):** a new unpopped-vocab minor needs a take; dlpack and provider unpublished per 398 A (ruled 2026-11-08: re-check USPTO record of US 2023/0025245 A1 and read any grant before first publish); classify KISS-quantisation condition OPEN; cost 6.7-0006 waits on ThinkersJournal/KISS#125 (open 2026-12-03); '245 amended claims re-read on a Patent Center/Espacenet answer or a grant. Held: drop v1/contract 4 once no provider emits them.

**Patent watch (last check 2026-11-28):** US 2026/0147493 A1, US 2026/0079847 A1, US 2025/0181351 A1 all Pending, outside as read, never "clear" (detail: docs/PATENT-SWEEP.md). Re-check on a grant notice or at the WAIT below; public Google Patents fetch, positive control US 8,547,385 B2 shows granted.

WAIT: the vocab ~0.75 PR is merged, then published (check gh pr list --head lane/fireline-1205b --state all; cargo search fireline-synth) | check: git ls-remote --heads origin main | wake: 2026-12-06T17:00:00Z
WAIT: patent watch 30-day re-check of the three pending applications | check: git ls-remote --heads origin main | wake: 2026-12-28T17:00:00Z

**Rules that bit:** a vocab minor take is **BREAKING** (synth public fields name its types; pm-assist 2026-12-02); fragment FIRST (changelog.d) and `cargo update -p unpopped-vocab` in a take PR; `git branch -D` only after gh+ls-remote verify; never force-remove a worktree with uncommitted files; ack each message_id once; positive control for every absence. Repo is ThinkersJournal/fireline.
