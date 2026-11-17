# Finding — build-idea cannot start from a seed retired with no change unit behind it, 2026-11-17

*Found when the owner asked whether `build-idea` would carry tracker18 from its settled definition to
its first route. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/tools/build_idea.py`, `_plan` (`:788-800`) and `_retired_plan` (`:877`).
- `core/launchers/build-idea/launcher.sh` at version 2.11.0, § *HOW TO STOP IT, AND WHERE IT STARTS
  AGAIN*.
- tracker18's nemawashi-refine report,
  `system/projects/tracker18/docs/nemawashi-refine/2026-11-17_define-the-product_report.md`
  § *Next moves* (`:10-14`).
- All at `9af27e2`.

## What is wrong

1. **The queue's only way in is a sealed unit.** `_plan` takes the unit key from the caller or from
   the PM context's sealed unit, and with neither it refuses: "no sealed unit to run for tracker18:
   …/contexts/CONTEXT_PM.md names none. Name a unit by its key, or seal one first." A retired seed's
   nemawashi-refine report is reached only through `_retired_plan`, which needs the unit whose seed
   retired.
2. **The setup seed retires with no unit.** tracker18's setup seed routes definition documents,
   and the definition chain writes those without opening any change unit. The seed was walked by
   hand-ticks and retired by the Scrum Master (`31c120b`). The Principal PM answered it with a
   nemawashi-refine report whose three rows are kinds the engine already runs:
   `seeds-from-product-docs`, `seed-pick`, `stations-from-seed` (`build_idea.py:184-195`).
3. **So the owner types them.** `build-idea tracker18 --dry-run` refuses, and the three moves that
   take a new project from a settled definition to its first route have to be started one at a
   time, each after the one before has landed. That waiting is what the queue exists to remove.

## Why it matters

Every project set up with a definition goes through this gap exactly once, at the hand-off from
definition to building, which is where the owner is least likely to know the next command. The
loop closes by itself only after the first unit seals.

## Not repaired here

The choice is the machinery owner's. `build-idea` could start from a retired seed's nemawashi-refine
report when the project has no sealed unit. Or the definition chain's settled end could start that
queue itself, as the walk's end does after a seal.

Related: `docs/findings/2026-11-17_the-definition-chain-leaves-the-setup-seed-unwalked.md`, the
other half of the same seam between the definition chain and the journey.
