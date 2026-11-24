# Finding — a red-suite halt the refine keeps has no way back into the walk, 2026-11-24

*Found by the PM's `shukuba-refine` of tracker18's halted change
`2026-11-23_webkit-start-press-and-date-field`. A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/tools/chain_development.py`, `DevelopmentChain._key_and_entry`: for every step from
  `resume_index` up to the disk's entry it calls `_bad_verdict`. A bad verdict other than
  `integrity-stopped` with deferrals, or QA's refused red, raises
  `ChainRefused("stopped at <step>: <reason>")`.
- `DiskReader.entry_step`: the closing marker commit counts as the implementation step's evidence,
  so a red marker makes `code-integrity` the entry and `implementation` a skipped step whose
  verdict is `red-suite`.
- `core/../skills/pm/.claude/skills/shukuba-refine/prompts/rich.md` § *The six moves*, move 6:
  "A halt that needs only a fix or a re-run is not a drop, unless one of the four holds too."

## What is wrong

1. **The refine may not drop the unit, and the walk will not take it back.** The unit's closing
   commit `92e69c30` reads `Suite: red`. The walk's one `dependency-repair` found nothing to repair,
   and the walk halted `stopped at implementation: red-suite`. The refine found that the unit needs
   a fix: one carried test still fails on its date field. None of move 6's four conditions holds,
   so the refine kept the unit open. As the code above reads, a new walk on the same unit raises
   the same refusal before it launches anything, because the red marker is still the branch's
   latest developer close.
2. **Nothing in the walk restarts the developer on that unit.** The re-entries read in the engine
   are the developer's re-close after `integrity-stopped` with declared deferrals, QA's re-run, the
   integrity re-run a relabel owes, and the records-owed re-entry at `specs`. A red that is the change's own, and not `main`'s, has none
   of them. The only automated way on is a drop. The refine's rules forbid the drop when the halt
   needs only a fix.
3. **So the route stops on a person.** Someone has to run the developer step on the unit's worktree
   by hand, or decide to drop it against the refine's rule, before the walk can go on.

## Not checked

The walk was not started to watch it refuse. The refusal is read off the code at the pin the
halted walk ran on, not run.

## Not repaired here

The machinery owner's call. Two ways to resolve it: give the walk a re-entry at `implementation`
for a `red-suite` the refine keeps, with the refine's measured cause handed to the developer, or
let move 6 drop a unit whose red the walk cannot re-enter.
