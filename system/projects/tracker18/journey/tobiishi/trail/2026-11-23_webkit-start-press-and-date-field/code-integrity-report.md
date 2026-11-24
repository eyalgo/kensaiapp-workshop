# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

**Change:** `2026-11-23_webkit-start-press-and-date-field` (tracker18), on the change's branch at `25b07947`, reviewed 2026-11-24.

The code does what its intent says. Every case of the card's test command passes. That covers the static checks, `pytest tests/` (4,155 passed, 2 skipped) and the end-to-end layer (50 passed). The run printed one release line for each of Chrome, Firefox and WebKit, in that order, each ending in its count. No code was wrong. One test written by this change used a bare mock, which the testing doctrine refuses, and it was rewritten. Six cases the intent implies were added or strengthened.

---

## Deferrals

**None.** The newest closing marker, `d4e1ff34` ("developer: 2026-11-23_webkit-start-press-and-date-field — implementation complete"), carries no `Deferred:` line and no `Failing:` line. It supersedes `92e69c30`, whose `Failing:` lines for the 16 `[webkit]` errors are not on the newest marker.

## What was reviewed

The change's whole diff against `main` under `products/tracker18/`:

- the harness: `tests/e2e/pages.py`, `releases.py`, `failures.py`, `starting.py` (new), `legs.py`, `drivers.py`, `webkit.py`, and the three docstrings of `tests/e2e/test_tasks.py`;
- the walks: `tests/architecture/test_e2e_no_skip.py`, `test_e2e_pointer_press.py` (new), and the docstrings of `test_e2e_walk_reader.py` and `tests/conftest.py`;
- the tests: `tests/unit/test_e2e_pages.py`, `test_e2e_releases.py`, `test_e2e_failures.py`, `test_e2e_legs.py`, `test_e2e_webkit.py`, `test_e2e_starting.py` (new), `test_e2e_drivers.py` (new), `tests/integration/test_e2e_release_lines.py`, `test_e2e_start_press.py` (new), and the developer's found-while-walking fix in `tests/integration/test_fresh_clone.py`.

No file under `main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/` or `images/` changed. `pyproject.toml` and `uv.lock` are unchanged.

## The intent it was checked against

`tl_instruction.md` (Tasks 1 to 12, their behaviours to verify, the held-by-review lines and the TL Review Notes), then `change_spec.md` (CP-827 to CP-850, the Examples and the Locked Answers), with `change_design.md` (§ 3's contracts, § 4's hints, § 5's test rows and the Architect Review Notes) and `change_text.md` for the published words. The product has `docs/fdr.md`, which this change does not reach.

## Tests added or fixed

- **Fixed — `tests/unit/test_e2e_drivers.py`, all three cases.** They handed `Session` a bare `Mock()` for the driver and for the element. `testing_doctrine.md` line 72 refuses a bare mock at layers 1 to 4, because it answers a call the real driver would reject. The plan asks for a checked mock, but none can be built here (Calls made, item 1). The cases now hand in `FakeDriver` and `FakeElement`, stand-ins with only the methods the session calls. The click case now also asserts that the click ran no script. What each case asserts is otherwise as before.
- **Added — `tests/unit/test_e2e_pages.py::test_the_start_button_selects_the_button_the_bare_page_script_makes`.** Sub-job A has `START_BUTTON` select the bare page's one button. The case holds that the target is `#` plus the id the bare page script gives the button.
- **Added — `tests/unit/test_e2e_pages.py::test_the_bare_page_script_clears_the_press_and_counts_only_a_trusted_one_on_its_button`.** Sub-job A has `hold_bare_page` clear any earlier record of a press, and `start_press_reached` count only a trusted press on the button itself (CP-828). No case held either clause. The end-to-end run shows that a real press is counted, but not that an untrusted one is refused.
- **Added — `tests/unit/test_e2e_starting.py::test_a_failure_after_two_misses_carries_three_launches`.** `start_pressed` raises `LaunchFailedAfterMiss(error, n)` for launch `n` (design § 3 F, step 1). Until now only `n == 2` was tested, which a hard-coded 2 would also pass.
- **Added — `tests/unit/test_e2e_starting.py::test_a_wait_past_the_bound_from_hold_bare_page_is_no_miss_and_closes_the_session`.** Design § 3 F step 2 makes a `WaitedPastBound` a miss only when the click or the wait raises it, and step 5 says any other error closes the session and propagates. No case covered a `WaitedPastBound` from `hold_bare_page` (Calls made, item 3).
- **Strengthened — `tests/integration/test_e2e_start_press.py`, the not-installed case and the first-launch library-error case.** CP-833 says a leg that failed before any launch, or on its first, "prints no count anywhere". Each case checked only that "The run made" was absent, so a count such as `, 0 launches`, which the spec's Examples name, would have passed. Each now also refuses any `<number> launch` or `<number> launches` in the report. The library-error case also checks that no release line is printed.

## The finding

**No issues in the code.** Every behaviour of Tasks 1 to 12 already had a test. The six above were added or strengthened, and all passed against the code as committed. The one wrong test, the bare mock, was corrected. Nothing was moved (Placement).

The review found nothing else to fix. It checked these points:

- The words of `StartPressMissed`, `LaunchFailedAfterMiss` and the release line match `change_text.md` exactly.
- Each missed launch is closed before the next one begins.
- A container leg reaches the runtime, the image and the container once, and launches again inside that container.
- The limit is one constant that does not depend on the browser.
- `_driving` records the release with its count after the start, and records nothing when the start fails.

The developer's two later fixes check out:

- `setCustomValidity('')` in the shared fill script (Calls made, item 4).
- `-c maintenance.auto=false` in the fresh-clone test. It only stops git's background packing, and no assertion changed.

**One red run, not this change's.** The first full run of the card's command exited 1 on one case: `tests/integration/test_fresh_clone.py::test_a_first_line_printed_after_ten_seconds_is_inside_the_deadline`. The other 4,154 passed. Run alone three times, the case passed every time. The full run took 29 minutes, where the second took 22, while the machine's load average was 13 to 15. The case gives its stand-in tracker a 30-second deadline. That deadline covers a git clone and a Python start, and the tracker itself sleeps 10 seconds before it prints. This change did not touch that case. Its one edit to the file, the maintenance option, takes work away from the clone. So no defect of the code or the test is established, and nothing was changed for it (Calls made, item 5). The second full run passed whole, and the verdict rests on it.

## Calls made

1. **The double for the Selenium driver in `test_e2e_drivers.py`.** *Question:* the plan (Task 9) asks for "a checked mock of a WebDriver driver", and the testing doctrine refuses a bare mock. *Readings:* (a) a checked mock built from Selenium's driver class; (b) a hand-written stand-in, like the ones the WebKit adapter's tests use. *Taken:* (b). Reading (a) needs `tests/unit/` to import Selenium, which NFDR QC-74 and QC-19 forbid outside `tests/e2e/`, and `tests/architecture/test_selenium_imports.py` would fail. A stand-in is allowed, because a WebDriver session is the handle of a running browser, a port that keeps state (`testing_doctrine.md` line 74). The doctrine also wants such a fake kept in a test-support module and checked by a contract suite against the real adapter. That cannot be done within this change, so it is handed on as a packet departure in `deferred_decisions.md`. *Whose:* the Tech Lead's plan, and the NFDR's § 9 for where the libraries' stand-ins live. *If ruled the other way:* the NFDR would have to let a unit test import the library, and the three cases would become checked mocks.
2. **Whether a library error from the start press's click is a miss.** *Question:* CP-828 says a press the button has not received when the bound ends misses, "whatever the library reported". The design (§ 3 F, step 5, and its Architect Review Notes) makes only a `WaitedPastBound` a miss, and has every other error close the session and propagate. *Readings:* (a) any error the click raises is a miss; (b) the design's reading. *Taken:* (b), as the code and Task 11's test have it. The spec's phrase sits in a sentence about a press that the library reported as done. On a bare page holding one button, nothing can cover the button, so no other click error can mean the press missed. This keeps the design and the plan meaning what they say. *Whose:* the Architect's design. *If ruled the other way:* `starting._press_reaches` would catch each adapter's click errors as misses, and the adapters would map those errors to one failure.
3. **A `WaitedPastBound` from `hold_bare_page`.** *Question:* is a bound passed while the bare page is being written a miss? *Readings:* (a) a miss, like one from the click; (b) an error, as design § 3 F step 5 says of everything but the click and the wait. *Taken:* (b), and locked by the test added above. Writing the page is not the press, and CP-828 defines a miss by the press alone. *Whose:* the Architect's design. *If ruled the other way:* `hold_bare_page` would move inside the `try` in `_press_reaches`, and the new case would change.
4. **The developer's `setCustomValidity('')` in the shared fill script.** *Question:* the plan's Task 3 hint says the shared script dispatches only `input` and `change`. The developer added a call that makes WebKit check the field's validity again, and recorded that as a divergence. Does it loosen any check (CP-844)? *Taken:* it does not. `setCustomValidity('')` clears only a message a page script sets, and the tracker serves no script (`web/routes.py` line 59, `script-src 'none'`). The call runs on every fill in every leg, with no branch on the browser, the field or the value. It clicks nothing and dispatches no event, and QC-89's walk passes over it. The edit-controls case passes in WebKit, and every other fill case passes in all three legs. *Whose:* the Tech Lead's plan (the hint). *If ruled the other way:* another way to empty WebKit's date field would be needed, and the developer's probe found none among those tried that does not set the validity again or toggle the field.
5. **The fresh-clone timing case that failed once.** *Question:* is that red the change's to fix? *Readings:* (a) a red of this change, owed a fix; (b) a case that fails under heavy load on the machine, with no defect shown. *Taken:* (b), from the measurements in *The finding*. The case's 30-second deadline was set by an earlier change (`d54765ac`, "task 5 stand-in-deadline"), so a different margin is that design's call, not this review's. *Whose:* the PM, when the route is re-read. *If ruled the other way:* the case's deadline or its stand-in would change, in a change of its own.

## Placement

The parts table, `products/tracker18/docs/SDD.md` § 3, lists the tracker's six parts (`domain`, `application`, `persistence`, `web`, `surface`, `main`). None of them owns test or harness code.

| Logic the change added | Owning part | Result |
|---|---|---|
| The start press and relaunch, `tests/e2e/starting.py` | no owning part | stays under `tests/e2e/`, behind the harness's port (NFDR QC-74, SDD § 4 TS-1) |
| The port's two acts, the bare page's scripts, the start target, and the fill script's added call, `tests/e2e/pages.py` | no owning part | as above |
| The adapters' two acts and WebKit's fill, `tests/e2e/drivers.py`, `tests/e2e/webkit.py` | no owning part | as above |
| The count, the counted release line, and the two failures, `tests/e2e/releases.py`, `tests/e2e/failures.py` | no owning part | as above |
| Both legs starting through the start press, `tests/e2e/legs.py` | no owning part | as above |
| The two layer-6 walks, `tests/architecture/` | no owning part | stays with the product's other walks |

Nothing was misplaced, and no `… — placement` commit was made.

## Language resolution

- **Python.** Declared in `project.md` `Languages:`, step 1 of the chain. Read: `languages/python/README.md` and the seven concerns it routes (`toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `environment.md`, and `testing_python.md` for Testing). Bearing on this review: `testing_python.md`'s checked-mock rule, which led to the drivers-test fix and Calls made item 1, and `conventions.md` line 17, lines within 100 columns, which every line this review added meets.
- **JavaScript.** Declared in `project.md`, step 1. Read: `languages/javascript/README.md` and its concerns. The in-page scripts are strings inside Python modules, and the product tracks no `.js` file, so no file of the packet is written to. The developer's recorded departure, the semicolon in the fill script's line, stands as recorded.
- **Shell.** Declared in `project.md`, step 1. Read: `languages/shell/README.md` and its concerns. No shell file changed.
- **Beside them:** `<CORE>/doctrine/engineering/arch_defaults.md` § *Dependency Graph Rules* (line 74, "Only the composition root imports concrete implementations"). `start_pressed` takes its `launch` and its `clock` as parameters, and the legs hand it `drivers.remote` and `webkit.start`, so no module builds its own collaborator. `<CORE>/doctrine/engineering/testing_doctrine.md` (lines 72, 74, 90 and 102 to 111). No unit test touches a real resource. The new unit cases hand in checked mocks of the harness's own ports, or the stand-ins of Calls made item 1, and their clock is a checked mock.

## Test evidence

- An earlier run of the test command exited 1 and printed `Environment: owners-mac — no CI`.
- That run: the static checks passed, and `pytest tests/` gave 1 failed, 4,154 passed and 2 skipped in 29 minutes 34 seconds. The failure was the fresh-clone timing case above, so the end-to-end layer did not run.
- The timing case run alone, three times: passed, passed, passed.
- The run the verdict rests on: the card's whole `Test command:` through the gate tool, exit 0. `ruff format --check`: 324 files already formatted. `ruff check`: all checks passed. mypy: passed. `pytest tests/`: 4,155 passed, 2 skipped. `pytest tests/e2e/`: 50 passed, with these lines printed: `Chrome release: 158.0.8127.36, 1 launch`, `Firefox release: 160.0.1, 1 launch`, `WebKit release: 27.2 (playwright 1.65.2), 1 launch`.
