# Finding — an answer round that leaves its item for the owner still owes the producer, and the walk loops, 2026-11-17

*Found when tracker18's `product-docs` walk ended on the architecture companion. A finding is never
the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `companion-self-answer`, its § *Launchers owed* in a round that answered nothing, as written in
  `products/tracker18/docs/trail/architecture/` (the second and third rounds' reports; the watch
  messages quote them).
- `core/tools/chain.py`, the owed-set drain and `_step`'s `produced_nothing` branch.
- All at `9fba6bc`.

## What is wrong

1. **A round that answers nothing still owes a producer run.** The architecture companion held one
   item, 1.1, that the answering seat left for the owner. Two later answer rounds each read it,
   answered 0 of 1, and still owed
   `<CORE>/launchers/skill/launcher.sh product-architecture tracker18` (watch logs of 17:06:57 and
   17:13:16 UTC: "0 of 1 items answered; 1 left for you. Owed a run: … nfdr.md — … product-architecture").
2. **The producer had nothing to fold, and its empty run read as a breakdown.** The
   `product-architecture` run started at 17:10:40 UTC committed nothing (its watcher: "the run
   committed nothing — it may have stopped"). The walk logged it as "NFDR — machinery (the launched
   run produced nothing — not evidence this document is settled)".
3. **The walk went round again.** It did not stop there. Because the companion still stood, it
   launched another answer round on the same unanswered item, which again answered nothing and
   again owed the producer, until the round cap ended the walk `could_not_be_settled`. Between the
   first time the item was left for the owner (16:55:12 UTC) and the end, the walk ran two answer
   rounds and two producer runs that could change nothing.

## Why it matters

Every run in that loop costs a full model session and produces no change, and one of them is
reported to the owner as a machinery failure that never happened. The owner's message arrives late
and carries a false alarm beside the one real question. Any item a round leaves for the owner sets
this off.

## Not repaired here

The choice is the machinery owner's. An answer round that answered nothing could owe no producer
run. The engine could end the walk `left_for_the_owner` as soon as a round answers nothing and
leaves items for the owner. Or the engine could read a producer's `produced_nothing`, with a
companion that holds only owner items, as "waiting on the owner" rather than machinery.

Related: `docs/findings/2026-11-17_an-owed-answer-round-outlives-its-companion-and-ends-the-walk.md`,
the same false machinery end reached from a stale owed item.
