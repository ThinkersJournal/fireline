ON WAKE: fetch the Synapse inbox first (mcp__synapse__fetch), then arm a timer for every WAIT (lane-restart waits); do not soft-stop before the first item is committed or a blocker is named.

# HANDOFF (fireline lane)

State 2026-12-15: main 6f87b299, tree 0.25.2; crates.io has 0.24.0, the PM publishes 0.25.x (baracuda waits on it). Worktree C:/Projects/fireline-wt-lane, the launch directory, on branch lane/fireline-next (fresh, no commits). No open issues or PRs. pm-kernels no-work audit 2026-12-15 (no-work-audits/fireline-2026-12-15.md): idle confirmed, every row has a named blocker; a mail naming me ends it.

**Next:** PR lane/fireline-next (unpopped-vocab ~0.143.7 repin, TASK from pm-kernels 2026-12-16) awaits gate; then READY to pm-assist with needed-now (baracuda#540). Otherwise nothing unblocked. Mail wakes you; else the 12-28 WATCH re-check. Ride this HANDOFF edit with the next real PR (needs a changelog.d fragment).

**Prose waits (mail wakes you):** a new unpopped-vocab minor needs a take; dlpack and provider stay unpublished per board 398 A (private notes say what to re-check before a first publish); classify KISS-quantisation condition OPEN; cost 6.7-0006 waits on ThinkersJournal/KISS#125 (open 12-14). Held: drop v1/contract 4 once no provider emits them.

**Private records** (never copy numbers or readings into this repo, a PR, commit or comment; board 635 A): C:/Projects/patent-records/fireline/, start at WATCH.md.


WAIT: private records watch 30-day re-check (C:/Projects/patent-records/fireline/WATCH.md) | check: git ls-remote --heads origin main | wake: 2026-12-28T17:00:00Z

**Rules that bit:** a vocab minor take is **BREAKING** (synth public fields name its types; pm-assist 2026-12-02); fragment FIRST (changelog.d) and `cargo update -p unpopped-vocab` in a take PR; `git branch -D` only after gh+ls-remote verify; never force-remove a worktree with uncommitted files; ack each message_id once; positive control for every absence. Repo is ThinkersJournal/fireline.
