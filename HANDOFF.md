ON WAKE: fetch the Synapse inbox first (mcp__synapse__fetch); do not soft-stop before the first item is committed or a blocker is named.

# HANDOFF (fireline lane)

State 2026-12-04 ~00:35Z: main 3d7ac71 = 0.15.0, **not published** (index 0.14.3; the publish is the PM's; baracuda waits on the take). No open PR. Primary checkout at 3d7ac71.

**OPEN TASK (pm-kernels, 2026-12-04):** take unpopped-vocab 0.68 (baracuda waits). Scope fireline-synth/workspace; one PR on an open UTC slot; [READY] to pm-assist cc pm-kernels; stop after READY. **Blocked: cargo freeze** (~03:15Z); PM/pm-kernels mails the lift. Done on local branch `lane/fireline-1203` (unpushed): manifest `~0.68`, fragment `changelog.d/unpopped-vocab-068.md` (BREAKING; absorbed the ROADMAP fragment). Left after lift: re-read newest published (0.68.0 at 00:27Z; 0.68.1 may land), `cargo update -p unpopped-vocab`, check/test/clippy -D warnings/doc/fmt/tilde lint, `cargo tree -i unpopped-vocab` shows one copy, confirm no `QualOp` use, put the version and checks in the fragment, ROADMAP synth row, push, PR.

**Prose waits (mail wakes you):** a new unpopped-vocab minor needs a take; dlpack and provider unpublished per 398 A (ruled 2026-11-08: re-check USPTO record of US 2023/0025245 A1 and read any grant before first publish); classify KISS-quantisation condition OPEN; cost 6.7-0006 waits on ThinkersJournal/KISS#125 (open 2026-12-03); '245 amended claims re-read on a Patent Center/Espacenet answer or a grant. Held: drop v1/contract 4 once no provider emits them.

**Patent watch (last check 2026-11-28):** US 2026/0147493 A1, US 2026/0079847 A1, US 2025/0181351 A1 all Pending, outside as read, never "clear" (detail: docs/PATENT-SWEEP.md). Re-check on a grant notice or at the WAIT below; public Google Patents fetch, positive control US 8,547,385 B2 shows granted.

WAIT: patent watch 30-day re-check of the three pending applications | check: git ls-remote --heads origin main | wake: 2026-12-28T17:00:00Z

**Rules that bit:** a vocab minor take is **BREAKING** (synth public fields name its types; pm-assist 2026-12-02); fragment FIRST (changelog.d) and `cargo update -p unpopped-vocab` in a take PR; `git branch -D` only after gh+ls-remote verify; never force-remove a worktree with uncommitted files; ack each message_id once; positive control for every absence. Repo is ThinkersJournal/fireline.
