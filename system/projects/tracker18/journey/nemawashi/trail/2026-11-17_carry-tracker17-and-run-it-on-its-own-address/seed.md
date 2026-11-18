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
written instructions alone. Moves the finish line's second bar, Simple to set up, as far as a test can
carry it without driving a browser, and the first steps of Works and Simple to read.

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

The lines below fix the route against the second blind review (read at `08b636d`, committed as `c6a8ee2`) and the owner's rulings of 2026-11-18. On the route, a bare "ruling N" is the 2026-11-17 block's, and "ruling N of 2026-11-18" is the second block's.

Divergence from the proposal (PM, fixing the second blind review, 2026-11-18): the byte-identity of `domain/`, `application/`, `persistence/` and `errors.py`, and "`main.py` only in `ADDRESS`", are replaced (review § 2.1, § 2.2; ruling 4 of 2026-11-18). Each carried `.py` file in those parts and in `web/` now parses to the same syntax tree as tracker17's once docstrings are set aside, which comments never enter. The exceptions are `main.py`'s address and the `tracker17` strings in `web/pages.py`, the only non-docstring strings in those files that name tracker17 (read 2026-11-18 by walking each file's syntax tree). `web/style.css` stays byte-identical. This supersedes the 2026-11-18 line on "Looks are tracker17's" above. The behaviour stays tracker17's while every pointer in docstrings and comments moves to tracker18's own documents and files. That also settles review § 4.1: no `domain/` docstring names a `tests/e2e/` file this seed does not carry, so the carried path check in `test_trace.py` can pass. The bar names the pointer kinds a reader can check. tracker17's carried files hold 2,689 `CP-` mentions in 93 files (`grep -rhoE 'CP-[0-9]+'` over `products/tracker17/`'s carried parts and `tests/`, counted with `wc -l`, and `grep -rlE` for the files, read 2026-11-18), and each is a pointer at one of tracker17's change specs.

Divergence from the proposal (PM, fixing the second blind review, 2026-11-18): "the pages say tracker18" now reaches the page header as well as the title. `web/pages.py` sets `PRODUCT_NAME = "tracker18"`, and the carried header checks in `test_pages.py` (tracker17's L190) and `test_unreadable_pages.py` (tracker17's L46) assert it (review § 1.2; ruling 2).

Divergence from the proposal (PM, fixing the second blind review, 2026-11-18): ruling 4's "I'd like to see the QA from the beginning" gets a bar (review § 1.1). The carry is a `feature`, because it adds behaviour to a product that had none, and a feature is `changing` by definition (`core/doctrine/flow/change_classification.md` L125). So QA's step writes scenarios for it (`products/tracker18/docs/nfdr.md` L472-473). The bar needs at least one feature file beyond the starter's three, committed by that step, and a passing close. The starter's own samples stay (ruling 3 of 2026-11-18).

Divergence from the proposal (PM, fixing the second blind review, 2026-11-18): the timed run gets a bar, `python3 tests/timed_run.py` run from the product root exits 0, with the file passing QC-72's walk (review § 4.2). QC-48's command and QC-72's walk are both tracker18's own documents, so fitting the script to both is a change ruling 1 allows. The two can both hold. Run as a script, the file can start itself again with `python3 -m tests.timed_run` from the product root, which puts that root on the import path without a `sys.path` call or an `importlib` file load. That is one way, and the change's design picks the way.

Divergence from the proposal (PM, fixing the second blind review, 2026-11-18): the AC-22 check names the owner, as SRS AC-22 ("Verified by an owner run-through") and `products/tracker18/docs/nfdr.md` L480-482 do (review § 3.1, § 5.1). The owner's result, the date and the commit checked go under `## Owner's check` in the station file, which moves to `shukuba/trail/` at the close, so a later session reads the result rather than repeating the check. Each tracker saves one project before the other starts, so the `data/tracker.json` the hash reads exists: a load never writes it (`products/tracker17/persistence/saved_data.py` L90, L115-129). The check opens both addresses in a browser, so this seed's start reaches a browser by the owner's hand.

Divergence from the proposal (PM, fixing the second blind review, 2026-11-18): `carry-the-code` names the three "not built yet" sentences the README drops, which are on `products/tracker18/README.md` L5 and L7 (review § 5.2; ruling 5).

Divergence from the proposal (PM, fixing the second blind review, 2026-11-18): in `setup-instructions`, the list is the setup parts, and any other section stays where every sentence in it is true now (ruling 1 of 2026-11-18). The `web/surface/` sentence (README L12) and the Selenium and browser sentence (L14) go (review § 1.4). The README tells the reader to open the address in a browser and quotes the start line, which says so (ruling 2 of 2026-11-18). The test now runs in a fresh `git clone` of the repository, because L22 says a fresh clone, a stranger clones the public instance (L14), and a disposable copy for a run is a clone, so its history is there (`core/roles/CROSS_ROLE.md` § *Every seat*) (review § 5.3). The test fails when 8018 already answers before it starts, and it reads the clone's own start line, so another tracker on 8018 cannot pass it (review § 3.2).

Divergence from the proposal (PM, fixing the second blind review, 2026-11-18): "Simple to set up, in full" (L15) becomes "as far as a test can carry it without driving a browser" (review § 1.3). The route's tests make requests, and none drives a browser. The four-browser checks the finish line asks for (`system/projects/tracker18/finish_line.md` L45-47) start with `tracker18 · nemawashi · 2026-11-17_run-the-suite-in-four-browsers-offline`, whose `carried-e2e-through-browsers` station runs tracker17's start-command test in all four. Reaching the tracker open in a browser from the written instructions alone is the owner's run-through of the finish line's second bar.

Divergence from the proposal (PM, shukuba-refine of `tracker18 · tobiishi · 2026-11-18_carry-tracker17-code`, 2026-11-18): in `setup-instructions`, the removal of the README's `web/surface/` and Selenium sentences is restated as already done, because the carry removed both (its change spec, Locked Answers, Gap 1, CP-27) and `grep -nE "web/surface|Selenium|selenium" README.md` at `9dd156b` finds neither. The bar is unchanged: the two stay gone.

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

### Owner's rulings, 2026-11-18

The owner's answer to the readings the second blind review left open
(`system/projects/tracker18/docs/stations-blind-review/2026-11-17_carry-tracker17-and-run-it-on-its-own-address_review.md`
§ 6, read at `08b636d`, committed as `c6a8ee2`), in their words: "1B 2A 3A 4B".

1. The list of README parts in `setup-instructions` is the setup parts. Any other README section may
   stay if it describes what exists now. Text about things that do not exist yet goes, such as the
   `web/surface/` design-system line (ruling 5 of 2026-11-17, applied).
2. "No browser text" means no text about the browsers the tests drive. The README may tell the reader
   to open the address in a browser.
3. The Behave starter's own sample scenarios may stay. The only scenarios beyond the starter's are
   QA's.
4. Every pointer in the carried code changes to tracker18's own documents and files
   (`products/tracker18/docs/nfdr.md` L91, QC-11). The rules and the look keep tracker17's behaviour,
   while the pointers in their docstrings and comments change.

## Stations — dynamic checklist

- [x] carry-the-code — tracker17's `domain/`, `application/`, `persistence/`, `web/`, `errors.py`, `main.py`, its unit, integration and architecture tests, `tests/conftest.py`, `tests/fakes.py` and `tests/timed_run.py` copied in and changed only to fit tracker18's port, name and own documents (ruling 1); the rules and the look keep tracker17's behaviour: every `.py` file under `domain/`, `application/`, `persistence/` and `web/`, and `errors.py` and `main.py`, parses to the same syntax tree as tracker17's file once docstrings are set aside, except `main.py`'s `ADDRESS = ("127.0.0.1", 8018)` and the strings in `web/pages.py` where `tracker17` became `tracker18`, and `web/style.css` is byte-identical to tracker17's (ruling 4 of 2026-11-18); every pointer in the carried code and tests, in a docstring or a comment, names tracker18's own documents and files (ruling 4 of 2026-11-18): no path that tracker18 does not hold or that lies in tracker17's copy, so no `domain/` docstring names a `tests/e2e/` file, no `CP-` identifier that no tracker18 change spec states, and no requirement, quality-rule, design or decision identifier that tracker18's SRS (its § 3.1 table included), NFDR, SDD or `docs/adr/` does not state; the pages say "tracker18" (ruling 2): `web/pages.py` sets `PRODUCT_NAME = "tracker18"`, every title ends " - tracker18", and the carried address, start-message, page-title and page-header tests, `test_pages.py`'s header check and `test_unreadable_pages.py`'s name check among them, assert 8018 and "tracker18"; `test_trace.py` reads tracker18's own SRS § 3.1 table and SDD § 4 TS-3 table as NFDR QC-11 states; a new `tests/architecture/` test runs QC-72's walk over every module, `tests/` and `.behave/` included; `python3 tests/timed_run.py`, run from the product root, exits 0 (QC-48), with that file passing the walk; `.behave/` holds the Behave starter the launch installs, its own sample scenarios included, and beyond them only scenarios the QA step wrote, none of tracker17's `summary_due_on_date.feature`, `steps/summary_steps.py` or `tracker_program.py` (ruling 4; ruling 3 of 2026-11-18); the station's change unit is opened as `feature` with `Behaviour: changing`, `.behave/features/` holds at least one feature file beyond the starter's `browser.feature`, `command.feature` and `server.feature`, committed by that change's QA step, and the close's `uv run --locked behave` reports `passed`; `pyproject.toml` has `requires-python = ">=3.11"`, ruff `py311`, mypy `3.11` and a `dev` group of exactly `mypy==2.4.0`, `pytest==9.1.1` and `ruff==0.16.10`, with `uv.lock` made; the README holds none of "tracker18 is defined and not built yet", "None of the tracker's code has been written yet" and "The setup instructions are not here yet", and holds the `Starting the tracker again` and `Setting saved data aside` sections `test_start.py` reads, with tracker18's commands; `uv lock --check` and `uv run --locked pytest tests/` exit 0 with `test_pins.py`, `test_behave_imports.py`, `test_trace.py` and the QC-72 walk among the passes; and the owner checks SRS AC-22 by hand (ruling 3; `products/tracker18/docs/nfdr.md` L480-482): with tracker17 serving at 8017 and holding one saved project, `python3 main.py` starts tracker18 and both addresses open in a browser at once, and tracker17's `data/tracker.json` hashes the same before tracker18's start and after one save in tracker18; then, with tracker18 serving and holding one saved project, tracker17 starts and both open at once, and tracker18's `data/tracker.json` hashes the same before tracker17's start and after one save in tracker17; the owner's result, in their words, with the date and the tracker18 commit checked, is written under a `## Owner's check` heading in the station file before the close
- [x] setup-instructions — `products/tracker18/README.md` holds, in UXD UX-S1's order, these setup parts: what tracker18 is; the prerequisites (Python 3.11 or later on macOS or Linux, checked on macOS only, Windows not supported; for the suite only, uv and a network connection once); the commands from a fresh copy to the tracker, no more than three, the last `python3 main.py`; what the start prints, with `http://127.0.0.1:8018`, and that the reader opens that address in a browser; where the saved data is kept; starting again; setting the data aside; running the suite with `uv sync --locked` and `uv run pytest tests/`; and last, marked optional, running tracker17 beside it at `http://127.0.0.1:8017`. Any other section stays only where every sentence in it describes what exists now (ruling 1 of 2026-11-18; ruling 5): the `web/surface/` sentence naming the design system's tokens, stylesheet, script and type families, and the sentence naming Selenium and the browsers it drives, are already gone, removed by `carry-the-code`, and stay gone. The README holds no text about the browsers the tests drive, their drivers, the end-to-end tests, the themes or the pause (ruling 2 of 2026-11-18). A new integration test makes a fresh `git clone` of the repository at the commit under test and runs the README's fresh-copy commands in it, its own clone standing for a clone command the README holds, with standard input closed, an empty `HOME` and a `PATH` holding only `python3`'s directory and the system's own. It fails when anything answers at `http://127.0.0.1:8018` before the first command. It passes only when the clone's own `python3 main.py` prints the start line naming `http://127.0.0.1:8018` and is still running, and the Projects page in its first-run state answers at that address, within ten minutes of the first command. `uv run --locked pytest tests/` exits 0 with that test among the passes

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
Naming the end-to-end test files in the `domain/` entry docstrings once they exist, as QC-11 asks of an
entry that names "the test modules that check it" — the suite seed, which lands them.
