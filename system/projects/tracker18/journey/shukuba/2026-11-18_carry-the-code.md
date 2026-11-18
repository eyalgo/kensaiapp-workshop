# 宿場 Shukuba — tracker17's tracker carried into tracker18

*Item 1 on the active 根回し Nemawashi `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`. Slug: `carry-the-code`.*

## What it is

`products/tracker18/` holds only an empty frame. This station copies tracker17's `domain/`, `application/`, `persistence/`, `web/`, `errors.py`, `main.py` and its unit, integration and architecture tests into it, and changes them only to fit tracker18's port (8018), its name and its own documents (ruling 1). The rules and the look keep tracker17's behaviour; only the pointers in docstrings and comments, the name and the port change. It also makes the lock file, fixes the Python floor to 3.11, brings the README's start sections up to date, and holds the Behave starter's `.behave/` with QA's scenarios written fresh. It is one station because the carried architecture tests assert the pins, the lock and the floor, so none of these can pass alone. The seed (`tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`) logs each merge.

## Reached when

1. Every `.py` file under `domain/`, `application/`, `persistence/` and `web/`, and `errors.py` and `main.py`, parses to the same syntax tree as tracker17's file once docstrings are set aside, except `main.py`'s `ADDRESS = ("127.0.0.1", 8018)` and the strings in `web/pages.py` where `tracker17` became `tracker18`. `web/style.css` is byte-identical to tracker17's (ruling 4 of 2026-11-18).
2. Every pointer in the carried code and tests, in a docstring or a comment, names tracker18's own documents and files: no path that tracker18 does not hold or that lies in tracker17's copy, so no `domain/` docstring names a `tests/e2e/` file, no `CP-` identifier that no tracker18 change spec states, and no requirement, quality-rule, design or decision identifier that tracker18's SRS (its § 3.1 table included), NFDR, SDD or `docs/adr/` does not state.
3. The pages say "tracker18" (ruling 2): `web/pages.py` sets `PRODUCT_NAME = "tracker18"`, every title ends " - tracker18", and the carried address, start-message, page-title and page-header tests, `test_pages.py`'s header check and `test_unreadable_pages.py`'s name check among them, assert 8018 and "tracker18".
4. `test_trace.py` reads tracker18's own SRS § 3.1 table and SDD § 4 TS-3 table as NFDR QC-11 states. A new `tests/architecture/` test runs QC-72's walk over every module, `tests/` and `.behave/` included.
5. `python3 tests/timed_run.py`, run from the product root, exits 0 (QC-48), with that file passing the walk.
6. `.behave/` holds the Behave starter the launch installs, its own sample scenarios included, and beyond them only scenarios the QA step wrote, none of tracker17's `summary_due_on_date.feature`, `steps/summary_steps.py` or `tracker_program.py` (ruling 4; ruling 3 of 2026-11-18). The station's change unit is opened as `feature` with `Behaviour: changing`, `.behave/features/` holds at least one feature file beyond the starter's `browser.feature`, `command.feature` and `server.feature`, committed by that change's QA step, and the close's `uv run --locked behave` reports `passed`.
7. `pyproject.toml` has `requires-python = ">=3.11"`, ruff `py311`, mypy `3.11` and a `dev` group of exactly `mypy==2.4.0`, `pytest==9.1.1` and `ruff==0.16.10`, with `uv.lock` made.
8. The README holds none of "tracker18 is defined and not built yet", "None of the tracker's code has been written yet" and "The setup instructions are not here yet", and holds the `Starting the tracker again` and `Setting saved data aside` sections `test_start.py` reads, with tracker18's commands.
9. `uv lock --check` and `uv run --locked pytest tests/` exit 0 with `test_pins.py`, `test_behave_imports.py`, `test_trace.py` and the QC-72 walk among the passes.
10. The owner checks SRS AC-22 by hand (ruling 3; `products/tracker18/docs/nfdr.md` L480-482). With tracker17 serving at 8017 and holding one saved project, `python3 main.py` starts tracker18 and both addresses open in a browser at once, and tracker17's `data/tracker.json` hashes the same before tracker18's start and after one save in tracker18. Then, with tracker18 serving and holding one saved project, tracker17 starts and both open at once, and tracker18's `data/tracker.json` hashes the same before tracker17's start and after one save in tracker17. The owner's result, in their words, with the date and the tracker18 commit checked, is written under a `## Owner's check` heading in this station file before the close.

## Guardrail

- Tracker17's rules and look stay as they are: no change to behaviour, and nothing imported from tracker17 (ADR-0007).
- Playwright, the e2e tests and the Selenium pin stay out of the product's own `pyproject.toml`.
- The README holds only what exists now, and no text about the browsers the tests drive.
- **Not here:** the written setup instructions and their fresh-clone test — `tracker18 · nemawashi · 2026-11-17_carry-tracker17-and-run-it-on-its-own-address`, item 2, `setup-instructions`. The four-browser suite, `tests/e2e/` and the network-off run — `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`. Tokens, fonts, the stylesheet and `motion.js` — `tracker18 · nemawashi · 2026-11-17_put-the-design-system-on-every-page`. The stage and slabs — `tracker18 · nemawashi · 2026-11-17_draw-the-board-as-slabs-on-the-stage`.

## Owner's check

SRS AC-22, side by side with tracker17, 2026-11-18, against tracker18 at `d8244fb`. Run by the owner
in their browser; the saved-data fingerprints were taken by the Claude Code session alongside.

- **The owner's words:** "both are running now" · "just saved something in tracker18" · (after
  restarting tracker17 with tracker18 running and saving in it) "done".
- **tracker18 starts beside a running tracker17:** tracker17 (the copy at
  `kensaiapp-dev/products/tracker17`) served 8017; tracker18 started on 8018; both answered 200. The
  owner saved one project in tracker18 ("new project in tracker18"), written to tracker18's own
  `products/tracker18/data/tracker.json`. tracker17's `data/tracker.json` SHA-256 began
  `5bf1c117fbcf72ce` before tracker18's start and after that save: unchanged.
- **tracker17 starts beside a running tracker18:** with tracker18 serving and holding its project,
  the owner restarted tracker17 (started 15:48:07) and saved one thing in it (its file changed at
  15:48:55). tracker18's `data/tracker.json` SHA-256 began `385185e3d21f580c` before tracker17's start
  and after that save: unchanged. Both answered 200 afterwards.
- **Result:** passed in both orders.
