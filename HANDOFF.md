ON WAKE: fetch the Synapse inbox first (mcp__synapse__fetch); do not soft-stop before the first item is committed or a blocker is named.

# HANDOFF (fireline lane)

State 2026-12-06: 0.19.0 published (cargo search fireline-synth = 0.19.0) and tagged `v0.19.0` on main 1b0b69d1 (ls-remote, checked 12-06). dlpack unpublished.

**In flight:** vocab ~0.87 take (BREAKING) PR from `lane/fireline-1205c` (C:/Projects/fireline-wt-lane), [READY] to pm-assist; check `gh pr list --head lane/fireline-1205c --state all`. On merge: delete branch, start a fresh one. KISS#125 open (12-10).

**Prose waits (mail wakes you):** a new unpopped-vocab minor needs a take; dlpack and provider unpublished per 398 A (ruled 2026-11-08: re-check USPTO record of US 2023/0025245 A1 and read any grant before first publish); classify KISS-quantisation condition OPEN; cost 6.7-0006 waits on ThinkersJournal/KISS#125 (open 2026-12-03); '245 amended claims re-read on a Patent Center/Espacenet answer or a grant. Held: drop v1/contract 4 once no provider emits them.

**Patent watch (last check 2026-11-28):** US 2026/0147493 A1, US 2026/0079847 A1, US 2025/0181351 A1 all Pending, outside as read, never "clear" (detail: docs/PATENT-SWEEP.md). Re-check on a grant notice or at the WAIT below; public Google Patents fetch, positive control US 8,547,385 B2 shows granted.

WAIT: patent watch 30-day re-check of the three pending applications | check: git ls-remote --heads origin main | wake: 2026-12-28T17:00:00Z

**Owed row (pm-kernels 12-05):** patent-sweep descriptions stays scheduled, ranked low, not to be run now. The ROADMAP note is committed on this branch; it ships in the next PR, no PR for it alone.

**Rules that bit:** a vocab minor take is **BREAKING** (synth public fields name its types; pm-assist 2026-12-02); fragment FIRST (changelog.d) and `cargo update -p unpopped-vocab` in a take PR; `git branch -D` only after gh+ls-remote verify; never force-remove a worktree with uncommitted files; ack each message_id once; positive control for every absence. Repo is ThinkersJournal/fireline.
