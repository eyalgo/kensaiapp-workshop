# Deferred Decisions — measurement-seams

What this change held back, for `shukuba-refine` to place after the unit lands.

---

## `main`'s measurement defaults — packet departure, handed on by development-implementation (2026-11-18)
**Packet line:** `<CORE>/doctrine/engineering/languages/python/conventions.md:141-142` — "**a default on a collaborator is what this rule forbids**", the end of the bullet that opens "**Several collaborators arrive keyword-only, and none carries a default.**"
**Code:** `products/tracker18/tests/timed_run.py:1825-1840`, the 16 keyword-only inputs of `main`, each defaulting to the harness's real measurement.
**Why not this change:** `change_spec.md` CP-439 and CP-440 require `main` to accept each measurement as an input and to run the real one when it is left out, so `main()`, `main(directory)` and `main(directory, timer)` behave as at the base and `python3 tests/timed_run.py` is unchanged. A `main` with no defaults cannot meet them, and the spec owns behaviour. The design reads `main` as the harness's composition root (`change_design.md` Architect Review Notes, "Packet check"). The packet clause states no such exception, so the departure is recorded here. The eight block runners meet the clause: their collaborators are keyword-only and none has a default.
**Owner:** none — for shukuba-refine
**Status:** open
