# Finding — the card is owed before the foundation exists, and its refusal ends the walk, 2026-11-17

*Found when tracker18's `product-docs` walk stopped right after its SDD settled. A finding is never
the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- The SDD's self-answer report, `products/tracker18/docs/trail/sdd/self_answer-1.md` § *Launchers
  owed* (`:81-85`), written by `companion-self-answer`.
- `core/tools/chain.py`, its rule that a `product-card` launch runs after every other owed item
  (module docstring, *THE SPINE AND THE OWED SET ARE TWO DIFFERENT THINGS* and *THE CYCLE*), and its
  rule that a launcher exiting non-zero is a `machinery` stop.
- `core/launchers/product-card/launcher.sh`, its card half and its skeleton half.
- All at `aba01f6`.

## What is wrong

1. **A self-answer owed the card while the foundation did not exist.** One SDD item asked for the
   project card's `Languages:` line to read `Python, JavaScript`. The answer run may not write the
   card, so it owed `<CORE>/launchers/product-card/launcher.sh tracker18` (`self_answer-1.md:24`,
   `:85`). The card is filled from the FDR, the ADR and the NFDR, and none of them existed: the walk
   was standing at the SDD, with FDR, ADR and NFDR still ahead on its spine.
2. **The card half refused, and the skeleton half ran anyway.** The card run, as the Principal PM,
   stopped before writing anything because the foundation documents are missing. The launcher then
   ran the skeleton half's dry run against a card that still had `Languages:` blank. That failed:
   "unit '' names language 'Python', which the project card does not declare", exit 1.
3. **The engine treated that exit as a breakdown and ended the walk.** The state file reads
   `ended: machinery`, `ended_reason: launcher exited 1`, with the walk at FDR. Nothing had broken:
   the card was simply asked for too early. The FDR, the ADR and the NFDR were never launched, and
   the owner found the instance idle.

## Why it matters

A walk meant to run to the end of the definition stops one document short of the foundation, every
time an SDD round touches anything the card holds, and reports it as a machinery failure. The same
can happen again on a re-run: any later self-answer that owes the card before the NFDR exists
repeats it.

## Not repaired here

Three places could hold the repair, and the choice is the machinery owner's. A self-answer could
hold the card back while the foundation is missing. The engine could keep an owed card item until
the spine has passed the NFDR. Or the card launcher could stop its skeleton half when its card half
refused, and exit in a way the engine reads as "not yet" rather than "broken".
