ON WAKE: fetch the Synapse inbox first (mcp__synapse__fetch); do not soft-stop before the first item is committed or a blocker is named.

# HANDOFF (fireline lane)

State 2026-12-12: fireline#98 (vocab ~0.116.8, BREAKING) merged as 6840cea6, stamped 0.22.0. PM publishes; crates.io showed 0.21.0 at 12:16Z. Once 0.22.0 is published (and tagged v0.22.0), send baracuda the version. Work branch `lane/fireline-1213` in C:/Projects/fireline-wt-lane (worktree kept: launch directory). No open PR.

**Prose waits (mail wakes you):** a new unpopped-vocab minor needs a take (taken: ~0.116.8 in #98); dlpack and provider unpublished per 398 A (ruled 2026-11-08: re-check USPTO record of US 2023/0025245 A1 and read any grant before first publish); classify KISS-quantisation condition OPEN; cost 6.7-0006 waits on ThinkersJournal/KISS#125 (open 12-10); '245 amended claims re-read on a Patent Center/Espacenet answer or a grant. Held: drop v1/contract 4 once no provider emits them.

**Patent watch (last check 2026-11-28):** US 2026/0147493 A1, US 2026/0079847 A1, US 2025/0181351 A1 all Pending, outside as read, never "clear" (detail: docs/PATENT-SWEEP.md). Re-check on a grant notice or at the WAIT below; public Google Patents fetch, positive control US 8,547,385 B2 shows granted.

WAIT: fireline 0.22.0 published, then tell baracuda | check: git ls-remote --tags origin v0.22.0 | wake: 2026-12-12T14:00:00Z

WAIT: patent watch 30-day re-check of the three pending applications | check: git ls-remote --heads origin main | wake: 2026-12-28T17:00:00Z

**Owed row (pm-kernels 12-05):** patent-sweep descriptions stays scheduled, ranked low, not to be run now (ROADMAP note merged in #96).

**Rules that bit:** a vocab minor take is **BREAKING** (synth public fields name its types; pm-assist 2026-12-02); fragment FIRST (changelog.d) and `cargo update -p unpopped-vocab` in a take PR; `git branch -D` only after gh+ls-remote verify; never force-remove a worktree with uncommitted files; ack each message_id once; positive control for every absence. Repo is ThinkersJournal/fireline.
