# Finding — a card change a settled NFDR names has no next move that starts it, 2026-11-19

*Found while the Principal PM answered tracker18's retired seed
`2026-11-19_behave-readme-scenarios-build-their-own-copy`. A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## Where

- tracker18's NFDR, version 14, § 10's preamble (`products/tracker18/docs/nfdr.md:626-630`): the three
  QC-62 rows (formatting, lint, types) are now gated at the project card's `Test command:`, and
  "`product-card` writes the card's `Test command:` from this document's gates, and until it writes a
  row's command into it, nothing runs that row."
- tracker18's project card (`system/projects/tracker18/project.md:10`): its `Test command:` still runs
  `pytest products/tracker18/tests/` alone. The card was last written at 3ccd947d, before version 14.
- `nemawashi-refine`'s prompt, § *Name what comes next*: the kinds of next move are closed, and none
  of them is a `product-card` run. `shukuba-refine` and the companion sweep name none either.

## What is wrong

1. **The record says the gate exists only after a run that nothing schedules.** The sweep that folded
   the owner's "point the records" answer (e0a2cd92) settled the NFDR and stopped there. No step after
   it starts `product-card`, so the card stays as it was.
2. **So the three QC-62 checks still run nowhere.** This is the gap
   `docs/findings/2026-11-19_a-products-formatter-linter-and-type-checker-have-no-gate-that-runs-them.md`
   recorded. The NFDR now points at a gate that will run them, but the card has not been rewritten to
   include them.
3. **The refine cannot name the move.** A `product-card` run is the Principal PM's, but it is not a
   journey move and has no row in the closed list. A report that wrote it into `## Next moves` would
   hand the queue a command it does not accept.

## Why it matters

Whenever a sweep settles a record that only `product-card` carries onto the card, the card goes stale
and no move says so. A seal then passes on a gate the records say is stricter than it is.

## Not repaired here

This is for whoever owns the machinery to decide. One fix is a next-move kind for a card re-run, owed
when a settled record changes what the card's `Test command:` or `Behave:` line has to say. Another is
for the sweep to start `product-card` after it folds such a change. For tracker18, the owner can start
the re-run with `<CORE>/launchers/product-card/launcher.sh tracker18`. It also runs `product-skeleton`
on the card it writes.
