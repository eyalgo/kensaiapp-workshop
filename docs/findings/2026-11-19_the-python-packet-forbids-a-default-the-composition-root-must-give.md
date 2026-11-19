# Finding — the Python packet forbids a default on a collaborator that the composition root has to give, 2026-11-19

*Found while answering tracker18's retired seed `tracker18 · nemawashi ·
2026-11-18_steady-the-timed-run-tests`, whose `measurement-seams` unit recorded a packet departure no
seat could settle. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/doctrine/engineering/languages/python/conventions.md:141-142`: "**a default on a collaborator
  is what this rule forbids**", which names no exception.
- `core/doctrine/engineering/arch_defaults.md` § Composition Root (line 51): the composition root,
  "`main()` or an equivalent bootstrap module", is "the only place that wires concrete
  implementations to abstractions".

## What is wrong

1. **The two rules disagree about `main`.** The packet forbids a collaborator that defaults to its
   real implementation. The architectural default lets `main` wire the real implementations. A `main`
   that takes its collaborators as inputs, so a test can pass fakes, and that runs the real ones when
   they are left out, meets the second and breaks the first.
2. **On tracker18 the spec required exactly that shape.** `tracker18 · tobiishi ·
   2026-11-18_measurement-seams` made `main` in `products/tracker18/tests/timed_run.py` take 16
   measurements as keyword-only inputs, each defaulting to the real one (lines 1825-1840), because
   its spec (CP-439, CP-440) requires `main()` and `python3 tests/timed_run.py` to behave as before.
   The design, the integrity pass and the developer each read `main` as the composition root. The
   unit's `deferred_decisions.md` records the departure with `Owner: none`.
3. **No product document and no project route can settle it.** The rule is shared core's and binds
   every Python product.

## Why it matters

Every Python product whose `main` is both a test seam and the entry a person types meets the same
conflict, and each change that does records a departure nobody owns.

## Not repaired here

The doctrine owner's choice. Either the packet's rule gains a composition-root exception (a default
on a collaborator allowed in `main` or the bootstrap module, nowhere else), and tracker18's departure
goes away; or the rule stands, and tracker18's spec lines CP-439 and CP-440 have to move before code
can meet both. This instance's `core/` is a copy of the public KensaiApp, so the change belongs
upstream of it.
