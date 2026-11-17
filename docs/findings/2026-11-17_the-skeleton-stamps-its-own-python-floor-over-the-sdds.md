# Finding — the Python skeleton stamps the instance's floor, not the one the product's SDD names, 2026-11-17

*Found when the owner asked about tracker18's Python versions, after `stations-from-seed` logged the
mismatch as a divergence in the carry seed. A finding is never the repair
(`core/doctrine/governance/found_while_walking.md`).*

## Where

- `core/templates/skeleton-templates/python/pyproject.toml:4` (`requires-python = ">=3.13"`), with
  `target-version = "py313"` and `python_version = "3.13"` below it, and that tree's
  `README.md:79`, which cites `core/doctrine/engineering/languages/python/toolchain.md` § *The
  supported floor is Python 3.13* for the value.
- `core/launchers/product-skeleton/launcher.sh`, which copies the tree as it stands.
- tracker18's skeleton commit `b77932c` and its SDD, `products/tracker18/docs/SDD.md:294`, `:785`,
  `:799` (Python 3.11 or later).
- All at `9af27e2`.

## What is wrong

1. **The template's floor is the instance's, not a product's.** `toolchain.md`'s 3.13 floor is the
   one the instance root's own `pyproject.toml` states for `core/tools/` and its hooks. The skeleton
   template cites it as the floor for every product it frames.
2. **The skeleton does not read the SDD.** tracker18's SDD names Python 3.11 or later, carried from
   tracker17, whose carried `tests/architecture/test_pins.py` checks `requires-python == ">=3.11"`.
   The skeleton wrote `>=3.13`, `py313` and `3.13` anyway, eight minutes after the SDD and the
   constraint set had settled.
3. **The first change pays for it.** The carry seed's route cut had to log the divergence and widen
   its first station to rewrite the floor, the Ruff target and the mypy version, or the carried
   test fails at the seal.

## Why it matters

Any product whose settled design names a Python floor other than 3.13 starts with a frame that
contradicts its own design, and the contradiction is found only when a route is cut or a test
fails. The frame is meant to be the one part of a new product that needs no correcting.

## Not repaired here

The choice is the machinery owner's. The skeleton launcher could take the floor from the SDD (or
the card) and write it into the three places the template sets it. Or the template could carry a
placeholder that the skeleton refuses to leave unfilled.
