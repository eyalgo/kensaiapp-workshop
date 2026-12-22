# Finding — nemawashi-retire halts when the instance has no Principal PM context, 2026-12-08

*Found by the owner on 2026-12-08, when ka-desk's walked setup seed was still at the seedbed root after
a retire run. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## What happened

A launched `nemawashi-retire` run for ka-desk (codex, 2026-12-08 11:48) passed every gate it has: the
Scrum Master seat, a checklist with every item ticked, no open station and no open change unit. It
then stopped before moving anything. Its closing message gave the reason: "the required
`system/contexts/CONTEXT_PPM.md` file is absent from this checkout". This instance has no
`system/contexts/` folder at all. The seed `2026-12-03_define-the-product.md` stayed at the root, and
the owner believed it retired.

## Why

The skill (`nemawashi-retire` 1.7.0) assumes the file exists, and the rest of the journey does not.

1. **Picking writes the file only when it is there.** `seed-pick` appends the pick to the Principal
   PM's context "when it has one", so an instance without that file is a normal state.
2. **Retiring covers a missing line, not a missing file.** The skill's Step 4 says "No line there →
   nothing to remove, and say so in Step 6". It says nothing about the file being absent.
3. **The commit step always names the file.** Step 5's command passes
   `--add system/contexts/CONTEXT_PPM.md` with no condition, so a run that skipped the edit would
   still name a path that does not exist.

Given a file the skill does not mention, the run halted rather than guess. That was safe, but it left
a fully walked seed unretired, with nothing on the journey to show why.

## The retire that followed

The owner ruled that a missing file reads like a missing line: nothing to remove. A Scrum Master
agent started from an interactive session retired the seed on that ruling, with the file left out of
the commit.

## Not repaired here

The skill is the development instance's. Its two siblings already show the repair. `nemawashi-unpick`
says "No file, section or line" means nothing to remove, and adds the file to its commit only when it
removed a line. `nemawashi-drop` adds it "only when Step 3 removed a line". Bringing
`nemawashi-retire`'s Step 4 and Step 5 into line with them closes the gap.
