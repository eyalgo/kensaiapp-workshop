# Tech Lead instruction — 2026-11-24_chrome-steps-wait-for-their-page: a step that loads a page waits until the page it loaded is the one in the browser

**Category:** nfdr
**Behaviour:** changing
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, and every concern file it routes (toolchain, layout, quality gates, conventions, errors and logging, testing, gate environment); JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, no file of it touched by this change; Shell — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/shell/README.md` opened, no file of it touched by this change
**Product root:** `products/tracker18` — every path below is relative to it, except the one that names the change folder, which is relative to the change worktree.
**Scope:** `click_to_load` and `press_to_load` keep their calls above the port; what changes is what `document_replaced` means. A document counts as the answer page only when it is not the marked document (by its time origin), is at the marked document's origin, is complete, has ended its load event and does not hold the mark. The judgement is one pure function in the port's module, and both adapters read it through their own library. The cause is named from evidence first, and the fix is built only if the evidence says it is one the new rule rejects.

---

## Project layout

```
system/projects/tracker18/journey/tobiishi/2026-11-24_chrome-steps-wait-for-their-page/
  load_wait_evidence.md              ← new (relative to the change worktree; Tasks 1 and 4)

products/tracker18/
  tests/
    e2e/
      pages.py                       ← modified (DocumentReading, MARK_SCRIPT, READING_SCRIPT; REPLACED_SCRIPT removed; two docstrings)
      drivers.py                     ← modified (Session.mark_document, Session.document_replaced; import list)
      webkit.py                      ← modified (WebKitSession.mark_document, document_replaced; import list)
      legs.py, waiting.py, failures.py, conftest.py, starting.py, releases.py,
      targets.py, matching.py, test_first_project.py, test_tasks.py,
      test_unreadable_data.py, test_start_command.py, test_smoke.py   ← unchanged, byte for byte
    unit/
      test_e2e_pages.py              ← modified (additions only)
      test_e2e_drivers.py            ← modified (additions and module docstring)
      test_e2e_webkit.py             ← modified (additions and module docstring)
      test_e2e_legs.py               ← unchanged
    architecture/
      test_selenium_imports.py       ← modified (the two allowed sets, planted cases, docstrings)
```

No new directory, no new module, no new dependency: `selenium` and `playwright` are already pinned in `pyproject.toml`'s `dev` group. Nothing under `main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/` or `images/` changes.

No parts-table row owns the end-to-end harness (`docs/SDD.md` § 3 places the tracker's six parts, and no `Owns` covers `tests/e2e/`). Placement follows `change_design.md` §2 and NFDR QC-74: plain values and the judgement in the port's module `pages.py`, each library call in its own adapter.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task cut — the atomic-landing edge binds.** `change_design.md` §3 lists Sub-jobs B (`pages.py`), C (`drivers.py`) and D (`webkit.py`) as three sub-jobs, and its atomic-landing edge says there is no green point between `pages.py`'s removal of `REPLACED_SCRIPT` and both adapters' switch to `READING_SCRIPT`. They are one task here, Task 3, which spans the three modules and the three unit-test modules that hold them. Splitting them would leave a task whose suite does not import. The one task keeps the test-first lane's own red and green.
- **Reordered — Sub-job E before B, C and D.** §3's build sequence starts B and E in parallel and says C's and D's tests "also wait on E". Each of those tests imports its library, and the layer-6 import walk fails on that import until E has landed, so a Task 3 placed before Task 2 would leave `main` red on its own architecture suite. Task 2 (E) comes first, and Task 3 lists it under `Dependencies:` because its tests use what Task 2 allows.
- **Sub-jobs A and F are tasks in the review-verified shape.** Neither has a test that can assert it: A is an investigation record made from runs in a disposable clone, and F is a record of runs on the owner's machine. Each is a deliverable checked against a stated criterion (§ Implement section rules). No behaviours were invented to fill their gates.
- **Overrode §3 F's pinned SHA.** F's CP-862 check reads `git diff 991d23d7 --` over the five test modules. A check that holds only while this change is built is written against the branch's merge base, never a pinned SHA (a pinned SHA keeps asserting a fixed commit after the seal). Task 4 uses `git diff "$(git merge-base main HEAD)" -- <the five paths>`, run in the instance worktree, which holds the product. Today the merge base is `991d23d7`, so the two agree. The same form checks that Task 1 and Task 2 left the product's other files alone.
- **Behaviour added (Task 3):** a five-value answer whose time origin is not a number reads as "not a reading" (`None`), the same as a wrong-length answer. Implied by §3 B's rule that an answer that is not a reading is "not yet"; absent from §5. Without it `from_probe` would raise inside `document_replaced`, and the contract says that method is `False`, never an error, for an answer of the wrong shape.
- **Behaviour added (Task 3):** `mark_document` lets a library error propagate in both adapters, as at the base. §3 C says it and §5 has no row. Locked as a case in each adapter's tests so the tightened method does not start swallowing it.
- **Behaviour added (Task 2):** a module whose path only begins with an allowed file's path (`tests/unit/test_e2e_drivers_extra.py`) is a finding. §4 E says the allowed file is an exact-path case beside the prefix case, and §5 has no row that would fail a prefix-match implementation.
- **Behaviour locked (Task 2):** two of the four planted cases §5 lists, `selenium` in `tests/unit/test_e2e_webkit.py` and `playwright` in `tests/unit/test_e2e_drivers.py`, are findings at the base already. They pin the boundary of the new allowance and cannot go red. They stay, because dropping them leaves each allowed set one-sided.
- **Hints carried.** §4's B hint and E note are carried as `# Hint:` blocks, cut to the approach. C and D read `None` and carry none. A and F read `None`, and their tasks take the review-verified marker, which has no hint block.
- **QC-11 stated on the task.** The walk `tests/architecture/test_trace.py` refuses a `CP-` identifier in a test module. Task 3 and Task 2 say so, because their tests are written from rules that carry those identifiers. §5 says it only in the docstring row.
- **Gate command checked.** The card's `Test command:` runs real tests: a subset of its pytest part (`tests/architecture/test_selenium_imports.py` and `tests/unit/test_e2e_pages.py`) ran from the change worktree's root and reported 77 passed. Its final part, `pytest tests/e2e/`, starts containers and a WebKit build, so it was not run in this plan; the spec's own Verified Claims ran the same command on the base. No divergence from the command the spec's claims ran, so each gate gives the card's command.

## Corrections owed while there

- `products/tracker18/tests/architecture/test_selenium_imports.py:3-9` — the module docstring says `selenium` belongs to the end-to-end harness and "no other module may" import it, and that the `playwright` rule is the same with `.behave/`; lines 98 and 103 say the allowed sets are `tests/e2e/` alone and `tests/e2e/` plus `.behave/` → each states the allowed set as Task 2 leaves it (one unit-test module added for each library). Rides Task 2 (that task already opens this file).
- `products/tracker18/tests/unit/test_e2e_drivers.py:8-11` — the module docstring says the driver is a hand-written stand-in and "no checked mock can be built from its driver class here" → the driver is a checked mock in the new cases and a hand-written stand-in in the base's cases; it still names SRS NFR-11 and AC-2 and holds no `CP-` identifier. Rides Task 3.
- `products/tracker18/tests/unit/test_e2e_webkit.py:6-8` — the module docstring says the stand-ins "import nothing from Playwright" → the new cases import Playwright to build checked mocks, and the base's six stand-ins import nothing from it. Rides Task 3.
- Owed outside this change's reach: `products/tracker18/docs/nfdr.md` QC-90, *verified by* — "As read on 2026-11-24 the walk allows neither unit-test module, so it changes with this entry." goes false once Task 2 lands → "The import walk allows `selenium` in `tests/unit/test_e2e_drivers.py` and `playwright` in `tests/unit/test_e2e_webkit.py`, and fails on either library anywhere else outside the allowed folders." The sentence "The entry starts unmet" stays true: the hand-written stand-ins remain and the class walk does not exist.

## Gate environment inputs

The product's repository tracks no CI configuration, and § 8 of `docs/nfdr.md` records no environment decision, so the sourced evidence names no runner, no decision and no container candidate.

```json
{
  "languages": {"declared": ["python", "javascript", "shell"], "invoked": null},
  "ci": {
    "finding": "none",
    "inventory": "git ls-files, filtered for the names of a CI or build-pipeline configuration (.github, .circleci, .gitlab-ci, .travis, azure-pipelines, Jenkinsfile, buildkite, bitbucket-pipelines, .drone, appveyor, cloudbuild), returned no line; the only Dockerfiles tracked are the two browser images under products/tracker18/images/, which build a browser image and run no pipeline"
  },
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

---

### Task 1: Name the cause from evidence (`load_wait_evidence.md` in the change folder; no product module)

**Dependencies:** None

**What to build:** `system/projects/tracker18/journey/tobiishi/2026-11-24_chrome-steps-wait-for-their-page/load_wait_evidence.md`, the record that names the cause from Chrome runs of the end-to-end layer at the base under load, made with a logging-only diagnostic applied in a disposable copy of the repository. Nothing is committed to the product.

The copy is a fresh clone of the instance repository in a scratch directory made with `mktemp -d`, checked out at the base `991d23d7`. Run its checks in a subshell, `( cd "<scratch>" && … )`, and remove the clone with `rm -rf "<scratch>"` in a command of its own once the output has been read (`<CORE>/roles/CROSS_ROLE.md` § *Every seat*).

The diagnostic logs one line per event to one file in the clone, all of it read by a single script so no round trip comes between the verdict and the reading:

- for every `document_replaced` poll in the Selenium adapter: the base's own verdict, the document's `documentURI`, its `performance.timeOrigin`, its `readyState`, its navigation entry's `loadEventEnd`, and whether it holds the mark;
- for every `NotOnPage` the Selenium adapter raises: which branch raised it (nothing matched, or the one match went stale on both tries), the target, and the same reading of the document at that moment;
- the old page's same reading at mark time.

It changes no verdict, no wait, no bound and no step.

The load is busy processes started from a shell outside the suite, one per logical CPU (`sysctl -n hw.logicalcpu`), each running `yes > /dev/null`, started before the run and stopped by their process ids after it. Read the one-minute load average (the first of the three numbers `sysctl -n vm.loadavg` prints) once the run has started and again just before it ends; each reading must be 10 or more. The suite gains nothing that loads the machine or reads its load.

The command, typed from the clone's root: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs`. Make runs one after another until a run shows a `[chrome]` case failing with `NotOnPage` on the step after a loading step, up to 8. If none shows it, make up to 8 more with two busy processes per logical CPU. If none of the 16 shows the fault, record all 16 and stop, reporting that the cause cannot be named from evidence.

The record gives, for each run: the command; the commit (base `991d23d7` plus the diagnostic diff, quoted word for word); how the load was made; both load-average readings; the outcome line; and, for each failing case, the log lines from its last mark to its `NotOnPage`. It names the cause by which reading the base's wait returned on, says which `NotOnPage` branch fired, and covers both cases the request names (the fill of `#task-title` after Create, and the click on 'Alpha' after 'Projects') or says why one cause accounts for both. Paths and commands in it use placeholders, never the machine's home folder or login name.

The record states one of three outcomes, and the outcome is what Tasks 2, 3 and 4 depend on:

1. **The accepted document is one the new rule rejects:** the marked document by its time origin (the old page, torn down or not), a document at another origin (`about:blank`, the browser's error document), or a document whose load event had not ended. Tasks 2 to 4 exist.
2. **The accepted document was the answer page, fully loaded, and it lacked the element.** The fault is the tracker's. The record gives the answer page's address, the missing element, the command, the commit and what came back. Tasks 2 to 4 do not exist: no test or wait changes, and the change ends with its cause recorded and the result unmet.
3. **Anything else** (the accepted reading passes all five conditions but the element is not found, the fill before the press never landed, …). This design does not cover it. Record it and stop, reporting it as a conflict between the design and what the code does. Do not bend a wait or a lookup to fit it.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `load_wait_evidence.md` records every run made, each with its command, commit, load method, two load-average readings, outcome line, and for each failing case the log lines from its last mark to its `NotOnPage` — a reader finds each of the six items for each run, and finds no run that is missing or set aside.
- `load_wait_evidence.md` quotes the diagnostic diff word for word — a reader checks it adds logging only and alters no verdict, wait, bound or step.
- Every load-average reading in `load_wait_evidence.md` is 10 or more — a reader checks the two readings of each run that is counted as the fault's evidence, and the record says which runs it counts.
- `load_wait_evidence.md` names the cause by the reading the base's wait returned on, says which `NotOnPage` branch fired, and states outcome 1, 2 or 3 — a reader finds each of those three statements, and the cause is written as a reading of the five values `address`, `time_origin`, `complete`, `load_ended` and `holds_mark`.
- `load_wait_evidence.md` covers the fill of `#task-title` after Create and the click on 'Alpha' after 'Projects', or says why one cause accounts for both.
- `load_wait_evidence.md` names no home folder, login name or repository `<owner>/<name>` address — a reader runs the pre-commit hook's check or searches the file for them.
- The change adds nothing under `products/` — `git diff "$(git merge-base main HEAD)" --name-only -- products/` run in the instance worktree lists none of this task's files.

#### Implement

Verified by review — no test.

#### Verification gate

Run `(cd products/tracker18 && uv run --locked ruff format --check . && uv run --locked ruff check . && uv run --locked mypy main.py errors.py domain application persistence web) && uv run --locked --project products/tracker18 pytest products/tracker18/tests/ && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/` from the instance worktree's root (the card's `Test command:`).

Pass criteria: every criterion above is met on reading the diff; the full suite has no new failures. The task has no tests of its own.

---

### Task 2: The import walk allows each adapter's unit-test module its own library (`tests/architecture/test_selenium_imports.py`)

**Dependencies:** Task 1 (its record names outcome 1, which is what puts this task in the change at all)

**What to build:** the two allowed sets the spec states: `selenium` in `tests/e2e/` and `tests/unit/test_e2e_drivers.py`; `playwright` in `tests/e2e/`, `.behave/` and `tests/unit/test_e2e_webkit.py`. An import of either library anywhere else is still a finding. The module docstring and the two walk functions' docstrings state the new sets. Every planted case at the base stays.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_selenium_imports.py`)

- `test_a_selenium_import_in_the_drivers_unit_tests_is_allowed` — layer 6 — fakes: none; a tree planted under `tmp_path` — `selenium` in `tests/unit/test_e2e_drivers.py` gives no finding.
- `test_a_selenium_import_in_the_webkit_unit_tests_is_a_finding` — layer 6 — fakes: none; planted tree — `selenium` in `tests/unit/test_e2e_webkit.py` is found once, naming that module.
- `test_a_playwright_import_in_the_webkit_unit_tests_is_allowed` — layer 6 — fakes: none; planted tree — `playwright` in `tests/unit/test_e2e_webkit.py` gives no finding.
- `test_a_playwright_import_in_the_drivers_unit_tests_is_a_finding` — layer 6 — fakes: none; planted tree — `playwright` in `tests/unit/test_e2e_drivers.py` is found once, naming that module.
- `test_a_module_whose_path_only_starts_like_an_allowed_file_is_still_a_finding` — layer 6 — fakes: none; planted tree — `selenium` in `tests/unit/test_e2e_drivers_extra.py`, and `playwright` in `tests/unit/test_e2e_webkit_extra.py`, are each found.
- The two real-tree tests (`selenium` and `playwright` importers over the product root) pass on the real tree, and every planted case already in the module still passes.

The two "is a finding" cases above hold at the base already and cannot go red; they pin the boundary of the new allowance.

No test name, docstring or comment this task adds holds a `CP-` identifier (QC-11's walk, `tests/architecture/test_trace.py`).

#### Implement

Infer from failing tests.

# Hint: the allowed set for each library becomes the end-to-end folder (and, for `playwright`, `.behave/`) plus one named file. The existing prefix match cannot express a single file, so the allow check needs an exact-path case beside the prefix case.

#### Verification gate

Run `(cd products/tracker18 && uv run --locked ruff format --check . && uv run --locked ruff check . && uv run --locked mypy main.py errors.py domain application persistence web) && uv run --locked --project products/tracker18 pytest products/tracker18/tests/ && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/` from the instance worktree's root (the card's `Test command:`).

Pass criteria: this task's tests pass; no new failures elsewhere, `tests/architecture/test_selenium_imports.py` as a whole included.

---

### Task 3: The shared reading, the judgement, and both adapters' switch (`tests/e2e/pages.py`, `tests/e2e/drivers.py`, `tests/e2e/webkit.py`)

**Dependencies:** Task 1 (the cause its record names is the state this task's adapter cases are written from), Task 2 (this task's unit tests import `selenium` and `playwright`, which the import walk allows only after Task 2)

**What to build:** one rule for telling the answer page, decided in the port's module and read through each library by its adapter. Neither adapter reads the browser's name or branches on it.

- `tests/e2e/pages.py`:
  - `DocumentReading` — a frozen dataclass of plain values: `address: str` (the document's `documentURI`), `time_origin: float`, `complete: bool` (`readyState === 'complete'`), `load_ended: bool` (the first navigation entry exists and its `loadEventEnd` is above 0), `holds_mark: bool`. It holds only `str`, `float` and `bool`, so no library type enters the port.
  - `DocumentReading.from_probe(values: object) -> DocumentReading | None` reads the five values in that order, as the two scripts return them. It gives `None` for any answer that is not a list or tuple of exactly five values, and for one whose time origin is not a number.
  - `DocumentReading.replaces(self, marked: DocumentReading) -> bool` is `True` exactly when the time origins differ, the two addresses share scheme and network location, `complete` and `load_ended` hold, and `holds_mark` is false.
  - `MARK_SCRIPT` — sets `window.__endToEndDocumentMark` to `arguments[0]`, then returns the five values of the document it marked.
  - `READING_SCRIPT` — returns the five values, `holds_mark` being whether `window.__endToEndDocumentMark === arguments[0]`. It replaces `REPLACED_SCRIPT`, which is removed: both adapters imported it by name, so neither adapter's import list names it afterwards.
  - The docstrings of `BrowserSession.mark_document` and `document_replaced` state the tightened contract. `mark_document(mark)` marks the document held now and keeps its reading with that mark. `document_replaced(mark)` is `True` only once the browser holds a document that replaces the one marked with that mark, in `replaces`'s terms. It is `False`, never an error, in five cases: while the marked document is there in any state, torn down included; for a document at another origin; for a document still loading; while the library reports an error; and for a mark the session was not last handed. No port method is added, removed or renamed, and no signature changes.
- `tests/e2e/drivers.py` — `Session.mark_document` runs `MARK_SCRIPT` and keeps the reading it returns, with that mark (`None` when the answer was not a reading). `Session.document_replaced` runs `READING_SCRIPT` and answers `True` only when its reading replaces the kept one. It answers `False` on a `WebDriverException`, on an answer that is not a reading, on a kept reading of `None`, and for a mark other than the one last kept. `mark_document` lets a library error propagate. Every other method, and the stale-element and `NotOnPage` handling of `_on_one` and `_each`, stay as at the base.
- `tests/e2e/webkit.py` — `WebKitSession.mark_document` and `document_replaced` do the same through `page.evaluate`, with the module's `_PAGE_FUNCTION` wrapper as the base uses, so each script's `arguments[0]` is the mark, and with `PlaywrightError` read as "not yet".

The cause Task 1's record names is the state the adapter cases below hold each adapter to. Where the record names more than one state, each state gets its own case. The cases of Task 1's outcome 1 are: the old page's time origin with the mark gone, or `about:blank` complete with no mark.

No test name, docstring or comment this task adds holds a `CP-` identifier (QC-11's walk, `tests/architecture/test_trace.py`).

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_pages.py`, `tests/unit/test_e2e_drivers.py` and `tests/unit/test_e2e_webkit.py`)

In `tests/unit/test_e2e_pages.py`, each layer 1 — fakes: none (plain values):

- `test_a_reading_is_read_from_five_values_in_order` — `DocumentReading.from_probe` reads address, time origin, complete, load ended and holds-mark in that order.
- `test_an_answer_that_is_not_five_values_is_no_reading` — `from_probe` gives `None` for `None`, for a list of four values, for a list of six, and for a string.
- `test_a_five_value_answer_with_a_time_origin_that_is_not_a_number_is_no_reading` — `from_probe` gives `None` for a list of five whose second value is a string.
- `test_a_document_with_another_time_origin_at_the_marked_origin_replaces` — another time origin, the marked document's origin, complete, load ended, no mark: `True`.
- `test_a_document_at_the_same_address_as_the_marked_one_replaces` — the same address and another time origin, otherwise as above: `True`.
- `test_the_old_page_torn_down_does_not_replace` — the marked document's time origin with the mark gone, complete and load ended: `False`.
- `test_the_marked_time_origin_holding_the_mark_does_not_replace` — `False`.
- `test_a_document_between_the_old_page_and_the_answer_page_does_not_replace` — another time origin at `about:blank`, complete, load ended, no mark: `False`.
- `test_the_browsers_own_error_document_does_not_replace` — another time origin at `chrome-error://chromewebdata/`: `False`.
- `test_a_document_at_another_port_does_not_replace` — another time origin at `http://127.0.0.1` on another port: `False`.
- `test_a_document_that_is_not_complete_does_not_replace` — `False`.
- `test_a_complete_document_whose_load_has_not_ended_does_not_replace` — `False`.
- `test_a_document_holding_the_mark_does_not_replace` — `False`.

In `tests/unit/test_e2e_drivers.py`, each layer 1 — fakes: a checked mock of Selenium's `WebDriver`, `create_autospec(WebDriver, spec_set=True, instance=True)`, handed to `Session`'s constructor:

- `test_mark_document_runs_the_mark_script_with_the_mark` — `mark_document(3)` runs `MARK_SCRIPT` with `3`, asserted on the mock's `execute_script` calls.
- `test_document_replaced_runs_the_reading_script_with_the_mark` — `document_replaced(3)` runs `READING_SCRIPT` with `3`.
- `test_the_state_the_cause_names_is_not_the_answer_page` — `execute_script` answers the readings in order: the old page at mark time, then the state Task 1's record names, then the answer page. `document_replaced` is `False` for that state and `True` only for the answer page. The case fails at the base, which accepts the named state.
- `test_a_library_error_on_a_poll_is_not_yet_and_the_next_answer_page_is_true` — a `WebDriverException` from `execute_script` on a poll gives `False`, and the next poll that answers the answer page gives `True`.
- `test_an_answer_that_is_not_a_reading_is_not_yet` — an answer of `None` gives `False`.
- `test_a_mark_other_than_the_last_one_handed_is_not_yet` — `False`.
- `test_a_marking_answer_that_is_not_a_reading_leaves_every_poll_for_that_mark_false` — `False` for every later `document_replaced` on that mark.
- `test_a_second_mark_is_not_satisfied_by_the_first_answer_page` — after `mark_document(2)` on the first answer page, the first answer page's reading gives `False` for mark 2, and a third document's reading gives `True`.
- `test_a_library_error_while_marking_propagates` — a `WebDriverException` from `execute_script` during `mark_document` propagates, as at the base.

In `tests/unit/test_e2e_webkit.py`, each layer 1 — fakes: checked mocks of Playwright's `Page`, `Browser` and `Playwright`, each `create_autospec(<class>, spec_set=True, instance=True)`, handed to `WebKitSession`'s constructor as `page`, `browser` and `library`:

- The same cases as the nine above through `page.evaluate`, with `PlaywrightError` in place of `WebDriverException`. The function each call evaluates wraps the script, and the mark is its argument. That includes the case for the state Task 1's record names.

Every existing case in the three modules stays unchanged, and every new case stands in with a checked mock only: no new class is defined in either adapter's unit-test module, and the base's `FakeElement`, `FakeDriver`, `FakeLocator`, `FakePage`, `FakeBrowser`, `FakeWebKitType`, `FakeLibrary` and `FakeEntryPoint` stay as they are. `tests/unit/test_e2e_legs.py` and the two port tests of `tests/unit/test_e2e_pages.py` pass unchanged.

#### Held by review

- The two port docstrings state the tightened contract, including the five `False` cases — covered by no test, because a docstring asserts nothing. The reader checks the words against the five cases above in the diff.
- `REPLACED_SCRIPT` is gone — covered by no test, since no test names it at the base. The reader checks that `git grep -n REPLACED_SCRIPT -- products/tracker18` prints nothing.
- No sleep, clock read or branch on the browser's name is added to either adapter — held by `tests/architecture/test_harness_timers.py` and `tests/architecture/test_e2e_no_skip.py` as they stand, and by reading the diff.
- The two unit-test module docstrings are corrected as the *Corrections owed* lines above say.

#### Implement

Infer from failing tests.

# Hint: same shape as `PageReport` and `PROBE`: the in-page script returns a plain array in a fixed order, and a classmethod reads it. The origin comparison splits both addresses with `urllib.parse.urlsplit` and compares `(scheme, netloc)`, so `about:blank` (scheme `about`) and `chrome-error://chromewebdata/` never match a tracker page's `http://127.0.0.1:<port>`. In the page, `load_ended` reads `performance.getEntriesByType('navigation')[0]`, treating a missing entry as not ended. The time origin is compared for exact equality: the same document always answers the same value.

#### Verification gate

Run `(cd products/tracker18 && uv run --locked ruff format --check . && uv run --locked ruff check . && uv run --locked mypy main.py errors.py domain application persistence web) && uv run --locked --project products/tracker18 pytest products/tracker18/tests/ && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/` from the instance worktree's root (the card's `Test command:`).

Pass criteria: this task's tests pass; no new failures elsewhere, `tests/unit/test_e2e_legs.py`, the two port tests, `tests/architecture/` and `tests/e2e/` included.

---

### Task 4: The proof runs and their record (`load_wait_evidence.md` in the change folder; no product module)

**Dependencies:** Task 1 (it extends Task 1's record), Task 3 (it runs the changed tree)

**What to build:** the second half of `system/projects/tracker18/journey/tobiishi/2026-11-24_chrome-steps-wait-for-their-page/load_wait_evidence.md`: the proof runs on the committed tree. No run is set aside: a run that exits non-zero is recorded as it came, a run where WebKit's start press missed on every launch included, and the result is then unmet.

- **The changed half of the load proof.** Four runs made the same way as Task 1's: the same command, a disposable clone of the instance repository at the change's head commit, the same logging-only diagnostic adapted to the changed adapter, and the same load. Each is read at a one-minute load average of 10 or more, and none may show the fault. The diagnostic's log shows which reading each loading step returned on.
- **The result.** Three runs of `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs`, typed from the instance root on the change's worktree, one after another, with no busy processes. Each must exit 0 with all 50 tests PASSED, no `SKIPPED`, `XFAIL`, `XPASS` or `RERUN` line, and exactly one release line each for Chrome, Firefox and WebKit, in that order.
- **The card's command.** The card's `Test command:` exits 0.
- **The collection.** `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ --collect-only -q` lists the base's 50 ids (16 under each of `[chrome]`, `[firefox]` and `[webkit]`, and 2 with no browser id), and the five test modules under `tests/e2e/` are unchanged.

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `load_wait_evidence.md` records four load-proof runs, each with its command, the clone's commit, the diagnostic diff adapted to the changed adapter, how the load was made, two load-average readings of 10 or more, the outcome line and the reading each loading step returned on — and none of the four shows a `[chrome]` case failing with `NotOnPage`; a reader finds all four, and any that does show the fault is recorded as it came.
- `load_wait_evidence.md` records three result runs, each with its command and its exit status — and each shows exit 0, `50 passed` (all 50 ids PASSED), no line reading `SKIPPED`, `XFAIL`, `XPASS` or `RERUN`, and one release line each for Chrome, Firefox and WebKit, in that order. A run that fails any of these is recorded with what came back, and the record says the result is unmet.
- `load_wait_evidence.md` records the card's `Test command:` and its exit status, 0.
- `load_wait_evidence.md` records the collection listing: 50 ids, 16 under each browser id and 2 with none.
- The five test modules under `tests/e2e/` are unchanged byte for byte — `git diff "$(git merge-base main HEAD)" -- products/tracker18/tests/e2e/test_first_project.py products/tracker18/tests/e2e/test_tasks.py products/tracker18/tests/e2e/test_unreadable_data.py products/tracker18/tests/e2e/test_start_command.py products/tracker18/tests/e2e/test_smoke.py`, run in the instance worktree, prints nothing.
- Nothing under `main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/` or `images/` changed — `git diff "$(git merge-base main HEAD)" --name-only -- products/tracker18/main.py products/tracker18/errors.py products/tracker18/domain products/tracker18/application products/tracker18/persistence products/tracker18/web products/tracker18/images`, run in the instance worktree, prints nothing.
- `load_wait_evidence.md` names no home folder, login name or repository `<owner>/<name>` address — a reader searches the file for them.

#### Implement

Verified by review — no test.

#### Verification gate

Run `(cd products/tracker18 && uv run --locked ruff format --check . && uv run --locked ruff check . && uv run --locked mypy main.py errors.py domain application persistence web) && uv run --locked --project products/tracker18 pytest products/tracker18/tests/ && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/` from the instance worktree's root (the card's `Test command:`).

Pass criteria: every criterion above is met on reading the diff; the full suite has no new failures. The task has no tests of its own.
