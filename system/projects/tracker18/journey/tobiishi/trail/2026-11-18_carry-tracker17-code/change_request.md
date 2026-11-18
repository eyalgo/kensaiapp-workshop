# Change request — 2026-11-18_carry-tracker17-code

*The PM-minted intake for one 飛び石 Tobiishi. Opened from the 宿場 Shukuba station `2026-11-18_carry-the-code`, items 1 to 9 of its reached-when. Item 10, the owner's by-hand AC-22 check, is not a change: the owner runs it after this change seals.*

---

**Request:** Carry tracker17's tracker into `products/tracker18/` so it starts and works on its own address, 8018. Copy tracker17's `domain/`, `application/`, `persistence/` and `web/`, plus `errors.py` and `main.py`, and its unit, integration and architecture tests with `tests/conftest.py`, `tests/fakes.py` and `tests/timed_run.py`. Change them only to fit tracker18: its port, its name and its own documents. Nothing is imported from tracker17 (ADR-0007), and tracker17's rules and look stay as they are.

What must be true when it lands:

1. Every `.py` file under `domain/`, `application/`, `persistence/` and `web/`, and `errors.py` and `main.py`, parses to the same syntax tree as tracker17's file once docstrings are set aside. The only exceptions are `main.py`'s `ADDRESS = ("127.0.0.1", 8018)` and the strings in `web/pages.py` where `tracker17` became `tracker18`. `web/style.css` is byte-identical to tracker17's.
2. Every pointer in the carried code and tests, in a docstring or a comment, names tracker18's own documents and files. No path that tracker18 does not hold, no `tests/e2e/` file named in a `domain/` docstring, no `CP-` identifier that no tracker18 change spec states, and no requirement, quality-rule, design or decision identifier that tracker18's SRS (§ 3.1 table included), NFDR, SDD or `docs/adr/` does not state.
3. The pages say "tracker18": `web/pages.py` sets `PRODUCT_NAME = "tracker18"`, every title ends " - tracker18", and the carried address, start-message, page-title and page-header tests (`test_pages.py`'s header check and `test_unreadable_pages.py`'s name check among them) assert 8018 and "tracker18".
4. `test_trace.py` reads tracker18's own SRS § 3.1 table and SDD § 4 TS-3 table, as NFDR QC-11 states. A new `tests/architecture/` test runs QC-72's walk over every module, with `tests/` and `.behave/` included.
5. `python3 tests/timed_run.py`, run from the product root, exits 0 (QC-48), and that file passes the QC-72 walk. The change's design picks how the script reaches the product's modules without a `sys.path` call or an `importlib` file load.
6. `.behave/` keeps the Behave starter, its own sample scenarios included, and holds beyond them only scenarios the QA step writes for this change. None of tracker17's `summary_due_on_date.feature`, `steps/summary_steps.py` or `tracker_program.py` is carried. `.behave/features/` holds at least one feature file beyond the starter's `browser.feature`, `command.feature` and `server.feature`, committed by QA's step, and the close's `uv run --locked behave` reports `passed`.
7. `pyproject.toml` has `requires-python = ">=3.11"`, ruff `py311`, mypy `3.11` and a `dev` group of exactly `mypy==2.4.0`, `pytest==9.1.1` and `ruff==0.16.10`, with `uv.lock` made.
8. The README holds none of "tracker18 is defined and not built yet", "None of the tracker's code has been written yet" and "The setup instructions are not here yet". It holds the `Starting the tracker again` and `Setting saved data aside` sections `test_start.py` reads, with tracker18's commands.
9. `uv lock --check` and `uv run --locked pytest tests/` exit 0, with `test_pins.py`, `test_behave_imports.py`, `test_trace.py` and the QC-72 walk among the passes.

What must not be weakened: tracker17's rules and look stay as they are, with no change to behaviour and nothing imported from tracker17. Playwright, the e2e tests and the Selenium pin stay out of the product's own `pyproject.toml`; the Behave starter's own pins stay. The README holds only what exists now, and no text about the browsers the tests drive.

Not in this change: the written setup instructions and their fresh-clone test (seed item 2, `setup-instructions`); the four-browser suite, `tests/e2e/` and the network-off run; tokens, fonts, the stylesheet and `motion.js`; the stage and slabs.

**Sizing decision** (`<CORE>/prompts/pm_right_size.md`): the acceptance boundary is one capability, tracker17's tracker running from tracker18's own tree on 8018. Its source is the station's reached-when, items 1 to 9. The lock, the Python floor, the README start sections and the Behave starter belong with it, because the carried architecture tests assert the pins, the lock and the floor and none of them can pass alone. It is one flow's worth, since it copies code that already exists. No case is left red for a later change: the change turns green every carried test that is red when it opens, which is all of them, as `products/tracker18/` has no carried code yet.

**Category:** feature
**Behaviour:** changing
**Classified because:** the station's reached-when, item 6, opens the change as `feature` with `Behaviour: changing`: it adds the whole tracker, with its pages, address and start, to a product that has none, and that adds to the FDR-level contract.

**Sealed:** 2026-11-18 — accepted; merged to `main` via `--no-ff`.
Environment: owners-mac — no CI
