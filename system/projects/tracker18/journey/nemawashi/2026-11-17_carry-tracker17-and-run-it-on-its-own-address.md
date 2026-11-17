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

Divergence from the proposal (PM, fixing the blind review, 2026-11-18): `own-state-and-address` is merged into `carry-the-code`. Its address, location and second-start clauses pass once the carried `main.py` and tests land (review § 3.1, § 3.2), so the station would open already reached. Its AC-22 clause becomes a by-hand check, with both trackers serving at the same moment (ruling 3). It is not a test, because `products/tracker18/docs/nfdr.md` L480-482 puts AC-22 on the owner's run-through and inspection. A test that starts tracker17 would also need a string naming `tracker17` as a path segment, which QC-72's walk refuses (`nfdr.md` L199-207).

Divergence from the proposal (PM, fixing the blind review, 2026-11-18): `carry-the-code` names what ruling 1 lets change. The carried address, start-message and page tests change to 8018 and "tracker18" (review § 4.2; ruling 2). `test_trace.py` reads tracker18's own SRS § 3.1 table and SDD § 4 TS-3 table, as NFDR QC-11 states (review § 4.3). That passing trace is the seed's first step of Simple to read (review § 1.4).

Divergence from the proposal (PM, fixing the blind review, 2026-11-18): the README's `Starting the tracker again` and `Setting saved data aside` sections move from `setup-instructions` onto `carry-the-code`, because the carried `test_start.py` reads both headings and runs the set-aside commands (review § 4.1). The same station removes the README's "not built yet" lines, which stop being true once the tracker starts (ruling 5).

Divergence from the proposal (PM, fixing the blind review, 2026-11-18): "the import test" is now QC-72's walk, named as a new architecture test (review § 3.4). The carried `tests/conftest.py`, `tests/timed_run.py` and `tests/integration/test_timed_run.py` must reach the product's modules without the `sys.path` call or `importlib` file load they hold today.

Divergence from the proposal (PM, fixing the blind review, 2026-11-18): `.behave/` is not carried (ruling 4). The carried `test_behave_imports.py` and `test_pins.py` instead run against the Behave starter that the launch installs as `.behave/`, because the card reads `Behave: behave` (review § 4.4, § 5.1). Its `pyproject.toml` pins `behave==1.3.3`, `httpx==0.28.1` and `playwright==1.65.1`, the lines the `test_pins.py` cases edit. Its `uv.lock` is byte-identical to tracker17's `.behave/uv.lock` (`core/templates/behave-starter/`, read 2026-11-18). L22's "Playwright … left out" means the product's own `pyproject.toml`; the starter's pin stays.

Divergence from the proposal (PM, fixing the blind review, 2026-11-18): the bar names the pins and the Python settings: a `dev` group of exactly `mypy==2.4.0`, `pytest==9.1.1` and `ruff==0.16.10`, ruff `target-version = "py311"` and mypy `python_version = "3.11"` (review § 5.2, § 5.3).

Divergence from the proposal (PM, fixing the blind review, 2026-11-18): "Looks are tracker17's" gets a bar. `domain/`, `application/`, `persistence/`, `errors.py` and `web/style.css` stay byte-identical to tracker17's, and the rest of `web/` differs only where the name changes (review § 1.5; ruling 2).

Divergence from the proposal (PM, fixing the blind review, 2026-11-18): in `setup-instructions`, "the three-command path" becomes "no more than three" commands (review § 2.1). The station gains a test that runs the README's commands with only the stated prerequisites, with nothing able to ask for input, and within ten minutes. That test is the record a later session re-runs (review § 1.1-1.3, § 3.3). Per ruling 5, the README leaves out the browser, end-to-end, theme and pause text until the seeds that land those things. The theme and pause text has no seed yet; it belongs to the seeds the Principal PM cuts for slices `two-themes` and `long-motion-and-pause`.

## Source

Cut from `products/tracker18/docs/SDD.md` § 6 slice `first-board` ("Delivers"; "Reached when", *Command*
and *Artifact* lines, the carried-code share only), with § 3 ("tracker17's modules carried"), and
`products/tracker18/docs/adr/0007-copy-tracker17s-code-and-import-nothing-from-it.md`,
`products/tracker18/docs/adr/0001-carry-tracker17s-decisions-and-constraints-by-reference.md`. FDR
§ *Running beside tracker17*, § *The written setup instructions*, § *Saved data*; NFDR QC-30 to QC-35,
QC-39, QC-47 to QC-59, QC-72. Code to carry: `products/tracker17/` (`domain/`, `application/`,
`persistence/`, `web/`, `errors.py`, `main.py`, `tests/`).

### Owner's rulings, 2026-11-17

The owner's answer to the readings the blind review left open
(`system/projects/tracker18/docs/stations-blind-review/2026-11-17_carry-tracker17-and-run-it-on-its-own-address_review.md`
§ 6, read at `3ccd947`), in their words: "1B 2B 3A 4B (I'd like to see the QA from the beginning) 5A".

1. The files are copied and then changed to fit tracker18: its port, its name and its own documents.
2. The pages say "tracker18".
3. Both trackers run at the same moment (SRS AC-22).
4. "The tests that go with it" means `tests/` only. tracker17's Behave scenarios in `.behave/` are not
   carried. The pipeline's QA step writes tracker18's scenarios fresh: "I'd like to see the QA from the
   beginning".
5. The README holds only the sections and parts that describe what exists now.

## Stations — dynamic checklist

- [ ] carry-the-code — tracker17's `domain/`, `application/`, `persistence/`, `web/`, `errors.py`, `main.py`, its unit, integration and architecture tests, `tests/conftest.py`, `tests/fakes.py` and `tests/timed_run.py` copied in and changed only to fit tracker18's port, name and own documents (ruling 1): `domain/`, `application/`, `persistence/`, `errors.py` and `web/style.css` byte-identical to tracker17's, the rest of `web/` (`surface/` aside) differing only where `tracker17` became `tracker18`, and `main.py` only in `ADDRESS = ("127.0.0.1", 8018)`; the carried address, start-message and page tests assert 8018 and titles ending " - tracker18" (ruling 2); `test_trace.py` reads tracker18's own SRS § 3.1 table and SDD § 4 TS-3 table as NFDR QC-11 states; a new `tests/architecture/` test runs QC-72's walk over every module, `tests/` and `.behave/` included; `.behave/` holds the Behave starter the launch installs and only scenarios the QA step wrote, none of tracker17's `summary_due_on_date.feature`, `steps/summary_steps.py` or `tracker_program.py` (ruling 4); `pyproject.toml` has `requires-python = ">=3.11"`, ruff `py311`, mypy `3.11` and a `dev` group of exactly `mypy==2.4.0`, `pytest==9.1.1` and `ruff==0.16.10`, with `uv.lock` made; the README no longer says the code is unwritten and holds the `Starting the tracker again` and `Setting saved data aside` sections `test_start.py` reads, with tracker18's commands; `uv lock --check` and `uv run --locked pytest tests/` exit 0 with `test_pins.py`, `test_behave_imports.py`, `test_trace.py` and the QC-72 walk among the passes; and, checked by hand, with tracker17 serving at 8017 `python3 main.py` starts tracker18 and both answer at once, the same holds with tracker18 started first, and each tracker's `data/tracker.json` hashes the same before and after the other's run (SRS AC-22; ruling 3)
- [ ] setup-instructions — `products/tracker18/README.md` holds, in UXD UX-S1's order, only the parts that describe what exists now (ruling 5): what tracker18 is; the prerequisites (Python 3.11 or later on macOS or Linux, checked on macOS only, Windows not supported; for the suite only, uv and a network connection once); the commands from a fresh copy to the tracker, no more than three, the last `python3 main.py`; what the start prints, with `http://127.0.0.1:8018`; where the saved data is kept; starting again; setting the data aside; running the suite with `uv sync --locked` and `uv run pytest tests/`; and last, marked optional, running tracker17 beside it at `http://127.0.0.1:8017`. It holds no browser, driver, end-to-end, theme or pause text. A new integration test runs the README's fresh-copy commands in a copy of the repository's tracked files, with standard input closed, an empty `HOME` and a `PATH` holding only `python3`'s directory and the system's own. It finds the Projects page in its first-run state answering at `http://127.0.0.1:8018` within ten minutes of the first command, and `uv run --locked pytest tests/` exits 0 with that test among the passes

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
