# Finding — the card's test command gates every change on a test folder no test has reached yet, 2026-11-17

*Found by tracker18's `stations-from-seed` run, which flagged it as outside its route, and acted on by
the owner. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `skills/interactive-product/.claude/skills/product-card/prompts/rich.md` § *`Test command:`*
  (`:98-118`), product-card 1.6.0.
- tracker18's card commit `7757667`, which wrote a test command running `pytest
  products/tracker18/tests/` and then, as a second run, `pytest products/tracker18/tests/e2e/`.
- `products/tracker18/tests/e2e/`, which the skeleton (`b77932c`) placed holding only `.gitkeep`.
- All at `9af27e2`.

## What is wrong

1. **The command is derived from the settled design, not from what exists.** The prompt derives the
   gate from the NFDR's quality gates, and tracker18's NFDR names `pytest tests/e2e/` as layer 5
   (`products/tracker18/docs/nfdr.md:451`, `:537`). The card wrote that run into the gate while the
   product held no code and the folder held no test.
2. **A run over an empty folder fails.** pytest exits 5, "no tests collected", for a run that
   collects nothing. The seal runs the card's command (`tobiishi-seal` Step 1a), so every change
   before the four-browser seed adds its tests would fail the gate whatever it did.
3. **Nothing in the definition chain or the card run noticed.** The route cut found it, as an aside.
   The owner had the run taken out by hand (the card commit after `5f5e85f`). The prompt's own rule
   to leave a command the settled set "still supports" byte for byte suggests a later card run may
   put it back.

## Why it matters

A product whose design names a test layer that later work builds gets a gate that fails its first
changes for a reason unrelated to them. The failure would read as the change's, at the seal, the
costliest place to find it.

## Not repaired here

The choice is the machinery owner's. The card could write only the runs whose folders hold tests and
name the others as owed to the work that adds them. Or the gate could treat a run that collects
nothing in a folder holding only a placeholder as not yet owed, rather than failed.
