# Finding — a gate run reported a lint pass that a fresh clone of the same commit fails, 2026-11-22

*Found by the PM's second refine of tracker18's `2026-11-21_browser-harness` change, after a fix on
`main` (`f49cea3d`) sorted two import blocks the card's lint step rejected. A finding is never the
repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- The gate tool's run of the project card's `Test command:` at the code-integrity step, as the
  change's `code-integrity-report.md` § The test evidence records it: "Ruff lint reported all checks
  passed", run after its fix, which lands in commit `1a6be090` ("code-integrity: 2026-11-21_browser-harness — green").
- The developer's closing commit `41dca142`, whose language-resolution notes say "ruff format and
  ruff check pass over the product in the closing run".

## What is wrong

1. **The same commits fail the lint step in a fresh clone.** In a clone of the instance, from
   `products/tracker18`, `uv run --locked ruff check .` (ruff 0.16.10, the product's pinned one)
   prints `Found 3 errors.` at `41dca142`, `Found 2 errors.` at `1a6be090`, at the seal `f81110af`
   and at the merge `02eb9221`, all `I001`, and `All checks passed!` at `f49cea3d`. The two left at
   the seal are `tests/integration/test_e2e_engine.py:14` and `tests/integration/test_e2e_tracker.py:13`.
2. **So the card exited 1 on `main` at its lint step, before any test ran**, from the seal until
   `f49cea3d`, while both records said the lint step passed.
3. **The cause is not known.** In the clone, ruff's debug log files both `tests.e2e.runtime` and
   `tests.e2e.failures` as first-party by a source match on the product root, so it wants them in one
   block. The committed files had `tests.e2e.runtime` among the third-party imports, which reads as
   if the run that wrote and checked them filed it as third-party. Something in the change's worktree
   or the gate tool's environment made ruff categorise it differently. This finding did not measure what.

## Why it matters

A gate that passes a step a clean checkout fails lets a change seal with the card red on `main`, and
the next station's bar that asks the card to exit 0 then fails for a reason no record names.

## Not repaired here

The machinery owner's call. Two places to look: what differs between the change worktree the gate
tool runs in and a fresh clone (an untracked file, a cache, the path the worktree sits at), and
whether the gate tool should run its formatter and linter steps in a disposable clone at the commit
under test, as `core/roles/CROSS_ROLE.md` § *Every seat* already asks of a run outside the change's
worktree.
