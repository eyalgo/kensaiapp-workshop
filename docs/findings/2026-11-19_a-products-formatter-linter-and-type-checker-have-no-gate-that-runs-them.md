# Finding — a product's formatter, linter and type checker have no gate that runs them, 2026-11-19

*Found while reading the PM's re-read of a halted tracker18 change, which raised an item on the
product's NFDR. A finding is never the repair (`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/doctrine/engineering/languages/python/quality_gates.md` § *The two gates*: Compile and
  Suite, and nothing else. The same file's § *What a product installs, when it installs one* names
  Ruff and mypy as the house defaults, with `ruff format --check` as "the gate form".
- tracker18's NFDR § 10, the three QC-62 rows (`products/tracker18/docs/nfdr.md:689-691`): their
  commands are `ruff format --check .`, `ruff check .` and a `mypy` line, all gated at "suite".

## What is wrong

1. **The packet names the tools but gives them no gate.** A product that installs Ruff and mypy, as
   the packet recommends, has only the two gates it defines. The suite runs pytest, and pytest runs
   neither tool unless a test calls it.
2. **So a record writes "suite" against a check the suite never runs.** tracker18's NFDR did this
   for all three QC-62 rows. No test under `tests/` runs Ruff or mypy. The only mentions are a pin
   check in `tests/architecture/test_pins.py`.
3. **It failed in practice.** In change `2026-11-19_build-the-copy-from-disk`, `ruff format --check .`
   reported a file the formatter would change while the suite was green (3482 passed). The
   code-integrity review caught it only because it ran the command itself and fixed the file. Its
   report: "Integrity: pass".

## Why it matters

Formatting, lint and types look gated in a product's records and aren't. Any Python product that
installs the house defaults and maps them the obvious way gets this.

## Not repaired here

The machinery owner's call. The packet could name a step that runs the installed tools, the way
tracker18's NFDR already gates a row at "`development-security`, on every change". Or the suite gate
could include them when they are installed. For tracker18, the owner answered the companion item on
2026-11-19 with "point the records", so its QC-62 rows will name a gate that runs the commands.
