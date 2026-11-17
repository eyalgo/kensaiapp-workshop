# Finding — project-setup stops at the finish line when the owner chose the full definition, 2026-11-17

*Found while setting up tracker18 through `project-setup`. A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## Where

- `skills/interactive-product/.claude/skills/project-setup/SKILL.md` at version 1.6.0, § *8. Start
  the chain* (`:225-237`) and § *9. Tell the owner what happens next* (`:239-249`), at `259c9d1`.
- `core/launchers/prd-and-finish-line/launcher.sh` at version 1.6.0, the only launcher the skill
  starts.

## What is wrong

1. **Under `Definition: full` the setup ends where a `prd-and-finish-line` setup ends.** Step 8
   starts `core/launchers/prd-and-finish-line/launcher.sh` whatever the owner chose. That launcher
   walks the spine `PRD,FINISH_LINE` and stops at the finish line by design (its header, *WHAT IT
   LAUNCHES*). For tracker18 the owner chose **Everything**, which is `--definition full`. The PRD
   settled at 08:03 (`494ec1b`) and the finish line was declared at 08:05 (`259c9d1`), and then
   nothing ran. The rest of a full definition, SRS → UXD → DESIGN → CONTENT → SDD → FDR → ADR → NFDR,
   is walked by `core/launchers/product-docs/launcher.sh`, which nothing in the skill starts or names.
2. **Step 9 tells the owner the rest "follows once this part is done" and names no way it follows.**
   The session relayed that as if the rest would start by itself. The owner waited and found the
   instance idle: "prd and finish line are finished. nothing is running."

## What the owner asks for

The owner's ruling, 2026-11-17: **the fix is not the wording.** When a project is set up with a
`full` definition, the setup offers the owner, once the finish line has settled, to go on with
`product-docs`. If the owner says yes, the walk continues into the rest of the chain. The owner is
asked; the walk does not continue on its own.

## Why it matters

The owner chose the whole definition in the interview, and the setup delivers a third of it with a
message that reads as if the rest is on its way. Under `full` the next command exists and is the
same for every project. Leaving it to the owner to find is the work a front door exists to remove.

## Not repaired here

The repair belongs to `project-setup` and possibly the launcher it starts. Two ways it could go:
the skill asks its yes/no at the confirm step and, on a yes, starts `product-docs` instead of
`prd-and-finish-line`. Or the `prd-and-finish-line` walk, run from a full-definition setup, asks at
its end. Either way, the owner's yes comes before the walk goes past the finish line.
