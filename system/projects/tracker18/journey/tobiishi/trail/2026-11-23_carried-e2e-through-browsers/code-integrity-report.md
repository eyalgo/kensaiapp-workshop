# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

Pass, and no code was wrong. Every case the run found red belongs to one of the two deferrals, and
both deferrals are real. The four carried files keep every check tracker17's tests make. This run
made three changes, all to tests:

- It added one test, with 15 cases, that the words of each failed wait are the change text's.
- It rewrote one test that would have passed over wrong code.
- It removed a wrong requirement from one carried file's docstrings.

No code was moved, and the harness and the tracker were not changed.

The WebKit pointer fault behind both deferrals comes and goes on the owner's Mac. It is a fault of
WebKit, and none of this change's code causes it. Two runs of this review found it absent, and three
found it present. While it was absent, one more WebKit case failed for a reason the marker does not
name: Enter pressed on Save was blocked by WebKit's own check of an emptied date field. That case is
inside deferred task 14, so it was left alone. It is set out under *For the PM*.

## Deferrals

The newest closing marker is `developer: 2026-11-23_carried-e2e-through-browsers — implementation
complete` (`4866e272`). It carries two `Deferred:` lines:

> Deferred: task 13 — WebKit 27.2 delivers every mouse press about 1,200 pixels off its target, so the nine WebKit cases of the file fail at their first click — products/tracker18/docs/adr/0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md § Decision

> Deferred: task 14 — the same WebKit fault, at the first click of each of the five WebKit cases — products/tracker18/docs/adr/0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md § Decision

Each passes all four checks, so both are real.

| Check | Task 13 | Task 14 |
|---|---|---|
| 1. The task exists | Holds: `### Task 13` in `tl_instruction.md` | Holds: `### Task 14` in `tl_instruction.md` |
| 2. No delivered task is deferred | Holds. The task has a landing subject, `30f78dde` (`developer: task 13 first project carried`). The marker's Review Notes name that commit, the unmet requirement (the pass criterion "each test passes under each id it is collected with", for the `webkit` id) and the proof (the failing `[webkit]` ids). The proof was checked against the current tree and holds. In the verdict run all nine `[webkit]` cases failed at their first click on Create. A plain Playwright click on a bare page with one button, using no code of this change, timed out twice in WebKit 27.2, and the page reported `screenX` and `screenY` of `-10000`. | Holds. The landing subject is `ee2eacb6` (`developer: task 14 tasks carried`), and the marker names it with the same requirement and proof. In the verdict run three of the five `[webkit]` cases failed. Two stopped at their first click on Create, and one at Enter on Save (see *For the PM*). |
| 3. The case is in the tree | Holds. `tests/e2e/test_first_project.py` holds the nine browser tests. Each check matches tracker17's file line for line, read side by side. Nothing is skipped, marked to fail or branched on the leg. | Holds. `tests/e2e/test_tasks.py` holds the five tests. Each check matches tracker17's file line for line, with ` - tracker17` read as ` - tracker18` (CP-799). Nothing is skipped, marked to fail or branched on the leg. |
| 4. The record exists | Holds: `products/tracker18/docs/adr/0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md` is on the branch, with its `## Decision` at line 35 | Holds: the same record |

The marker's `Failing:` list was checked against which task each red case belongs to. That was
judged from each task's `#### Behaviours to verify` and the file the test sits in. Every red case of
every run of this review is a `[webkit]` case of `test_first_project.py` (task 13) or of
`test_tasks.py` (task 14). None belongs to any other task. The verdict run's 12 red cases are all on
the marker's list. Two cases on that list passed in that run:
`test_browser_task_markup_title_is_literal_on_task_and_project[webkit]` and
`test_browser_edit_title_is_literal_on_task_and_project[webkit]`.

## What was reviewed

The branch `2026-11-23_carried-e2e-through-browsers` against `main` (`6f234969`), at the product
path `products/tracker18`. It changes 30 files, all under `tests/`:

- the harness modules under `tests/e2e/`: `tracker_ports.py`, `targets.py`, `matching.py` and
  `waiting.py` (new), and `failures.py`, `tracker_child.py`, `tracker.py`, `pages.py`,
  `way_across.py`, `legs.py`, `conftest.py`, `drivers.py` and `webkit.py`;
- the four carried files: `test_first_project.py`, `test_tasks.py`, `test_unreadable_data.py` and
  `test_start_command.py`;
- the unit and integration tests of the harness under `tests/unit/` and `tests/integration/`.

`main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/`, `images/`,
`pyproject.toml`, `uv.lock` and `tests/e2e/test_smoke.py` are unchanged:
`git diff --stat main...HEAD` over those paths prints nothing.

## The intent it was checked against

- `tl_instruction.md`: Tasks 1 to 16, each task's `#### Behaviours to verify`, `#### Held by
  review` and the hints, the TL Review Notes and the Corrections owed.
- `change_spec.md`: CP-787 to CP-826, the Examples and the Locked Answers.
- `change_text.md`: every string the harness prints, and its rules for writing seconds and values.
- tracker17's four files in `products/tracker17/tests/e2e/`, read side by side with the carried
  ones, for CP-791 to CP-801.
- The SRS (`docs/SRS.md`, with tracker17's SRS, which it carries by reference) and the NFDR, for
  what each docstring's identifiers name (CP-821).
- `docs/fdr.md` was not needed beyond what the spec cites.

## Tests added or fixed

- **Added, `tests/unit/test_e2e_legs.py`:
  `test_a_wait_that_never_holds_names_what_it_waited_for_in_the_change_texts_words`**, 15 cases, one
  for each wait `DrivenBrowser` makes. Each makes a wait that never holds and asserts its
  `WaitedPastBound` names what was waited for in the change text's words, with the test's values
  written in single quotes as given. The cases cover the nine `expect_…` waits, the count of none,
  the list of none, one and three texts, the empty value, `click_to_load` and `press_to_load`.
  `change_text.md` fixes these strings and the Developer places them verbatim. Before this test, no
  test asserted any of them: a reworded wait message passed the whole suite. A trial that changed
  "to be visible" in `legs.py` made the `[visible]` case fail. The code was then put back.
- **Fixed, `tests/integration/test_e2e_tracker.py`:
  `test_stop_all_leaves_a_tracker_that_already_stopped_alone`.** It stopped a tracker normally, then
  checked that `stop_all` left the port it had reopened alone. A second stop of a tracker that ended
  by itself does nothing, so the old test passed whether `stop_all` skipped the tracker or not. The
  test now uses a tracker that ignores SIGINT and had to be killed. A second stop of that tracker
  raises `TrackerDidNotStop` again, so only a `stop_all` that leaves it alone ends without raising.
  A trial that removed the skip from `Trackers.stop_all` made the rewritten test fail. The code was
  then put back. The rewrite reads Task 8's "stops every tracker it started that is still running"
  and the TL's added behaviour of the same name.
- **Fixed, `tests/e2e/test_unreadable_data.py`, the module docstring and the test's docstring.**
  Both named `NFR-5 (typed text is shown as text)`. tracker18's SRS carries NFR-5 from tracker17,
  and there NFR-5 says that nothing is sent off the machine. Typed text shown as text is NFDR QC-36.
  The docstring already named QC-36, and the test checks nothing NFR-5 states. CP-821 asks that each
  identifier in a carried file "names there what the pointer says it names". So NFR-5 is dropped, and
  the gloss moves to QC-36. tracker17's file had the same slip, and it was carried with the rest.
  The pointer test, `tests/architecture/test_trace.py`, passes over the new docstrings.

One test named in Task 4's behaviours,
`test_describe_names_the_selector_the_role_and_name_or_the_label_and_its_scope`, is two tests on the
branch. `test_describe_names_the_selector_the_role_and_name_or_the_label` checks each kind's words,
and `test_describe_reads_a_scope_outward` checks the scope. Between them they assert everything the
named test was to assert, so nothing was added. Every other test the plan names is on the branch
under its name.

## The finding

- **Bugs found:** none. No test written from the intent went red against the code outside the two
  deferrals, so no code was changed.
- **Tests that did not prove their intent:** two, fixed as above. The wait messages had no test,
  and the "stop all" test would have passed over the wrong code.
- **A docstring that named the wrong requirement:** one carried file, fixed as above. A second one,
  inside deferred task 14, was left as it is (see *For the PM*).
- **Misplacements:** none (§ *Placement*).
- **Collaborators and real resources:** none. Every harness module is handed its collaborators. The
  conftest fixtures build them as the composition root: `Trackers` takes `launch`, `python`,
  `product_root`, `ports` and `probe_port`. `DrivenBrowser` takes the session, the registry and the
  clock. `Session` and `WebKitSession` take the library's objects. No unit test under `tests/unit/`
  starts a process, opens a socket, reads the clock or patches the module it tests. The socket, the
  child processes and the real clock are tested at layer 2.

## Calls made

1. **Whether a deferral is real when its fault comes and goes.** In the first full run of this
   review and in one targeted run, the WebKit click fault was absent. Then 13 of the 14 listed
   `[webkit]` cases passed, all nine of task 13's among them. In three later runs the fault was
   present. Those were a targeted run, a replay through the harness, and the verdict run. A plain
   Playwright click on a bare page also failed in WebKit while it was present. The readings weighed:
   - (a) Task 13 "now satisfies the completion check", so its deferral is not real and the run
     stops.
   - (b) The deferral is real, because the blocked case shows on the current tree, and comes from
     WebKit with none of this change's code.

   I took (b). A pass that depends on the moment a run is made is not the pass criterion. CP-810 asks
   that a test give the same result in every run, and the verdict run itself shows the fault. The
   readings belong to the PM, who reads this report at `shukuba-refine`, and to the owner of
   ADR-0009, the Principal Architect, who decides the WebKit leg. If they take (a), task 13 is
   re-closed as delivered, and only task 14 stays deferred.
2. **Whether the docstring fix in `test_unreadable_data.py` is a code fix.** It changes no behaviour
   and no test can go red over it. It corrects a statement CP-821 rules out. I made it alongside the
   tests, with no red commit, because no test was red before it. The text belongs to the Developer.
   The rule it follows, CP-821, belongs to the Product Owner. If they rule the gloss should stay, the
   two lines go back as they were.
3. **The harness modules carry no `__version__`.** The Python packet's `conventions.md` § *Naming*
   says "Every non-test module carries `__version__`". The Developer left it out of the new and
   changed harness modules and recorded the divergence. I kept the Developer's choice. The bullet is
   stated as `versioning.md`'s marker for a script, and it is measured over this house's own tools,
   not a product. `git ls-files '*.py' | xargs grep -l __version__` over `products/tracker18` prints
   nothing, so no tracker18 module carries one, the tracker's own included. Adding one to the harness
   alone would make the harness the one part of the product that does. The packet's author owns that
   rule. If it is ruled to bind product code, every tracker18 module gains a marker, in a change of
   its own.
4. **The wait-loop tests' condition is written by hand.** `tests/unit/test_e2e_waiting.py` hands
   `wait_until` a `Tries` object whose answers the test sets. The condition is the input the caller
   gives the unit, as a list is the input to a sort. It is not a port the unit reaches the world
   through, so the rule that a double is the checked library mock does not reach it. The clock, which
   is a port, is a checked mock there. The rule belongs to `testing_doctrine.md`'s owner. If it is
   ruled to reach the condition, the test builds it with `create_autospec` over a function of the
   same shape, and nothing in the code changes.

## Placement (Step 0)

`docs/SDD.md` § 3's parts table was read. It names `domain`, `application`, `persistence`, `web`,
`surface` and `main`. None of them owns test code, and the units table places `tests/` in the root
unit's frame. Every line this change adds is under `tests/`. Each piece of logic, walked by task:

- **No owning part:** the registry and the address reading (`tests/e2e/tracker_ports.py`), the six
  failures (`failures.py`), the child's port (`tracker_child.py`), the target description
  (`targets.py`), the text comparisons (`matching.py`), the bound and the wait (`waiting.py`), the
  port, the loads and the in-page scripts (`pages.py`), a test's own tracker (`tracker.py`), the way
  across (`way_across.py`), the driven browser (`legs.py`), the fixtures (`conftest.py`), the two
  adapters (`drivers.py`, `webkit.py`), the no-runtime count
  (`tests/integration/test_e2e_without_runtime.py`) and the four carried files.

These sit where `change_design.md` § 2 and NFDR QC-74 put them, and the `docs/nfdr.md` § 1.2
import graph covers the product's parts and does not change. Nothing was moved, and no `… —
placement` commit was made.

## Language resolution

- **Python** — chain step 1, `project.md` `Languages:` (`Python, JavaScript, Shell`). The packet
  router `languages/python/README.md` was opened, and all seven concern files it routes were read:
  `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`,
  `environment.md`, and `testing_python.md` with `testing_doctrine.md`.
  `<CORE>/doctrine/engineering/arch_defaults.md` was read beside them.
- **JavaScript and Shell** — chain step 1, the same line. The change adds or changes no `.js`,
  `.mjs`, `.cjs` or `.sh` file, because the in-page scripts are Python strings. Their packets
  therefore bind nothing here. Those scripts were reviewed against `tl_instruction.md` Task 7's
  `#### Held by review` and hints, and each is written once, in `pages.py`.

The bar held. Every module the change wrote is handed its collaborators. Unit tests hand in checked
mocks built with `create_autospec(…, spec_set=True, instance=True)` and touch nothing real. Ruff
format, Ruff check and mypy pass in the verdict run. The one departure from the packet is Call 3,
and nothing was handed on as a packet departure.

## Test evidence

The card's `Test command:` was run in full twice, both times through `gate_suite.py run` with the
evidence the plan's *Gate environment inputs* gives. Those inputs say there is no CI: `git ls-files`
in the product, filtered for CI configuration, printed nothing. The owner's Mac ask was unset.

- An earlier run of the test command exited 1 and printed `Environment: owners-mac — no CI`. This run
  did not capture its status, so the 1 is read from its output: `pytest tests/` gave
  `4032 passed, 2 skipped`, and `pytest tests/e2e/` gave `1 failed, 49 passed`. The red case was
  `test_browser_edit_controls_and_keyboard_focus[webkit]`, at Enter on Save. The WebKit click fault
  was absent in that run.
- The verdict run, the one the `Environment:` line above comes from, is the last full-card run. It
  exited 1. Ruff format reported `309 files already formatted`, Ruff check `All checks passed!` and
  mypy `Success: no issues found in 28 source files`. `pytest tests/` gave `4047 passed, 2 skipped`,
  the 15 new cases included. `pytest tests/e2e/` gave `12 failed, 38 passed` and printed the release
  lines `Chrome release: 158.0.8127.36`, `Firefox release: 160.0.1` and
  `WebKit release: 27.2 (playwright 1.65.2)`, once each, in that order. All 12 red cases are
  `[webkit]` cases of tasks 13 and 14. Eleven stopped at the first click on Create, with
  `This step waited 15 seconds for exactly one visible button whose name contains 'Create' in any
  letter case to be ready for this step.` The twelfth,
  `test_browser_edit_controls_and_keyboard_focus[webkit]`, stopped at `browser.press_to_load(SAVE,
  "Enter")` (`test_tasks.py:155`). Every Chrome and Firefox case passed, and so did both tests with
  no browser id and every other `[webkit]` case.

These runs were not the full card:

- `pytest tests/e2e/test_first_project.py tests/e2e/test_tasks.py -k webkit`: `1 failed, 13 passed`,
  exit 1. The red case was the edit-controls case.
- Two `[webkit]` cases by id: both failed at the first click on Create.
- `ruff format --check .`, `ruff check .`, and pytest over `tests/unit/test_e2e_legs.py`,
  `tests/integration/test_e2e_tracker.py` and `tests/architecture` after the changes: `435 passed`.
- The two trials named under *Tests added or fixed*, each failing as expected, with the code put
  back after (`git status` showed only this run's three test files changed).

## For the PM

Two observations, each inside deferred task 14 and so left alone here:

- **WebKit blocks a form whose date field was emptied with `fill`.** In
  `test_browser_edit_controls_and_keyboard_focus[webkit]`, the steps `fill(#edit-due-date, "")`,
  `fill(#edit-title, "")` and Enter on Save were replayed through the harness's own `WebKitSession`,
  with no click. The field's value read `''`, but `form.checkValidity()` returned `false`, an
  `invalid` event fired on `edit-due-date`, and focus went to the date field. The page stayed at
  `/tasks/1?saved`. A plain Playwright run of the same steps without the first save went through to
  the refusal page. The WebKit adapter fills through the library's own `fill`, as the plan's hint
  says. The Selenium adapter sets the value through `FILL_SCRIPT`. This is a finding under CP-803,
  and it will block the case once the click fault is gone. Whether the WebKit adapter should fill a
  date field another way is a call for the plan's owner, the Tech Lead, together with ADR-0009's
  owner.
- **`tests/e2e/test_tasks.py`'s docstrings name NFR-4 and NFR-5.** The module docstring says
  `NFR-4 and NFR-5 (typed text is shown as text)`, and two tests name `NFR-5`. In the carried SRS,
  NFR-4 is a page from another origin that cannot reach the data, and NFR-5 is nothing sent off the
  machine. Neither is what these tests check: that is QC-36, which the docstrings also name. The
  plan asked for NFR-4's gloss to be written as the SRS states it, or dropped. CP-821 asks each
  identifier to name what it says. The fix is the same as the one made in
  `test_unreadable_data.py`. It was not made here, because the file is deferred task 14's.
