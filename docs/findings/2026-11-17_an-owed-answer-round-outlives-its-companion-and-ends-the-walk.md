# Finding — an owed answer round outlives its companion, and its empty run ends the walk, 2026-11-17

*Found when tracker18's `product-docs` walk stopped right after its FDR settled, with the ADR and the
NFDR still ahead. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/tools/chain.py`, `_advance` and `_run_owed_item` (`:1799-1890`), and `_step`'s
  `produced_nothing` branch (`:1606-1627`).
- `core/launchers/companion-self-answer/launcher.sh` (`:428-432`), which reports a missing companion
  and launches anyway.
- The SDD's second self-answer report, `products/tracker18/docs/trail/sdd/self_answer-2.md`
  § *Launchers owed* (`:102-105`).
- All at `96f2e86`.

## What is wrong

1. **An owed answer round was queued while its companion stood.** The SDD's second answer round
   appended one item to the FDR's open-issues file (`9b76055`) and owed
   `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 FDR` for it
   (`self_answer-2.md:105`). The companion was on disk then, so the item was right when written.
2. **The FDR settled before the queue reached it.** The same queue held a `product-fdr` run, owed
   earlier by the FDR's own first answer round (`trail/fdr/self_answer-1.md:124`). That run folded
   the appended item along with the rest, settled the FDR at version 2 and moved the companion to
   `trail/fdr/cycle-1.md` (`96f2e86`, 15:54:31). Its watcher said "FDR v2 settled — nothing
   pending."
3. **The engine launched the owed round anyway.** `_run_owed_item` validates the command and
   launches it. Nothing re-reads the disk to ask whether the companion it answers still exists,
   although `_run_document` does that for every spine document. The launcher printed "Companion:
   absent — … (the skill halts without one)" and launched regardless (`chain-tracker18.log`, the
   last `companion-self-answer` launch, 14:54:49 UTC).
4. **The empty run read as a breakdown.** The round had nothing to answer and wrote no report. The
   watcher handed back `produced_nothing`, and `_step` ended the walk: `ended: machinery`,
   "the launched run produced nothing — not evidence this document is settled", at FDR. The ADR
   and the NFDR were never launched.

## Why it matters

Answer rounds on two documents that feed each other (here the SDD and the FDR) owe each other runs
as a matter of course. Any time a producer settles a document while an answer round for it waits in
the queue, the walk stops one document short and calls a settled document a machinery failure. The
owner finds the instance idle and has to restart a walk that had nothing wrong with it.

## Not repaired here

Three places could hold the repair, and the choice is the machinery owner's. The engine could
re-read the companion before running an owed answer item and drop the item when it is gone, as it
already does for a spine document. The answer launcher could exit without launching when the
companion is absent, in a way the engine reads as "nothing to do". Or the engine could read
`produced_nothing` after an answer launch against an absent companion as settled rather than
machinery.

Related: `docs/findings/2026-11-17_the-card-runs-before-the-foundation-and-ends-the-walk.md`, the
same shape with a different owed item.
