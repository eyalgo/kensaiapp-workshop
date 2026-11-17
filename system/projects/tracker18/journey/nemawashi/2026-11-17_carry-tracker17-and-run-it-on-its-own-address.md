# 根回し Nemawashi seed — carry tracker17's tracker into tracker18 and run it on its own address

## What it is

`products/tracker18/` holds only the empty frame: `main.py` returns 0, `domain/`, `application/`,
`persistence/` and `web/` do not exist, there is no `uv.lock`, and `README.md` says "The setup instructions
are not here yet" (checked 2026-11-17: `ls products/tracker18`, `ls products/tracker18/uv.lock`). After
this seed, a reader follows the written setup instructions from a fresh copy and has the carried tracker
open in the browser at `http://127.0.0.1:8018`, beside tracker17 on 8017, with its own saved data. Looks
are tracker17's; the new surface is later seeds. The work is copying tracker17's code, its rules and the
tests that go with it, and nothing imported from it (ADR-0007), then the start, the address, the lock file
and the README.

Serves the Way `show-it-real`: a stranger clones the public instance and runs a working product from
written instructions alone. Moves the finish line's second bar, Simple to set up, in full, and the first
steps of Works and Simple to read.

Divergence found while grounding, for the walker: `products/tracker18/pyproject.toml` declares
`requires-python = ">=3.13"` (and ruff/mypy at 3.13), where the SDD slice `first-board`'s artifact line and
tracker17's `pyproject.toml` say `>=3.11`. The SDD binds; the walker sets the floor to 3.11 and checks QC-59.

Divergence from the proposal (PM re-cut, 2026-11-17): `lock-and-floor` is merged into `carry-the-code`, because the carried `tests/architecture/test_pins.py` asserts exact pins, a locked `uv.lock` and `>=3.11`, so the suite the first station's bar names cannot pass without them. `setup-instructions` gains a bar that a fresh clone reaches the Projects page, which its title alone did not check. Playwright, the e2e tests and the Selenium pin are left out of the carry; the suite seed adds Selenium.

## Source

Cut from `products/tracker18/docs/SDD.md` § 6 slice `first-board` ("Delivers"; "Reached when", *Command*
and *Artifact* lines, the carried-code share only), with § 3 ("tracker17's modules carried"), and
`products/tracker18/docs/adr/0007-copy-tracker17s-code-and-import-nothing-from-it.md`,
`products/tracker18/docs/adr/0001-carry-tracker17s-decisions-and-constraints-by-reference.md`. FDR
§ *Running beside tracker17*, § *The written setup instructions*, § *Saved data*; NFDR QC-30 to QC-35,
QC-39, QC-47 to QC-59, QC-72. Code to carry: `products/tracker17/` (`domain/`, `application/`,
`persistence/`, `web/`, `errors.py`, `main.py`, `tests/`).

## Stations — dynamic checklist

- [ ] carry-the-code — tracker17's `domain/`, `application/`, `persistence/`, `web/`, `errors.py`, `main.py`, its unit, integration and architecture tests, `tests/fakes.py` and `tests/timed_run.py` copied in, nothing imported from tracker17; `ADDRESS = ("127.0.0.1", 8018)`; `requires-python = ">=3.11"` with exact pins and `uv.lock` made; `uv lock --check` and `uv run pytest tests/` exit 0, and the carried `test_pins.py` and the import test are among those passing
- [ ] own-state-and-address — start prints `http://127.0.0.1:8018` and tracker18's own saved-data location (UX-S2); a second start on the same data refused with one message; a test starts tracker17 and tracker18 in either order and finds each saved file byte-identical after the other's run (SRS AC-22)
- [ ] setup-instructions — `products/tracker18/README.md` holds every UXD UX-S1 section for the tracker as it stands, with the three-command path and the optional tracker17 note, and following it from a fresh clone reaches the Projects page at `http://127.0.0.1:8018`

## Relation to existing work

Nothing in the pool or the root; `trail/` holds only `tracker18 · nemawashi · 2026-11-17_define-the-product`,
which defined the product and built none of it. The next seed, `tracker18 · nemawashi ·
2026-11-17_run-the-suite-in-four-browsers-offline`, needs this tracker to test. Siblings cut from the same
slice: that one, `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page` and
`tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`.

## Out (later / elsewhere)

The four-browser end-to-end suite, `tests/e2e/fetch_drivers.py` and the network-off run —
`tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. Tokens, fonts, the stylesheet
and `motion.js` — the design-system seed. The stage and slabs — the board seed. Any change to tracker17's
rules or look. Setup text for the browsers and for `uv run pytest tests/e2e/` — added by the suite seed.
