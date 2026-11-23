# Tech Lead instruction — carried-e2e-through-browsers: tracker17's four end-to-end test files, carried into tracker18 and run in Chrome, Firefox and headless WebKit

**Category:** nfdr
**Behaviour:** changing
**Language resolution:** Python — step 1, `project.md` `Languages:` — packet README.md opened, and every concern file it routes read (`toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `environment.md`, and `testing_python.md` with `testing_doctrine.md` for testing); JavaScript — step 1, `project.md` `Languages:` — packet README.md opened, and no `.js`, `.mjs` or `.cjs` file changes (the in-page scripts are strings held in Python), so its concern files bind nothing here; Shell — step 1, `project.md` `Languages:` — packet README.md opened, and no `.sh` file changes, so its concern files bind nothing here
**Product root:** `products/tracker18` — every path below is relative to it.
**Scope:** Carry tracker17's `test_first_project.py` (10 of 11 tests), `test_tasks.py` (5), `test_unreadable_data.py` (1) and `test_start_command.py` (1) into `tests/e2e/`, and give the harness what they need in all three legs. The tracker's own code, `images/`, `test_smoke.py`, the run's own tracker, the legs, the release lines and every existing failure message do not change.

---

## Project layout

```
products/tracker18/
  tests/
    e2e/
      tracker_ports.py            ← new
      targets.py                  ← new
      matching.py                 ← new
      waiting.py                  ← new
      failures.py                 ← modified
      tracker_child.py            ← modified
      tracker.py                  ← modified
      pages.py                    ← modified
      way_across.py               ← modified (modified signature)
      legs.py                     ← modified (modified signature)
      conftest.py                 ← modified
      drivers.py                  ← modified
      webkit.py                   ← modified
      test_first_project.py       ← new
      test_tasks.py               ← new
      test_unreadable_data.py     ← new
      test_start_command.py       ← new
    unit/
      test_e2e_tracker_ports.py   ← new
      test_e2e_targets.py         ← new
      test_e2e_matching.py        ← new
      test_e2e_waiting.py         ← new
      test_e2e_failures.py        ← modified
      test_e2e_pages.py           ← modified
      test_e2e_webkit.py          ← modified
      test_e2e_legs.py            ← modified
    integration/
      test_e2e_tracker_ports.py   ← new
      test_e2e_waiting.py         ← new
      test_e2e_tracker.py         ← modified
      test_e2e_way_across.py      ← modified
      test_e2e_without_runtime.py ← modified
```

Unchanged: `main.py`, `errors.py`, `domain/`, `application/`, `persistence/`, `web/`, `images/`, `pyproject.toml`, `uv.lock`, `tests/e2e/test_smoke.py`, `tests/e2e/containers.py`, `runtime.py`, `releases.py`, and every test under `tests/architecture/`. No `__init__.py` is created: neither `tests/` nor `tests/e2e/` has one today.

`docs/SDD.md` § 3's parts table was read: no part owns test code, so placement follows `change_design.md` §2 and NFDR QC-74 (everything that drives a browser sits under `tests/e2e/`, each library behind one adapter module). `docs/nfdr.md` § 1.2's import graph is the product parts' and does not change.

Every new module and every new test module opens with a docstring in its neighbours' form: it names the SRS requirement or acceptance criterion it serves (`NFR-11` and `AC-2` for the harness) and the NFDR rules it keeps. No docstring or comment holds a `CP-` identifier, a `T<n>` or `P<n>` form, or a path in tracker17's copy: the pointer test `tests/architecture/test_trace.py` refuses each.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task cut:** the design's eighteen sub-jobs (A to R) are sixteen tasks here. Sub-jobs B, L and M are one task, Task 9, because `change_design.md` §3's atomic-landing edge `B + L + M` leaves no green point between them. Every other sub-job is its own task, and Q (the start-command test) is last, see *Reordered*.
- **Reordered:** Q has no dependency and the design lists it in the parallel start. It is Task 16 here so that the station's checks (§5 row T21), which need all four carried files in place, are the gate of the last task. R is Task 12, before the three carried browser files, for the design's own reason: today's literal count of 2 fails once one more browser test is in `tests/e2e/`. R is placed by task number alone; no later task names it under `Dependencies:`, because none uses anything R makes.
- **Type upgraded:** `Target.kind` is a closed set of three values (`CSS`, `ROLE`, `LABEL`). Task 4 makes it an `Enum` (`TargetKind`) whose members are also importable as the module constants `CSS`, `ROLE`, `LABEL`, so Tasks 10 and 11 name them as the design writes. `conventions.md` § *Constructs* requires an `Enum` for a closed value set.
- **Behaviour added (Task 3):** the design maps sub-job C to the rows for E and gives it no row of its own. The optional port argument is a behaviour of its own that a layer-2 test can assert with a real child, so Task 3 carries `test_the_child_listens_on_the_port_it_is_given`. Without it the task would have nothing to fail first.
- **Behaviour added (Task 8):** `stop_all` stops "every tracker it started that is still running", and the design's row does not say a tracker already stopped is left alone; `test_stop_all_leaves_a_tracker_that_already_stopped_alone` is added. `stop()` "closes its port however the tracker ended", and the row's `TrackerDidNotStop` case does not say so; the port is asserted closed after that raise too.
- **Behaviour added (Task 9):** `DrivenBrowser`'s pass-throughs (`reload` … `press`) have no row in §5. One behaviour is added: each forwards its arguments to the session and returns what the session answered, with the mock built from the port.
- **Shape — Task 10 (`drivers.py`):** `No spec tests — implement per project layout above.` The design proves the Selenium adapter only through the carried tests in the Chrome and Firefox legs (§5 T11 and *The adapters are proved at layer 5*): a layer-1 test needs a checked mock built from Selenium's classes, which `test_selenium_imports.py` refuses outside `tests/e2e/`, and hand-written stand-ins would have no contract suite. Its gate is the card's command plus the property that Tasks 13 to 15 reach every new method.
- **Shape — Task 11 (`webkit.py`):** only the two rows §5 T12 gives are layer-1 behaviours. Every other `WebKitSession` method is held by review in the task's `#### Held by review`, for the same reason as Task 10.
- **Shape — Tasks 12 to 16, already green:** the subject of each already satisfies its behaviours. Task 12's assertion reads its count from the run's own collection, so it is true at the base (2 ids, 2 errors) as well as after the carried files land. Tasks 13 to 16 are tests of the tracker, which is unchanged, run through harness the earlier tasks build; no test of them can be written to fail first. Each carries a `Reason:` line.
- **Findings, not failures:** a carried test that fails in one leg because the browser or the tracker does something different is a finding (CP-803, CP-815): the test stays as tracker17's check is, and the finding goes into Developer Review Notes naming the test, the browser, the release its line names, what the browser did, what the test expected, and the record it bears on (ADR-0001 for CP-802). A failure that comes from a harness method misbehaving is a defect in Tasks 10 or 11 and is fixed there. The raising of a finding on the decision log's companion is read from those notes by a later stage; this plan assigns it to none, and no task writes a record.
- **Contract reconciled (Task 16):** the spec's CP-811 says the test starts the command "as the operator types it, `python3 main.py`". The design runs the suite's own interpreter with `main.py` as its only argument, as tracker17's test did. Kept, because `testing_doctrine.md` § *A test reads nothing of the machine it runs on* forbids depending on whichever `python3` the machine's path finds first, and what CP-811 asserts (status, the two streams, the location, the held address) does not depend on which interpreter runs the same code.
- **Contract reconciled (Task 12):** CP-816 says 32 errors "once the carried files are in place". The design reads the count from the run's own collection and the station's check reads the 32. Kept: a literal 32 would fail the next change that adds a browser test for nothing it broke.
- **Hint carried, not rewritten:** every non-`None` row of `change_design.md` §4 is carried as a `# Hint:` block, in the design's words, less its citations of records. Rows C, D and M read `None` and carry none. A hint follows its task's marker line, and the marker's text is unchanged.
- **Dependencies:** each task names only what it uses. Task 9 uses `Trackers` (Task 8) through `conftest.py`, and the carried files use the fixtures, the targets and the adapters, so Tasks 13 to 16 name those. Tasks 10 and 11 are not named by Task 9, which hands a session only through the port.

## Corrections owed while there

- `products/tracker18/tests/e2e/tracker_child.py:5` — the module docstring says the address handed to the product's own start is "the loopback with port 0" → it says port 0 when no port is given, and the port given otherwise. Rides Task 3 (that task already opens this file).
- `products/tracker18/tests/e2e/tracker.py:1` — the module docstring describes only "the end-to-end run's own tracker" → it also describes a test's own tracker and the registry of ports. Rides Task 8 (that task already opens this file).
- `products/tracker18/tests/e2e/way_across.py:7` — the module docstring says the proxy "forwards to the one tracker address it is given" → it forwards to any tracker port open in the registry when the request arrives. Rides Task 9 (that task already opens this file).
- `products/tracker18/tests/e2e/conftest.py:12` — the module docstring says "It holds the run's one tracker" → it holds the run's tracker (`runs_tracker`), the registry, the clock and a test's own trackers. Rides Task 9 (that task already opens this file).
- Owed outside this change's reach: `docs/adr/0009-drive-chrome-and-firefox-from-images-and-headless-webkit-through-playwright-in-place-of-safari.md` § Decision ("every test runs once in each") and `docs/SDD.md` § 4 TS-1 ("`uv run pytest tests/e2e/` runs every test once in Chrome, once in Firefox and once in WebKit") — two carried tests open no page and run once with no browser id → "every test that opens a page runs once in Chrome, once in Firefox and once in WebKit; a test that opens no page runs once".
- Owed outside this change's reach: `docs/nfdr.md` § 1.1, QC-11 — "The entry point's opening docstring … names … the test modules that check it" goes false for `domain/projects.py` and `domain/tasks.py`, which this change may not edit, because the carried modules check them → each of those entry points names the carried module that checks it, in a change that may edit `domain/`. Already handed on in this folder's `deferred_decisions.md` (*The entry points naming the carried test modules*).

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript", "shell"], "invoked": null},
  "ci": {
    "finding": "none",
    "inventory": "git ls-files in the product's worktree, filtered case-insensitively for .github, .gitlab-ci, .circleci, Jenkinsfile, azure-pipelines, .travis, bitbucket-pipelines, buildkite, .drone, woodpecker, appveyor and cloudbuild, printed no line (exit status 1)"
  },
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

---

### Task 1: The registry of test trackers' ports (`tests/e2e/tracker_ports.py`)

**Dependencies:** None

**What to build:** `TrackerPorts`, the registry of the ports of the trackers the run started, open or closed; `loopback_port()`, which asks the machine for a free loopback port; `split_address`, the one reading of a loopback tracker address; and the constants `OPERATORS_PORT = 8018` and `LOOPBACK = "127.0.0.1"`.

- `TrackerPorts` has `open(port: int) -> None`, `close(port: int) -> None`, `is_open(port: int) -> bool` and `was_used(port: int) -> bool`. A port once opened stays used after it is closed. It is safe to read from the way across's threads while a test writes it.
- `loopback_port() -> int` is a port the machine reports free on `127.0.0.1` at the moment asked. It is the adapter: the composition root hands it in.
- `split_address(address: str) -> tuple[int, str] | None` is the port of an address that begins `http://127.0.0.1:`, then digits, then nothing, or `/…`, or `?…`, together with what follows the origin; `None` for any other address, a port above 65535 included.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_tracker_ports.py` and `tests/integration/test_e2e_tracker_ports.py`)

- `test_an_opened_port_is_open_and_used` — layer 1 Unit — fakes: none — `is_open` and `was_used` are both true after `open`
- `test_a_closed_port_is_not_open_and_is_still_used` — layer 1 Unit — fakes: none — after `open` then `close`, `is_open` is false and `was_used` is true
- `test_a_port_never_opened_is_neither_open_nor_used` — layer 1 Unit — fakes: none
- `test_closing_one_port_leaves_another_open` — layer 1 Unit — fakes: none
- `test_split_address_reads_the_port_and_the_rest_of_an_address` — layer 1 Unit — fakes: none — `http://127.0.0.1:<port>` gives `(port, "")`; `…/` gives `(port, "/")`; `…/x?y` gives `(port, "/x?y")`; `…?y` gives `(port, "?y")`
- `test_split_address_gives_none_for_an_address_that_is_not_a_loopback_tracker` — layer 1 Unit — fakes: none — `localhost`, another host, another scheme, no digits, text straight after the digits and a port above 65535 each give `None`
- `test_loopback_port_returns_a_port_a_test_can_bind` — layer 2 Integration — fakes: none — a real loopback socket; the port is not 0 and a socket binds on `127.0.0.1` at it

#### Held by review

- `TrackerPorts` is guarded by one lock — no test asserts it: a race is not a deterministic red. The rule is held by reading the diff: one lock, taken in every method, over the two sets.

#### Implement

Infer from failing tests.

# Hint: One lock guards two sets, the open ports and the ports ever opened. `loopback_port` binds a socket to `("127.0.0.1", 0)`, reads the port the machine gave it, and closes it. `split_address` checks a literal prefix constant beginning `http://127.0.0.1:` and then a full match of digits followed by nothing or by `/` or `?`, so QC-86's walk reads a loopback host.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_tracker_ports.py products/tracker18/tests/integration/test_e2e_tracker_ports.py`, then the card's `Test command:` from the worktree root:

`(cd products/tracker18 && uv run --locked ruff format --check . && uv run --locked ruff check . && uv run --locked mypy main.py errors.py domain application persistence web) && uv run --locked --project products/tracker18 pytest products/tracker18/tests/ && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`

Pass criteria: this task's tests pass; the card's command exits 0 with no new failures elsewhere.

---

### Task 2: Six named failures (`tests/e2e/failures.py`)

**Dependencies:** None

**What to build:** six new failures, each deriving from `errors.AppError` directly (none is a leg that could not start, so none derives from `LegDidNotStart`), each composing its message from its fields in the words `change_text.md` gives. The existing failures, their words and their bases do not change.

- `TrackerWroteNoFirstLine(output: str)` — a test's own tracker ended, or wrote no whole first line within the bound; `output` is what it wrote on both streams.
- `NoPortForTracker()` — every port the probe offered within its tries was 8018 or one the run had used; no tracker was started.
- `TrackerDidNotStop(address: str, seconds: float)` — a test's own tracker was still running when the bound after its SIGINT passed, and was killed.
- `NotOnPage(target: str, count: int)` — a step that reads or acts on one element found `count` for the target described: `0`, or more than one.
- `WaitedPastBound(expected: str, seconds: float)` — a wait whose condition did not hold within its bound; `expected` says what was waited for, a new page after a step and a page load included.
- `NotATrackerAddress(address: str)` — a test asked the browser to open an address that is not at `127.0.0.1` and the port of a tracker open in the registry.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_failures.py`)

- `test_each_new_failure_derives_from_app_error_and_not_from_leg_did_not_start` — layer 1 Unit — fakes: none — each of the six
- `test_tracker_wrote_no_first_line_carries_what_the_tracker_wrote` — layer 1 Unit — fakes: none — the message is `change_text.md`'s words with `output` in them
- `test_no_port_for_tracker_message_is_change_texts_words` — layer 1 Unit — fakes: none
- `test_tracker_did_not_stop_names_the_address_and_the_seconds` — layer 1 Unit — fakes: none
- `test_not_on_page_says_none_was_found_for_a_count_of_zero_and_that_several_were_for_more` — layer 1 Unit — fakes: none — both forms of `change_text.md`, each naming the target described
- `test_waited_past_bound_names_what_was_waited_for_and_the_seconds` — layer 1 Unit — fakes: none — a new page after a step and a page load among the `expected` values
- `test_not_a_tracker_address_names_the_address` — layer 1 Unit — fakes: none

#### Implement

Infer from failing tests.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_failures.py`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: this task's tests pass; the card's command exits 0 with no new failures elsewhere.

---

### Task 3: The child program's optional port (`tests/e2e/tracker_child.py`)

**Dependencies:** Task 1 (its test picks a free port with `loopback_port`)

**What to build:** `python -B -m tests.e2e.tracker_child <location> [<port>]` starts `main.start` on `("127.0.0.1", <port>)`, `<port>` being `0` when absent, at the location. The run's own tracker, started with no port, starts exactly as today.

#### Behaviours to verify (developer adds tests to `tests/integration/test_e2e_tracker.py`)

- `test_the_child_listens_on_the_port_it_is_given` — layer 2 Integration — fakes: none — a real child over a location in `tmp_path`, started with a port `loopback_port()` gave; its first line names that port
- `test_the_child_started_with_no_port_picks_one_of_its_own` — layer 2 Integration — fakes: none — the existing run's-tracker tests keep passing unchanged

#### Implement

Infer from failing tests.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_e2e_tracker.py`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: this task's tests pass and the existing tests of the run's own tracker pass unchanged; the card's command exits 0.

---

### Task 4: The description of an element a step looks for (`tests/e2e/targets.py`)

**Dependencies:** None

**What to build:** a frozen `Target` with `kind`, `text`, `role` and `scope`, built only by `css(selector: str)`, `role(role: str, name: str)` and `label(text: str)`. `role` accepts only `button` and `link`, the two roles the carried tests look up; any other raises `ValueError`. `Target.within(scope: Target) -> Target`; `Target.candidates -> tuple[str, ...]`, the selectors of the elements that can be the target before a browser narrows them; `Target.describe() -> str`, the target in the words `change_text.md` gives for a failure message, its scope read outward. `kind` is a `TargetKind` enum with `CSS`, `ROLE` and `LABEL`, which the module also exports as constants of those names. No lookup happens here, and no Selenium or Playwright type appears.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_targets.py`)

- `test_each_constructor_builds_its_kind_of_target` — layer 1 Unit — fakes: none — `css`, `role` and `label`
- `test_role_refuses_a_role_other_than_button_and_link` — layer 1 Unit — fakes: none — expects `ValueError`
- `test_within_keeps_both_the_target_and_its_scope` — layer 1 Unit — fakes: none
- `test_describe_names_the_selector_the_role_and_name_or_the_label_and_its_scope` — layer 1 Unit — fakes: none — in `change_text.md`'s words, a scope read outward
- `test_candidates_for_a_button_a_link_and_a_label_are_the_selectors_of_the_elements_that_can_be_it` — layer 1 Unit — fakes: none — one case per kind

#### Implement

Infer from failing tests.

# Hint: The candidates for `button` are `button`, `input` of type `button`, `submit`, `reset` or `image`, and `[role=button]`; for `link`, `a[href]`, `area[href]` and `[role=link]`; for a label, `input`, `select`, `textarea` and `[role=textbox]`. They are what the Selenium adapter narrows by the browser's computed role and label.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_targets.py`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: this task's tests pass; the card's command exits 0 with no new failures elsewhere.

---

### Task 5: The text comparisons of tracker17's checks (`tests/e2e/matching.py`)

**Dependencies:** None

**What to build:** pure text comparisons, no browser. `normalized(text: str) -> str`; `has_text(actual: str, expected: str) -> bool` (equal once both are normalised); `contains_text(actual: str, expected: str) -> bool` (contains, once both are normalised); `name_matches(name: str, wanted: str) -> bool` (contains, once both are normalised, and case is ignored).

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_matching.py`)

- `test_normalized_trims_collapses_whitespace_and_drops_zero_width_spaces` — layer 1 Unit — fakes: none — spaces, tabs and line breaks in a run become one space
- `test_has_text_holds_for_equal_text_once_normalised_and_is_case_sensitive` — layer 1 Unit — fakes: none — `has_text("  Alpha  ", "Alpha")` holds and `has_text("Alpha", "alpha")` does not
- `test_contains_text_holds_both_ways_once_normalised` — layer 1 Unit — fakes: none — contained and not contained
- `test_name_matches_ignores_case_and_accepts_a_contained_name` — layer 1 Unit — fakes: none
- `test_name_matches_refuses_a_name_that_is_not_contained` — layer 1 Unit — fakes: none

#### Implement

Infer from failing tests.

# Hint: `normalized` is Playwright's string-matcher normalisation, the one tracker17's `to_have_text`, `to_contain_text` and `to_have_accessible_description` applied to both sides: drop zero-width spaces, trim, and turn each run of whitespace into one space. `name_matches` is Playwright's non-exact `get_by_role` and `get_by_label` name match: normalised, case ignored, contained.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_matching.py`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: this task's tests pass; the card's command exits 0 with no new failures elsewhere.

---

### Task 6: The one bound, the one wait loop and the clock (`tests/e2e/waiting.py`)

**Dependencies:** Task 2 (`NotOnPage`, `WaitedPastBound`)

**What to build:** `WAIT_BOUND_SECONDS = 15` and `WAIT_POLL_SECONDS`, the pause between two tries. `Clock`, a plain class (never a `Protocol`): `now() -> float`, a monotonic reading in seconds, and `sleep(seconds: float) -> None`; its bodies are the real clock. `wait_until(condition: Callable[[], bool], expected: str, *, clock: Clock) -> None` returns as soon as `condition()` is true; a `NotOnPage` raised by `condition()` counts as not yet, and any other error propagates; it raises `WaitedPastBound(expected, WAIT_BOUND_SECONDS)` once the clock has passed the bound with the condition still not true. No assertion anywhere compares an elapsed time (NFDR QC-48).

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_waiting.py` and `tests/integration/test_e2e_waiting.py`)

- `test_wait_until_returns_without_pausing_when_the_condition_is_true_at_once` — layer 1 Unit — fakes: `clock`, a checked mock of `Clock` (`create_autospec(Clock, spec_set=True, instance=True)`) handed to `wait_until`, whose `now` answers the times the test sets — `sleep` is never called
- `test_wait_until_pauses_the_poll_interval_between_tries_until_the_condition_turns_true` — layer 1 Unit — fakes: `clock`, as above — `sleep` receives `WAIT_POLL_SECONDS` each time
- `test_wait_until_raises_waited_past_bound_naming_expected_and_the_bound_once_now_has_passed_it` — layer 1 Unit — fakes: `clock`, as above — expects `WaitedPastBound`
- `test_wait_until_makes_a_try_before_it_judges_the_bound` — layer 1 Unit — fakes: `clock`, as above — a condition already true when `now` is past the bound passes; a false one raises only after its try
- `test_a_not_on_page_from_the_condition_counts_as_not_yet` — layer 1 Unit — fakes: `clock`, as above
- `test_any_other_error_from_the_condition_propagates_on_the_try_that_raised_it` — layer 1 Unit — fakes: `clock`, as above
- `test_the_real_clock_has_moved_on_after_a_short_sleep` — layer 2 Integration — fakes: none — the real clock; `Clock().now()` is at least the pause later after `Clock().sleep` of a short pause, with no assertion on how far it moved (QC-48)

#### Implement

Infer from failing tests.

# Hint: Read the deadline from the clock once, before the first try; try, then pause `WAIT_POLL_SECONDS`, until the condition holds or the clock has passed the deadline. A try is always made before the bound is judged, so a condition already true never waits. `Clock`'s two bodies are `time.monotonic` and `time.sleep`.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_waiting.py products/tracker18/tests/integration/test_e2e_waiting.py`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: this task's tests pass; the card's command exits 0 with no new failures elsewhere.

---

### Task 7: The port's steps, the page's loads and the in-page scripts (`tests/e2e/pages.py`)

**Dependencies:** Task 4 (`Target`, in the port's signatures)

**What to build:** the port's new contract and the library-free values and scripts both adapters share. `PROBE`, `PageReport`, `page_opened` and the four existing port methods do not change.

- `BrowserSession` gains these methods, each raising `NotImplementedError` in the port and each implemented by both adapters, `t` being a `Target`: `reload() -> None`; `address() -> str` (the document's address); `title() -> str`; `content() -> str` (the document's markup as the browser serialises it); `count(t) -> int`; `texts(t) -> list[str]` (each match's text content, character for character); `rendered_texts(t) -> list[str]`; `dom_properties(t, name: str) -> list[object]`; `value(t) -> str`; `dom_attribute(t, name: str) -> str | None` (the attribute as the markup wrote it); `computed_style(t, name: str) -> str`; `visible(t) -> bool`; `focused(t) -> bool` (the match is the document's focused element); `description(t) -> str` (its accessible description); `focused_property(name: str) -> object` (`None` when nothing has focus); `loads() -> PageLoads`; `fill(t, value: str) -> None`; `type_keys(t, text: str) -> None` (each character a key press); `press(t, key: str) -> None` (`"Enter"` or one character); `click(t) -> None`; `mark_document(mark: int) -> None`; `document_replaced(mark: int) -> bool` (true once the document the mark was set on is gone and the one that replaced it has finished loading; false, never an error, while the old document is still there or being torn down). The multi-element reads return one entry per match in document order. Every other method that takes `t` raises `NotOnPage(t.describe(), n)` unless exactly one element matches. `open` and `reload` raise `WaitedPastBound` when the page has not loaded within `WAIT_BOUND_SECONDS`.
- A frozen `PageLoads(document_status: int | None, answers: dict[str, int | None], failed: list[str])`, built by one pure constructor from what an adapter's browser reported: the document's own status, the status of each other load by its full address, the addresses the browser reported failed, and the addresses of the stylesheets, scripts and images the document names. `None` stands where the browser reported no status. `failed` is every address reported failed that has no answer, then every named resource with no load reported, each once. `PageLoads.from_probe(values)` builds it from `LOADS_PROBE`'s three lists.
- `ReportedLoads`, the loads of the current document, fed from a library's events as plain values: `navigation_started() -> None` (forgets every earlier load), `answered(address: str, status: int, *, is_document: bool) -> None`, `failed(address: str) -> None` and `loads(named: list[str]) -> PageLoads`.
- The in-page scripts, each written once as a script body that reads its element as `arguments[0]` and a handed value as `arguments[1]`: `DESCRIPTION_SCRIPT`, `VISIBLE_SCRIPT`, `FILL_SCRIPT`, `IS_FOCUSED_SCRIPT`, `FOCUSED_PROPERTY_SCRIPT`, `COMPUTED_STYLE_SCRIPT`, `PROPERTY_SCRIPT`, `MARK_SCRIPT`, `REPLACED_SCRIPT`, `LOADS_PROBE` and `NAMED_RESOURCES_SCRIPT`.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_pages.py`)

- Every existing test of the file keeps passing with its assertions unchanged.
- `test_page_loads_keep_statuses_as_reported_and_key_answers_by_full_address` — layer 1 Unit — fakes: none
- `test_an_unreported_status_is_none_never_zero_and_never_a_pass` — layer 1 Unit — fakes: none
- `test_a_load_reported_failed_with_no_answer_is_failed` — layer 1 Unit — fakes: none
- `test_a_load_reported_failed_that_was_also_answered_is_not_failed` — layer 1 Unit — fakes: none — WebKit's 404 stylesheet
- `test_a_named_resource_with_no_load_reported_is_failed` — layer 1 Unit — fakes: none
- `test_a_404_answer_and_the_documents_own_503_are_not_failed` — layer 1 Unit — fakes: none
- `test_each_failure_is_listed_once_reported_failures_first_then_named_resources` — layer 1 Unit — fakes: none
- `test_from_probe_reads_the_three_lists_of_loads_probe_and_a_timing_entry_with_status_0_is_a_reported_failure` — layer 1 Unit — fakes: none
- `test_reported_loads_keeps_only_the_loads_after_the_last_navigation_started` — layer 1 Unit — fakes: none
- `test_reported_loads_takes_the_documents_status_from_the_answer_marked_as_the_documents_and_gives_none_before_any_answer` — layer 1 Unit — fakes: none
- `test_each_new_session_method_raises_not_implemented_on_the_port` — layer 1 Unit — fakes: none — one case per method named above

#### Held by review

- The in-page scripts (`DESCRIPTION_SCRIPT`, `VISIBLE_SCRIPT`, `FILL_SCRIPT`, `IS_FOCUSED_SCRIPT`, `FOCUSED_PROPERTY_SCRIPT`, `COMPUTED_STYLE_SCRIPT`, `PROPERTY_SCRIPT`, `MARK_SCRIPT`, `REPLACED_SCRIPT`, `LOADS_PROBE`, `NAMED_RESOURCES_SCRIPT`) are JavaScript held as Python strings, and no layer-1 test can run JavaScript. They are proved by the carried tests in each leg (Tasks 13 to 15). The one rule held by reading the diff: each is written once, here, and neither adapter writes a script of its own for the same read.

#### Implement

Infer from failing tests.

# Hint: **Loads:** `LOADS_PROBE` reads the browser's own Navigation Timing and Resource Timing entries (`performance.getEntriesByType('navigation')` and `('resource')`) with each `responseStatus`, never a second request, plus the addresses of every `link[href]`, `script[src]` and `img[src]` the document names; `NAMED_RESOURCES_SCRIPT` is that last list alone. A `responseStatus` the browser does not report is `None`, never `0` and never a pass; a timing entry with status `0` is a reported failure. **Description:** compute it in the page as W3C *Accessible Name and Description Computation 1.2* § 4.3 does for a description, as Playwright's injected script did for tracker17: `aria-describedby`'s referenced elements, each by its text alternative, hidden ones included because they are referenced, joined by a space; else `aria-description`; else `title` when it did not give the name; flattened as that computation flattens it. **Visible:** Playwright's rule, a non-empty bounding box and a computed `visibility` other than `hidden`. **Fill:** focus the element, set its value through the element type's own `value` setter, then dispatch bubbling `input` and `change` events, so the field holds exactly the value given, the empty value included. **Mark:** `MARK_SCRIPT` sets one property of the page's global object to the mark; `REPLACED_SCRIPT` is true when that property does not hold the mark and `document.readyState` is `complete`. A new document has a new global object, so the property is gone from it. **Focused property, computed style, property:** read off `document.activeElement` (or `null`), `getComputedStyle(element).getPropertyValue(name)` and `element[name]`.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_pages.py`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: this task's tests pass; the card's command exits 0 with no new failures elsewhere.

---

### Task 8: A test's own tracker (`tests/e2e/tracker.py`)

**Dependencies:** Task 1 (`TrackerPorts`, `OPERATORS_PORT`), Task 2 (`TrackerWroteNoFirstLine`, `NoPortForTracker`, `TrackerDidNotStop`), Task 3 (the child's port argument)

**What to build:** `StartedTracker`, one test's tracker, and `Trackers`, which starts them and stops those still running. `RunningTracker`, `running_tracker` and `READY_LINE` do not change, and the run's own tracker's command line stays as it is.

- `StartedTracker` has `host: str` (always `"127.0.0.1"`), `port: int`, `location: Path`, `first_line: str` (the first line the tracker wrote to standard output, without its line break, whatever it says), `address` (`http://127.0.0.1:<port>`, no trailing `/`), `saved_file` (`location / "tracker.json"`), and `stop() -> tuple[int, str]`, which sends SIGINT and returns the exit status and everything the tracker wrote to its error stream, closes its port in the registry however the tracker ended, and raises `TrackerDidNotStop` past the bound, after the kill.
- `Trackers(*, launch, python, product_root, ports, probe_port)`, each collaborator required and none defaulted. `start(location: Path) -> StartedTracker` picks a port with `probe_port` that is neither `OPERATORS_PORT` nor `ports.was_used`, starts the child on it, reads the first line within the bound, opens the port in the registry, and raises `TrackerWroteNoFirstLine` when no whole first line comes, or `NoPortForTracker`, with no child started, when the tries run out. `stop_all() -> None` stops every tracker it started that is still running.

#### Behaviours to verify (developer adds tests to `tests/integration/test_e2e_tracker.py`)

The existing tests of the run's own tracker keep passing, unchanged.

- `test_a_started_tracker_answers_at_its_address_on_its_own_port_not_8018` — layer 2 Integration — fakes: none — a real child over a location in `tmp_path`
- `test_first_line_is_the_ready_line_naming_the_address_before_the_location_and_saved_file_is_tracker_json_in_the_location` — layer 2 Integration — fakes: none — neither the address nor the location ends in `/`
- `test_over_a_damaged_tracker_json_the_start_does_not_raise_and_first_line_is_the_unreadable_data_line` — layer 2 Integration — fakes: none
- `test_stop_returns_status_0_and_an_empty_error_stream_and_closes_the_port_in_the_registry` — layer 2 Integration — fakes: none
- `test_a_second_tracker_starts_over_the_same_location_after_the_first_stopped` — layer 2 Integration — fakes: none
- `test_stop_all_stops_a_tracker_still_running_and_closes_its_port` — layer 2 Integration — fakes: none
- `test_stop_all_leaves_a_tracker_that_already_stopped_alone` — layer 2 Integration — fakes: none
- `test_with_the_probe_answering_8018_then_a_used_port_then_a_free_one_the_tracker_listens_on_the_free_one` — layer 2 Integration — fakes: `probe_port`, a checked mock of `loopback_port` (`create_autospec`) handed to `Trackers`, answering those three ports in turn
- `test_with_the_probe_answering_only_8018_no_port_for_tracker_is_raised_and_no_child_starts` — layer 2 Integration — fakes: `probe_port`, as above; `launch`, a checked mock of the process start, which receives no call — expects `NoPortForTracker`
- `test_a_child_that_writes_no_line_raises_tracker_wrote_no_first_line_carrying_what_it_wrote` — layer 2 Integration — fakes: `launch` is the real process start, over a program the test wrote that prints on its error stream and exits
- `test_a_program_that_prints_a_first_line_and_ignores_sigint_makes_stop_raise_tracker_did_not_stop_once_the_bound_has_passed` — layer 2 Integration — fakes: `launch` is the real process start, over a program the test wrote — the tracker is no longer running afterwards and its port is closed in the registry

#### Implement

Infer from failing tests.

# Hint: Launch `[python, "-B", "-m", CHILD_MODULE, str(location), str(port)]` from `product_root`, with standard output and the error stream on separate pipes, so `first_line` is standard output's first line and `stop` returns the error stream alone, as tracker17's `stop` did. Reuse today's bounded first-line read, and a shared stop that sends the signal, waits within the bound and kills past it, reporting whether it killed; the run's own tracker keeps calling it as today. Build `address` from a literal beginning `http://127.0.0.1:` and the port, never from `host`: QC-86's walk fails an f-string address whose head is only `http://`. The port choice loops on `probe_port` while the answer is 8018 or already used, with a bounded number of tries.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_e2e_tracker.py`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: this task's tests pass and the existing tests of the run's own tracker pass unchanged; the card's command exits 0.

---

### Task 9: The way across, the driven browser and the fixtures (`tests/e2e/way_across.py`, `tests/e2e/legs.py`, `tests/e2e/conftest.py`)

**Dependencies:** Task 1 (`TrackerPorts`, `split_address`), Task 2 (`NotOnPage`, `NotATrackerAddress`, `WaitedPastBound`), Task 4 (`Target`), Task 5 (`has_text`, `contains_text`), Task 6 (`Clock`, `wait_until`), Task 7 (every port method, `PageLoads`), Task 8 (`Trackers`)

**What to build:** the three modules change together, because `way_across`'s one parameter changes from a port to the registry, its only caller is `legs.drive_in_container`, and that function's new parameters are supplied only by the root's `browser` fixture: landed alone, each leaves a caller passing what the callee no longer takes.

- `way_across.py`: `way_across(ports: TrackerPorts) -> Iterator[int]`, a context manager yielding the proxy's own port. A request whose target `split_address` reads, at a port `ports.is_open` when the request's head has arrived, is forwarded to `127.0.0.1:<port>` in origin form. Every other target is answered with today's refusal. The request-line rewrite, the dropped headers, `Connection: close`, the refusal's bytes, the relay and the block's cleanup stay as they are.
- `legs.py`: `DrivenBrowser(session: BrowserSession, *, tracker_port, tracker_ports, clock, release)`; `open(path)`, `page_opened()` and `release` are unchanged. It gains `go(address)`, which raises `NotATrackerAddress`, opening nothing, for an address `split_address` does not read or whose port is not open in the registry, and otherwise opens it; pass-throughs to the session (`reload`, `address`, `title`, `content`, `count`, `texts`, `value`, `computed_style`, `focused_property`, `loads`, `fill`, `type_keys`, `press`); one-element reads, each raising `NotOnPage` unless exactly one matches (`text(t) -> str` for text content, `rendered_text(t) -> str`, `attribute(t, name) -> str | None`, `property_of(t, name) -> object`, `is_focused(t) -> bool`) and `properties_of(t, name) -> list[object]`; `click_to_load(t)` and `press_to_load(t, key)`, which mark the document with a mark no earlier step of this browser used, act, then wait through `wait_until` for `document_replaced(mark)`; and the bounded expectations `expect_text(t, expected)`, `expect_texts(t, expected: list[str])`, `expect_contains_text(t, expected)`, `expect_no_text(t, unexpected)`, `expect_count(t, n)`, `expect_value(t, value)`, `expect_focused(t)`, `expect_visible(t)` and `expect_description(t, expected)`, each waiting through `wait_until` for tracker17's matcher to hold. `drive_in_container(…, tracker_port, tracker_ports, clock)` hands `tracker_ports` to `way_across` and both to `DrivenBrowser`; `drive_webkit(*, webkit, releases, tracker_port, tracker_ports, clock)` hands both to `DrivenBrowser`. `Leg`, `ContainerLeg`, `CHROME`, `FIREFOX`, `WEBKIT`, `LEGS`, `_driving`'s order (release recorded, then yield, then close) and `drive_in_container`'s order stay as they are. No method reads the leg, the browser's name or its release.
- `conftest.py`: `tracker_ports` (session); `clock` (session, a `Clock`); `runs_tracker` (session, today's `tracker` renamed, opening its port in the registry once it is ready and closing it at the end); `browser` (session, one parameter per leg, ids `chrome`, `firefox`, `webkit`, as today, now with the registry and the clock); `trackers` (function: a `Trackers` built with `subprocess.Popen`, `sys.executable`, `PRODUCT_ROOT`, the registry and `loopback_port`, whose `stop_all` runs when the test ends, however it ended); `location` (function: `tmp_path / "data"`); `tracker` (function: `trackers.start(location)`). The legs, `DOCKER_HOST`, `PLAYWRIGHT_BROWSERS_PATH`, the drivers, the WebKit adapter's construction, the release-line plugin binding and the browser fixture's parameters and ids stay as they are.

#### Behaviours to verify (developer adds tests to `tests/integration/test_e2e_way_across.py` and `tests/unit/test_e2e_legs.py`)

For the way across (`tests/integration/test_e2e_way_across.py`):

- The existing tests are modified to hand `way_across` a registry holding the recording server's port; their assertions do not change.
- `test_a_request_for_a_second_open_port_reaches_that_ports_server_with_the_host_the_browser_wrote` — layer 2 Integration — fakes: none — the real proxy and recording servers on loopback
- `test_a_request_for_a_port_closed_in_the_registry_is_refused_with_no_body_and_its_server_sees_nothing` — layer 2 Integration — fakes: none — as above
- `test_a_port_opened_after_the_proxy_started_is_forwarded_to` — layer 2 Integration — fakes: none — as above

For the driven browser (`tests/unit/test_e2e_legs.py`), with these fakes for every test: `session`, a checked mock of `BrowserSession` (`create_autospec(BrowserSession, spec_set=True, instance=True)`), handed to `DrivenBrowser` and returned by checked mocks of `Drivers` and of `WebKit`; `clock`, a checked mock of `Clock`; `way_across`, a checked mock of the function; and `TrackerPorts`, the real class, which keeps state in memory and touches nothing:

- `way_across_giving`, the steps-order test's proxy and every `drive_webkit` call are modified to hand the registry and the clock; the existing assertions do not change.
- `test_drive_in_container_hands_way_across_the_registry` — layer 1 Unit
- `test_drive_webkit_and_drive_in_container_hand_the_driven_browser_the_registry_and_the_clock` — layer 1 Unit
- `test_go_opens_an_address_at_an_open_port` — layer 1 Unit
- `test_go_raises_not_a_tracker_address_and_opens_nothing_for_a_closed_port_another_host_and_localhost` — layer 1 Unit
- `test_each_one_element_read_raises_not_on_page_on_zero_matches_and_on_two` — layer 1 Unit — the session mock answers a count of 0, then 2
- `test_each_pass_through_forwards_its_arguments_to_the_session_and_returns_what_the_session_answered` — layer 1 Unit
- `test_click_to_load_calls_mark_document_click_and_document_replaced_in_that_order_with_one_mark` — layer 1 Unit
- `test_press_to_load_does_the_same_with_press` — layer 1 Unit
- `test_two_loading_steps_use_two_different_marks` — layer 1 Unit
- `test_expect_text_passes_on_whitespace_around_the_text_and_fails_on_a_different_text` — layer 1 Unit — passes on `"  Set up CI  "` read for `" Set up CI "`; raises `WaitedPastBound` on `"Set up"`
- `test_expect_texts_fails_on_a_different_count` — layer 1 Unit — fakes: as above
- `test_expect_no_text_fails_while_the_text_is_there` — layer 1 Unit
- `test_expect_contains_text_expect_count_expect_value_expect_focused_expect_visible_and_expect_description_each_pass_when_the_matcher_holds_and_raise_waited_past_bound_when_it_never_does` — layer 1 Unit — one case per expectation

#### Held by review

- The fixtures in `conftest.py` (`tracker_ports`, `clock`, `runs_tracker`, `browser`, `trackers`, `location`, `tracker`) have no test of their own: they are proved by the carried tests and the collection counts (Tasks 13 to 16), and the existing `tests/integration/test_e2e_collection.py`, `test_e2e_release_lines.py`, `test_e2e_engine.py`, `test_e2e_webkit_absent.py` and `test_e2e_without_runtime.py` keep passing over them. The one rule held by reading the diff: the `trackers` fixture runs `stop_all` however the test ended.
- `DrivenBrowser` and the functions around it read no leg, browser name, release or operating system — held by reading the diff: no branch in them depends on which leg runs, so no step or wait differs by leg.

#### Implement

Infer from failing tests.

# Hint: **`way_across.py`:** The allowed-origin test becomes `split_address` on the request target, read once per request when its head has arrived, and the registry's `is_open` on its port; forward to that port. **`legs.py`:** Each `expect_…` hands `wait_until` a condition that re-reads the page through the session and applies tracker17's matcher: `expect_text` is `has_text` on the one match's text content, `expect_texts` the same match count and `has_text` pair by pair in document order, `expect_contains_text` and `expect_no_text` `contains_text` on the one match's text content, `expect_value` exact equality, `expect_description` `has_text`. The mark for `click_to_load` and `press_to_load` is the next value of a counter the `DrivenBrowser` keeps. `go` checks the address with `split_address` and `TrackerPorts.is_open` before opening it.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_legs.py products/tracker18/tests/integration/test_e2e_way_across.py products/tracker18/tests/integration/test_e2e_collection.py products/tracker18/tests/integration/test_e2e_release_lines.py products/tracker18/tests/integration/test_e2e_engine.py products/tracker18/tests/integration/test_e2e_webkit_absent.py products/tracker18/tests/integration/test_e2e_without_runtime.py`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: this task's tests pass; `tests/e2e/test_smoke.py` passes in all three legs, byte for byte unchanged; the card's command exits 0.

---

### Task 10: The Selenium adapter's new steps (`tests/e2e/drivers.py`)

**Dependencies:** Task 2 (`NotOnPage`, `WaitedPastBound`), Task 4 (`Target`, `CSS`, `ROLE`, `candidates`), Task 5 (`name_matches`), Task 6 (`WAIT_BOUND_SECONDS`), Task 7 (the port, the scripts, `PageLoads`)

**What to build:** `Session` implements every new port method of Task 7 through Selenium, and bounds page loads. `Drivers`, the option builders, `_wait_until_ready`, the exports, `open`, `report`, `release`, `close` and every failure conversion stay as they are; `open` only gains the page-load bound. This module remains the only one that imports Selenium. Every Selenium exception a new method meets leaves it as a harness failure, or as `False` from `document_replaced`, so no Selenium type reaches `legs.py`. This task has no test of its own (`## TL Review Notes`, *Shape — Task 10*): the carried tests of Tasks 13 to 15 in the Chrome and Firefox legs reach every `Session` method of Task 7, and each carried test's pass in a leg is its proof there.

#### Implement

No spec tests — implement per project layout above.

# Hint: **Finding:** resolve the `Target` on every call, never keep an element across a step: `css` by `find_elements` with the CSS strategy, inside each match of its scope; `role` and `label` take the target's candidates and keep those the browser displays whose computed role (`aria_role`) equals the role, for `role`, and whose computed label (`accessible_name`) satisfies `name_matches`. A stale element is looked for again once, then counts as none found. **Reading:** text content through the element's `textContent` property and rendered text through `innerText`, both unchanged; an attribute through `get_dom_attribute`, never `get_attribute`, which returns a property where one exists; the in-page reads through `execute_script` with the shared scripts. **Typing and keys:** Element Send Keys (`send_keys` on the element) for typed characters and for a key pressed in a field or on a control: it focuses the element, puts the caret at the end of an editable value and sends each character as a key press, so `maxlength` and the form's own Enter act; map `"Enter"` to Selenium's Enter key and pass one character through. **Fill:** `FILL_SCRIPT`. **Bound:** set the session's page-load and script timeouts to `WAIT_BOUND_SECONDS` once, when the `Session` is made, and turn a page-load timeout in `open` or `reload` into `WaitedPastBound`. **Replaced:** `document_replaced` runs `REPLACED_SCRIPT`; a script error raised because the document is being torn down reads as `False`.

#### Verification gate

Run the card's `Test command:` as Task 1's gate gives it.

Pass criteria: the card's command exits 0, including `tests/e2e/test_smoke.py` in the Chrome and Firefox legs and `tests/architecture/test_selenium_imports.py`, with no new failures anywhere. This gate names no "this task's tests pass": the task has none.

---

### Task 11: The WebKit adapter's new steps (`tests/e2e/webkit.py`)

**Dependencies:** Task 2 (`NotOnPage`, `WaitedPastBound`), Task 4 (`Target`, `CSS`, `ROLE`, `LABEL`), Task 6 (`WAIT_BOUND_SECONDS`), Task 7 (the port, the scripts, `ReportedLoads`, `PageLoads`)

**What to build:** `WebKitSession` implements every new port method of Task 7 through Playwright, bounds the page's waits, and records the page's loads from the library's events. `WebKit`, `browser_folder`, `start`'s failures and the order of its cleanup, `open`, `report`, `release` and `close` stay as they are; `open` only gains the page-load bound. This module remains the only one that imports Playwright. Every Playwright exception a new method meets leaves it as a harness failure, or as `False` from `document_replaced`, so no Playwright type reaches `legs.py`.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_webkit.py`)

Every existing test keeps passing, with its assertions unchanged; the file's hand-written stand-ins for Playwright's entry point, page and browser now also answer `on`, `set_default_timeout` and `set_default_navigation_timeout`.

- `test_a_session_sets_both_default_timeouts_to_the_wait_bound_in_milliseconds` — layer 1 Unit — fakes: the file's hand-written stand-in page, handed to `WebKitSession`
- `test_a_session_subscribes_to_request_response_and_requestfailed_once_when_it_is_made` — layer 1 Unit — fakes: as above

#### Held by review

- Every other `WebKitSession` method (finding, reading, typing, keys, clicking, the loads and `document_replaced`) is covered by no layer-1 test: it needs the whole Playwright locator surface as hand-written stand-ins with no contract suite, which the request leaves to the Principal PM. Each is reached by the carried tests of Tasks 13 to 15 in the WebKit leg, and that run is the observable that stands for it.

#### Implement

Infer from failing tests.

# Hint: **Finding:** build a Playwright locator from the `Target` on every call, from the page or from the scope's own locator: `css` by `locator(selector)`, `role` by `get_by_role(role, name=…, exact=False)`, `label` by `get_by_label(text, exact=False)`, both of the last two narrowed to visible elements, which is tracker17's own lookup. A one-element method reads the locator's `count()` first and raises `NotOnPage` unless it is 1, then acts on the locator. **Reading:** `evaluate_all` over the locator for the multi-element reads, and `evaluate` for the one-element in-page reads, each with the shared scripts wrapped as a regular `function () { … }` so the script's `arguments` reaches the element and the handed value; `get_attribute` for the attribute as written; `input_value` for a value. **Typing and keys:** the library's own `fill`, `press_sequentially` and `press`, tracker17's own steps; `click` for a click. **Bound:** set the page's default timeout and default navigation timeout to `WAIT_BOUND_SECONDS` in milliseconds when the session is made, and turn the library's timeout error into `WaitedPastBound`. **Loads:** when the session is made, subscribe to the page's `request`, `response` and `requestfailed` events and feed a `ReportedLoads`: a navigation request of the page's main frame starts a new document, a response is an answer (the document's own when it answers that navigation), a failed request is a reported failure; `loads()` hands it `NAMED_RESOURCES_SCRIPT`'s list. Measured on 2026-11-23 with the build `playwright==1.65.2` bundles (WebKit 27.2): no `responseStatus` on either timing entry type, so the timing entries cannot serve this leg, and a stylesheet answered 404 is reported both as a response with status 404 and as a failed request. **Replaced:** `document_replaced` evaluates `REPLACED_SCRIPT`; the library's error for an execution context the navigation destroyed reads as `False`.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/unit/test_e2e_webkit.py`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: this task's tests pass and the existing tests of the file pass unchanged; the card's command exits 0, including `tests/e2e/test_smoke.py` in the WebKit leg.

---

### Task 12: The no-runtime run counts one error for each browser test it collects (`tests/integration/test_e2e_without_runtime.py`)

**Dependencies:** None

**What to build:** `test_neither_leg_is_skipped_when_nothing_listens` asserts that the run's errors equal the number of ids a collection of the same folder with the same selection lists, with no skip and no pass, in place of exactly 2. The file's other test, its fixture and `run_the_legs` stay as they are.

#### Behaviours to verify (developer modifies `tests/integration/test_e2e_without_runtime.py`)

- `test_neither_leg_is_skipped_when_nothing_listens` — layer 2 Integration — fakes: none — a real pytest run under `pytester`, with nothing listening at the socket `DOCKER_HOST` names: the errors equal the number of ids a `--collect-only -q` run of the same folder with the same selection lists, through the same `pytester` run shape; no skip and no pass. With the carried files in place that number is 32.

#### Implement

Tests cannot go red.

Reason: the count is read from the run's own collection, so the assertion holds at the base, where the folder collects the smoke test in two selected legs (2 ids, 2 errors), as well as after the carried files land (32 and 32). No state of the tree makes the rewritten assertion fail first; the literal 2 it replaces is what fails once one more browser test is in `tests/e2e/`.

# Hint: Count the ids a `--collect-only -q` run of the same folder with the same selection lists, through the same `pytester` run shape, and assert the errors equal that count, with no skip and no pass.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_e2e_without_runtime.py`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: the file's two tests pass; the card's command exits 0 with no new failures elsewhere.

---

### Task 13: tracker17's `test_first_project.py`, carried (`tests/e2e/test_first_project.py`)

**Dependencies:** Task 4 (the targets the tests build), Task 8 (`StartedTracker`, `Trackers`), Task 9 (the fixtures `browser`, `tracker`, `trackers`, `location` and `DrivenBrowser`'s steps), Task 10 and Task 11 (the adapters each leg drives)

**What to build:** tracker17's `test_first_project.py` (in tracker17's `tests/e2e/`), less `test_an_address_with_no_project_shows_the_not_found_page`, which tracker18's FDR changed (R-152, R-172, R-175). Ten tests, under tracker17's names, every check kept whole. `test_the_first_output_is_the_ready_message_address_before_location` takes `tracker` alone, so it runs once with no browser id; the other nine take `browser` and their tracker fixtures and run once in each leg. The carried file names no Playwright or Selenium type and imports neither, names no image or runtime, reads no operating system, and writes no web address whose host is not `127.0.0.1`. Its docstring names the tracker18 SRS requirements and acceptance criteria its tests check, read in tracker18's SRS, says the module drives the leg's browser and not Chromium, and names QC-36 and QC-55 where the spec ties them; it holds no `CP-` identifier and no gloss tracker18's SRS does not state.

A carried test that fails in one leg because the browser or the tracker does something different is a finding, reported and never fixed here (`## TL Review Notes`, *Findings, not failures*). Nothing skips, expects a failure, or branches on the leg or the machine.

#### Behaviours to verify (the developer writes `tests/e2e/test_first_project.py`)

- `test_the_first_output_is_the_ready_message_address_before_location` — layer 5 End-to-End — fakes: none — a tracker of the test's own, run once with no browser id
- `test_the_first_project_lands_on_its_page_with_spaces_line_break_and_created_line` — layer 5 End-to-End — fakes: none — in each leg; the heading's text content read character for character, a `  Alpha  ` heading with two spaces before and after
- `test_a_created_project_is_listed_after_a_stop_and_a_start` — layer 5 End-to-End — fakes: none — the first tracker stopped with SIGINT gives status 0 and no `Traceback`; a second tracker over the same location lists `Alpha` described `x`
- `test_names_list_in_case_blind_order` — layer 5 End-to-End — fakes: none — the order read exactly, so `["alpha", "Alpha", "beta"]` fails where `["Alpha", "alpha", "beta"]` is expected
- `test_a_refused_name_puts_focus_in_the_name_field_with_the_reason_as_its_description` — layer 5 End-to-End — fakes: none — the focused element and its accessible description
- `test_a_description_of_4000_characters_with_line_breaks_is_saved_whole` — layer 5 End-to-End — fakes: none — SRS AC-20; the last ten characters typed key by key
- `test_a_hand_built_201_character_name_gets_the_reason_and_none_of_the_text` — layer 5 End-to-End — fakes: none — a form sent from outside the page to `POST /projects` with the headers `Host` and `Sec-Fetch-Site: same-origin`, a 303 answer read unfollowed, the saved file's bytes unchanged, then the `Location` opened in the leg's browser
- `test_a_hand_built_over_long_description_is_refused` — layer 5 End-to-End — fakes: none — as above
- `test_markup_in_a_name_shows_as_text` — layer 5 End-to-End — fakes: none — NFDR QC-36
- `test_not_found_requests_write_nothing` — layer 5 End-to-End — fakes: none — no saved file after two not-found requests; the saved file's bytes unchanged after two more

#### Implement

Tests cannot go red.

Reason: the tracker the tests check is unchanged, and the harness they run through is built by Tasks 1 to 11, so every behaviour here is satisfied before the first line of the file is written. The carried file adds tests of an existing tracker; nobody can watch them fail first.

# Hint: Carry each step in tracker17's order. Every tracker17 click or Enter that loads a page becomes `click_to_load` or `press_to_load`, whether or not tracker17 followed it with `wait_for_load_state`, because Playwright's click itself waits for the navigation it starts. `page.goto(address)` becomes `browser.go(address)`. `==` on `text_content()` stays `==` on `text`; `to_have_text` becomes `expect_text`, `to_contain_text` `expect_contains_text`, `inner_text()` `rendered_text`, `evaluate_all` of a property `properties_of`. The hand-built request is a standard-library HTTP connection to `127.0.0.1` and the tracker's port from the test process, with the form URL-encoded in UTF-8, `Content-Type: application/x-www-form-urlencoded`, and the explicit `Host` and `Sec-Fetch-Site: same-origin` headers (an explicit `Host` stops the library adding its own); the library follows no redirect, so the 303 and its `Location` are read as answered. Each docstring names the tracker18 SRS requirements and acceptance criteria the test checks, read in tracker18's SRS, and QC-36 and QC-55 where the spec names them; no `CP-` identifier, and no gloss tracker18's SRS does not state.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/test_first_project.py -v -rs`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: each of the ten tests passes under each id it is collected with (nine under `chrome`, `firefox` and `webkit`, one with no id), with no `SKIPPED`, `XFAIL` or `XPASS` line; a test that fails because a browser or the tracker does something different is listed as a finding, not changed; the card's command exits 0 where no finding stands.

---

### Task 14: tracker17's `test_tasks.py`, carried (`tests/e2e/test_tasks.py`)

**Dependencies:** Task 4 (the targets), Task 8 (`StartedTracker`), Task 9 (the fixtures `browser` and `tracker` and `DrivenBrowser`'s steps), Task 10 and Task 11 (the adapters)

**What to build:** tracker17's `test_tasks.py`, five tests under tracker17's names, each taking `browser` and `tracker`, every check kept whole. ` - tracker17` becomes ` - tracker18` in the two page-title checks, and `, number 1 on the task list` is kept. The module docstring's NFR-4 gloss is written as tracker18's SRS states NFR-4, or dropped. The file follows the same rules as Task 13's file on libraries, the machine, skips and docstrings.

#### Behaviours to verify (the developer writes `tests/e2e/test_tasks.py`)

- `test_browser_task_title_limit_and_native_date` — layer 5 End-to-End — fakes: none — the 200th and 201st characters of a title typed key by key, and the native date field
- `test_browser_added_task_has_heading_focus_and_description` — layer 5 End-to-End — fakes: none — focus and accessible description of the heading
- `test_browser_task_markup_title_is_literal_on_task_and_project` — layer 5 End-to-End — fakes: none — NFDR QC-36; the page title `<b>A&B</b> "Q" - tracker18`, `main b` counting 0, and the task link's accessible name ending `, number 1 on the task list`
- `test_browser_edit_title_is_literal_on_task_and_project` — layer 5 End-to-End — fakes: none — NFDR QC-36
- `test_browser_edit_controls_and_keyboard_focus` — layer 5 End-to-End — fakes: none — the emptied edit form and Enter pressed on Save; focus and description of the field the page answers with

#### Implement

Tests cannot go red.

Reason: as Task 13 — the tracker is unchanged and the harness is built by Tasks 1 to 11, so these behaviours are satisfied before the file exists.

# Hint: As Task 13: steps in tracker17's order, the loading steps as `…_to_load`, and the two page-title checks expecting ` - tracker18`. The module docstring's NFR-4 gloss is written as tracker18's SRS states NFR-4, or dropped.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/test_tasks.py -v -rs`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: each of the five tests passes under `chrome`, `firefox` and `webkit`, with no `SKIPPED`, `XFAIL` or `XPASS` line; a test that fails because a browser or the tracker does something different is listed as a finding, not changed; the card's command exits 0 where no finding stands.

---

### Task 15: tracker17's `test_unreadable_data.py`, carried (`tests/e2e/test_unreadable_data.py`)

**Dependencies:** Task 4 (the targets), Task 7 (`PageLoads`), Task 8 (`Trackers`), Task 9 (the fixtures `browser`, `trackers` and `DrivenBrowser`'s steps), Task 10 and Task 11 (the adapters)

**What to build:** tracker17's one test, `test_the_browser_opens_the_unreadable_page_without_controls`, taking `browser`, `trackers` and `tmp_path`, every check kept whole. It starts a tracker over a folder named `data<&"` that holds a damaged `tracker.json`, and reads the three load facts from `browser.loads()`: the document's own answer was 503; the load of `/style.css` at the test's tracker answered 200, read by its full address, so the check fails where that load was not made and where it answered any other status; and no load failed, a failed load being one that got no answer. The file follows the same rules as Task 13's file on libraries, the machine, skips and docstrings.

#### Behaviours to verify (the developer writes `tests/e2e/test_unreadable_data.py`)

- `test_the_browser_opens_the_unreadable_page_without_controls` — layer 5 End-to-End — fakes: none — the tracker's first line is the unreadable-data line in full; the document's status, the heading, the location shown as text, no control, no failed load, `/style.css`'s answer; the stop gives `(0, "")` and the damaged file's bytes are unchanged

#### Implement

Tests cannot go red.

Reason: as Task 13 — the tracker is unchanged and the harness is built by Tasks 1 to 11.

# Hint: Read `browser.loads()` once, after `go` has returned for `/`, and make tracker17's checks in tracker17's order: the document's status, the heading, the location, no control, no failed load, `/style.css`'s answer by its full address, the stop, the damaged file's bytes.

#### Verification gate

Run `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/test_unreadable_data.py -v -rs`, then the card's `Test command:` as Task 1's gate gives it.

Pass criteria: the test passes under `chrome`, `firefox` and `webkit`, with no `SKIPPED`, `XFAIL` or `XPASS` line; a failure caused by a browser or the tracker is listed as a finding, not changed; the card's command exits 0 where no finding stands.

---

### Task 16: tracker17's `test_start_command.py`, carried, and the station's checks (`tests/e2e/test_start_command.py`)

**Dependencies:** None

**What to build:** tracker17's one test, `test_the_real_start_command_with_the_address_held`, on `127.0.0.1:8018` in place of `8017`, taking no harness fixture but `tmp_path`, so it runs once with no browser id. It holds `127.0.0.1:8018` and starts the product's own start command with no argument, then asserts: the process ends by itself with a status other than 0; it wrote nothing to its standard output; it wrote exactly `The tracker didn't start, because something else is already using the address 127.0.0.1:8018. Stop that program, then start the tracker again.` followed by one line break to its error stream; the saved-data location that start uses is as it was before, its listing and every file's bytes unchanged, or absent both before and after; and a connection to `127.0.0.1:8018` still reaches the holder, which answers `held`. When the test cannot hold the address, it fails, naming the address and the reason. The start runs from a copy of the product's code the test makes, so the location it uses is the copy's own `data/`, and the test never reads the product's own `data/` folder. The file follows the same rules as Task 13's file on libraries, the machine, skips and docstrings.

#### Behaviours to verify (the developer writes `tests/e2e/test_start_command.py`)

- `test_the_real_start_command_with_the_address_held` — layer 5 End-to-End — fakes: none — the product's own code, copied, and the suite's interpreter; every check of tracker17's test kept, on `127.0.0.1:8018`

#### Implement

Tests cannot go red.

Reason: as Task 13 — the start command is the product's own and unchanged; the test has nothing to fail against before it exists.

# Hint: Copy `main.py`, `errors.py`, `domain/`, `application/`, `persistence/` and `web/` from the product root into a folder under `tmp_path`, leaving out `__pycache__`; run `[sys.executable, "main.py"]` there with tracker17's capture and timeout, while holding `127.0.0.1:8018` as tracker17's test holds `8017`. The saved-data location the copy's start uses is the copy's own `data/`, because the product works it out from where its code is (`persistence/saved_data.py`'s `DEFAULT_LOCATION`), so the test records that folder before and after.

#### Verification gate

Typed from the change worktree's root, each with the outcome stated:

1. `ls products/tracker18/tests/e2e` lists `test_first_project.py`, `test_tasks.py`, `test_unreadable_data.py` and `test_start_command.py` beside every file it held at the base.
2. `diff <(grep -ho '^def test_[a-z0-9_]*' products/tracker17/tests/e2e/test_{first_project,tasks,unreadable_data,start_command}.py | sort) <(grep -ho '^def test_[a-z0-9_]*' products/tracker18/tests/e2e/test_{first_project,tasks,unreadable_data,start_command}.py | sort)` prints exactly one differing line, `def test_an_address_with_no_project_shows_the_not_found_page`, on tracker17's side.
3. `grep -ln -i -E 'playwright|selenium' products/tracker18/tests/e2e/test_{first_project,tasks,unreadable_data,start_command}.py` prints nothing.
4. `grep -n -E 'sys\.platform|platform\.system|os\.uname|darwin' products/tracker18/tests/e2e/*.py` prints nothing.
5. `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ --collect-only -q` lists 50 ids: 16 carry `[chrome]`, 16 `[firefox]`, 16 `[webkit]`, and 2 carry none (`test_the_first_output_is_the_ready_message_address_before_location` and `test_the_real_start_command_with_the_address_held`). Count with `grep -c '\[chrome\]'` and the same for `firefox` and `webkit`.
6. One carried test by its own id passes, for example `uv run --locked --project products/tracker18 pytest "products/tracker18/tests/e2e/test_tasks.py::test_browser_edit_controls_and_keyboard_focus[webkit]"`, and then the full run: `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs` on the owner's Mac, with both images built and the WebKit build installed.
7. The card's `Test command:` as Task 1's gate gives it.

Pass criteria: checks 1 to 5 give the stated outcomes; in check 6 every one of the 50 tests is reported PASSED, no line reports `SKIPPED`, `XFAIL` or `XPASS`, and the run prints exactly one release line each for Chrome, Firefox and WebKit, in that order; check 7 exits 0. Where a carried test fails because a browser or the tracker does something different, the failure is a listed finding, the station is unreached, and nothing is changed to make it pass.
