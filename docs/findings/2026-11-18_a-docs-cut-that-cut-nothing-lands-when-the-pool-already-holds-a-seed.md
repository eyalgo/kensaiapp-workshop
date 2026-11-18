# Finding — a docs cut that cut nothing counts as landed when the pool already holds a seed, 2026-11-18

*Found while checking why tracker18's build-idea queue ended "done" with no seeds cut from the
product's documents. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/tools/build_idea.py`, `_NOT_LANDED[Landed.DOCS_CUT]` and the fact `_landed` checks for it:
  "no candidate sits in unpicked/ for the pick to take".
- `_KEPT_ON_RESUME`, which keeps a `landed` row as it is when the queue resumes.

## What is wrong

1. **The landed fact for a docs cut asks the wrong question.** It asks whether `unpicked/` holds any
   candidate, not whether this run cut one. A pool that already held seeds passes it whatever the
   run did.
2. **On tracker18 the cut cut nothing.** Row 6, `seeds-from-product-docs tracker18`, ran at 20:11
   local. It stopped before writing any seed, because the NFDR was still Draft with its companion
   standing. Its final message: "The cut stopped before writing any seeds … I made no files, no
   commits and no moves." It made no commit and wrote no report. The pool already held four
   candidates, so the queue recorded the row `landed`.
3. **The resume kept the false landing.** After the owner answered and the records settled (`52f774e`),
   the resumed queue re-ran only rows it had not landed. The docs cut was not re-run. The queue picked
   an existing candidate (`30bac48`), cut its route (`8771108`) and ended "done — every row ran or was
   named". The seven SDD slices the refine report said were owed a cut were still uncut.

## Why it matters

The queue reports done while the move that a whole row exists for never happened. The owner reads
"done" and finds out only by checking the pool by hand. Any project whose pool is not empty when a
docs cut halts gets this.

## Not repaired here

The machinery owner's choice. The landed fact could ask for a commit made by the run, or for the
cut's report under `system/projects/<project>/docs/seeds-from-product-docs/`. A cut that halts on an
unsettled input could also end its row `halted` rather than `finished`, so the row re-runs once the
input settles.

Repaired by hand for tracker18: the cut was launched again at 22:29 local, after the records settled.
