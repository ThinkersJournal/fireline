ON WAKE: fetch the Synapse inbox first (mcp__synapse__fetch); do not soft-stop before the first item is committed or a blocker is named.

# HANDOFF (fireline lane)

State 2026-12-10T03:01Z: fireline#96 (vocab ~0.87, BREAKING) merged as 0.20.0, main 26b89ff3; old branch deleted. 0.20.0 NOT yet on crates.io (`cargo search fireline` = 0.19.0); the PM publishes. Work branch: `lane/fireline-1209` in C:/Projects/fireline-wt-lane (worktree kept: it is the lane's launch directory). No open PR, no open fireline issue, no unblocked row.

**Prose waits (mail wakes you):** a new unpopped-vocab minor needs a take (crates.io = 0.87.0 on 12-10); dlpack and provider unpublished per 398 A (ruled 2026-11-08: re-check USPTO record of US 2023/0025245 A1 and read any grant before first publish); classify KISS-quantisation condition OPEN; cost 6.7-0006 waits on ThinkersJournal/KISS#125 (open 12-10); '245 amended claims re-read on a Patent Center/Espacenet answer or a grant. Held: drop v1/contract 4 once no provider emits them.

**Patent watch (last check 2026-11-28):** US 2026/0147493 A1, US 2026/0079847 A1, US 2025/0181351 A1 all Pending, outside as read, never "clear" (detail: docs/PATENT-SWEEP.md). Re-check on a grant notice or at the WAIT below; public Google Patents fetch, positive control US 8,547,385 B2 shows granted.

WAIT: 0.20.0 published (cargo search fireline-synth) and tagged v0.20.0 on 26b89ff3; if not, ask pm-assist | check: git ls-remote --heads origin main | wake: 2026-12-10T09:00:00Z

WAIT: patent watch 30-day re-check of the three pending applications | check: git ls-remote --heads origin main | wake: 2026-12-28T17:00:00Z

**Owed row (pm-kernels 12-05):** patent-sweep descriptions stays scheduled, ranked low, not to be run now (ROADMAP note merged in #96).

**Rules that bit:** a vocab minor take is **BREAKING** (synth public fields name its types; pm-assist 2026-12-02); fragment FIRST (changelog.d) and `cargo update -p unpopped-vocab` in a take PR; `git branch -D` only after gh+ls-remote verify; never force-remove a worktree with uncommitted files; ack each message_id once; positive control for every absence. Repo is ThinkersJournal/fireline.
