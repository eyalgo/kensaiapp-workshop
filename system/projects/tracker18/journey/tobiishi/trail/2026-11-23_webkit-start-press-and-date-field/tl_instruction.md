# Tech Lead instruction — webkit-start-press-and-date-field: every leg checks its pointer press at the start, WebKit's emptied date field submits, and `test_tasks.py` names QC-36

**Category:** nfdr
**Behaviour:** changing
**Language resolution:** Python — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/python/README.md` opened, with its routed concern files (`toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `environment.md`) and `testing_python.md`; JavaScript — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/javascript/README.md` opened, and no file of it is touched (the in-page scripts are strings inside Python modules, and the product tracks no `.js`, `.mjs` or `.cjs` file); Shell — step 1, `project.md` `Languages:` — `<CORE>/doctrine/engineering/languages/shell/README.md` opened, and no file of it is touched (`images/build.sh` is outside this change)
**Product root:** `products/tracker18` — every path below is relative to it, unless a command says it is typed from the worktree root.
**Scope:** The end-to-end harness presses one button on a bare page when each leg starts and launches the browser again, up to one fixed limit, when the press misses; each release line gains its launch count; a leg whose press misses on every launch fails once, naming the fault; two layer-6 walks change or are added (a rerun is refused, every click is a library pointer press); WebKit's fill leaves an emptied date field submittable; three docstrings of `tests/e2e/test_tasks.py` name QC-36. The tracker's own code and the images are not touched.

---

## Project layout

```
products/tracker18/
  tests/
    conftest.py                              ← modified (docstring only)
    e2e/
      pages.py                               ← modified (the port: two acts, two scripts, the start target)
      releases.py                            ← modified (launch_count; record takes the count; the line ends with it)
      failures.py                            ← modified (StartPressMissed, LaunchFailedAfterMiss)
      starting.py                            ← new (LAUNCH_LIMIT, Started, start_pressed)
      legs.py                                ← modified (both legs start through start_pressed)
      drivers.py                             ← modified (Session: the two acts)
      webkit.py                              ← modified (WebKitSession: the two acts; fill)
      test_tasks.py                          ← modified (three docstrings only)
    architecture/
      test_e2e_no_skip.py                    ← modified (six rerun kinds, each with a planted case)
      test_e2e_pointer_press.py              ← new (QC-89's walk)
      test_e2e_walk_reader.py                ← modified (docstring only)
    unit/
      test_e2e_pages.py                      ← modified
      test_e2e_releases.py                   ← modified
      test_e2e_failures.py                   ← modified
      test_e2e_legs.py                       ← modified
      test_e2e_webkit.py                     ← modified
      test_e2e_starting.py                   ← new
      test_e2e_drivers.py                    ← new
    integration/
      test_e2e_release_lines.py              ← modified
      test_e2e_start_press.py                ← new
```

No new directory and no new `__init__.py`. `tests/e2e/starting.py` is a harness module, not a test module, and sits beside `legs.py`. No part of the tracker (`domain/`, `application/`, `persistence/`, `web/`, `web/surface/`, `main.py`, `errors.py`) and no file under `images/` is opened. `pyproject.toml` and `uv.lock` are not opened: no dependency is added.

The parts table, `docs/SDD.md` § 3, lists the six parts of the tracker and places no harness logic. The harness sits under `tests/e2e/` behind its one port (NFDR QC-74, SDD § 4 TS-1), so placement follows `change_design.md` §2.

## TL Review Notes

Decisions that diverged from `change_design.md` / `change_spec.md` (each with its reason):

- **Task split — sub-job B.** `change_design.md` §3 gives the order "After B: C", "After B + F: G" and the atomic-landing edge "B + G". Read as written, no order satisfies them: G needs F, F needs C, C needs B's `launch_count`, and B would have to land with G in one task. B bundles two responsibilities, so it is split. Task 7 writes `launch_count`, which leaves the suite green by itself and is the only part of B that C uses. Task 12 carries the other part of B, the count on `ReleaseLines.record` and the line's shape, together with G, because that is the pair the edge binds. The design's edge is kept for that pair.
- **Task split — sub-job E.** E bundles two responsibilities: the two port acts the start press needs (CP-827) and the emptied-date-field repair of WebKit's `fill` (CP-839). The repair depends on nothing, is the request's second item, and is the only task whose end-to-end case turns from red to green. Task 3 is the `fill`, and Task 10 the two acts.
- **Reordered, the two walks first.** `change_design.md` §3 lists the walks (H and I) as parallel starts. Tasks 1 and 2 land them before any production task of the harness, so QC-89's walk reads the scripts Tasks 6 and 10 write the day they are written, and the no-skip walk refuses a rerun before anything else in the harness changes. The design's order is otherwise kept.
- **Gate narrowed on the tasks that cannot change an end-to-end outcome.** The card's `Test command:` runs the end-to-end layer, which needs both images built, a container runtime and the WebKit build, and whose WebKit leg misses its first press on some runs of the same build (`change_spec.md`, Verified Claims). Run on every task, a red from that fault would read as the task's own. The card's command collects 4,049 tests under `tests/` and runs (checked on the card's `pytest products/tracker18/tests/` with `--collect-only`). Each task's gate is the card's command through `pytest tests/`, called the **fast gate** below. Tasks 3 and 12 are the two that can change an end-to-end result, and their gate is the card's command whole, called the **full gate**.
- **Behaviour added, in Task 11:** `test_an_error_from_the_click_or_the_wait_that_is_no_miss_closes_the_session_and_propagates_unchanged` — `change_design.md` §3 F step 5 states it for every other error of the start press, and §5 tests only `hold_bare_page`'s.
- **Behaviour added, in Task 1:** three planted cases `change_design.md` §4 I implies and §5 omits: `createEvent` and `initMouseEvent` of a mouse kind (§4 I says to refuse them), a script built from an f-string whose constant parts dispatch a pointer event (§4 I says to read them), and the port's own `click`, which raises `NotImplementedError`, read as no adapter (§4 I's last sentence). One more locks what the input left implicit: every string a module holds is read as a script, a docstring included, so a docstring that holds `.click(` is a finding. The committed tree holds none (`change_spec.md`, Verified Claims, the grep of `tests/e2e/*.py`).
- **Behaviour added, in Task 3:** `fill` on zero matches or on two raises `NotOnPage`, as every step does through `_acting`. §5 E lists the fill's script run only.
- **Blast radius adds `tests/conftest.py`, docstring only, in Task 5.** Its docstring says "The four layer-6 walks over the end-to-end harness share it". After Task 1 lands, five walks read through the shared reader (`test_e2e_no_fetch.py`, `test_e2e_page_address.py`, `test_e2e_runtime_socket.py`, `test_e2e_no_skip.py`, `test_e2e_pointer_press.py`). `change_design.md` §2 lists the reader's own test docstring (sub-job K) and not this one, though the same sentence goes false there.
- **Behaviour locked: the words of `launch_count`, `StartPressMissed` and `LaunchFailedAfterMiss` are `change_text.md`'s.** The design says `Publishes text: yes`, and the content step writes `change_text.md` after this plan and before implementation. The input leaves open how a test reads those words. Each test in Tasks 7, 8 and 12 asserts the string from `change_text.md`, character for character, and no string is composed here. The release line's shape, `{Browser} release: {version}, {launches}`, and the examples `1 launch`, `2 launches`, are CP-831's own, and `change_text.md` carries the rest.
- **Hints carried.** Each non-`None` row of `change_design.md` §4 is carried into its task as a `# Hint:` block, in the design's own words, except sub-job E's `fill` row, which names a private helper of the adapter and is stated as the approach (run the shared script through the adapter's element-script helper) in Task 3. No hint is dropped.
- **No other divergence.** `change_spec.md` was read against the design rule by rule (CP-827 to CP-850). CP-827 to CP-830 are Tasks 6, 9, 10 and 11; CP-831 to CP-834 Tasks 7, 8, 11 and 12; CP-835 Task 2; CP-836 Tasks 11 and 12; CP-837 and CP-838 Task 1; CP-839 and CP-840 Task 3; CP-841 and CP-842 Task 4; CP-843 to CP-846 the held-by-review lines of Task 12 and the fast gate; CP-847 the fast gate (the walks run in `pytest tests/`); CP-848 Task 12; CP-849 and CP-850 the full gate.

## Corrections owed while there

- `tests/conftest.py:34` — "The four layer-6 walks over the end-to-end harness share it" goes false when the QC-89 walk lands, which makes five → the count and the walk named. Rides Task 5 (that task opens this file).
- Owed outside this change's reach: none. `change_design.md` § *Records this change makes false* is `None`, and reading it against the records found no sentence this change makes false that it may not edit.

## Gate environment inputs

```json
{
  "languages": {"declared": ["python", "javascript", "shell"], "invoked": null},
  "ci": {
    "finding": "none",
    "inventory": "git ls-files | grep -iE 'workflow|\\.ya?ml$|jenkins|circle|travis|buildkite|azure|gitlab|appveyor|makefile|tox\\.ini|noxfile|\\.github' listed only products/tracker17/domain/workflow.py, products/tracker17/tests/unit/test_workflow.py, products/tracker18/domain/workflow.py and products/tracker18/tests/unit/test_workflow.py, which are tracker code and tests, not a CI configuration"
  },
  "decisions": {"override": null, "amd64": null},
  "candidates": [],
  "guest": null
}
```

---

### Task 1: QC-89's walk of `tests/e2e/` (`tests/architecture/test_e2e_pointer_press.py`)

**Dependencies:** None

**What to build:** A layer-6 walk, through the shared reader (`end_to_end_walk_of`), that holds every click in `tests/e2e/` to a library pointer press (NFDR QC-89; CP-837, CP-838). The module exposes `findings(modules: list[Module]) -> list[str]`, in the shape of the other walks, each finding naming the file and line. It fails on four kinds: a Playwright `dispatch_event` call; a `force=True` option on a call; an adapter's `click` that calls anything but its library's pointer click; a script string that calls `.click()` or dispatches a pointer, mouse or click event. It fails on a folder that holds no module. It passes on the committed tree. The module's docstring names the SRS requirement and criterion it checks, NFR-11 and AC-2, and holds no `CP-` identifier (NFDR QC-11).

#### Behaviours to verify (developer adds tests to `tests/architecture/test_e2e_pointer_press.py`)

- `test_the_harness_as_it_stands_passes` — layer 6 Architecture — fakes: none — `findings` over the committed `tests/e2e/` is `[]`.
- `test_a_planted_dispatch_event_call_fails` — layer 6 — fakes: none; a copy planted under `tmp_path` — `locator.dispatch_event("click")` is a finding, with its file and line.
- `test_a_planted_force_true_on_a_click_fails` — layer 6 — fakes: none; planted copy — `locator.click(force=True)` is a finding, and `force=True` on any other call is one too.
- `test_a_planted_adapter_click_that_runs_a_script_fails` — layer 6 — fakes: none; planted copy — a class deriving `BrowserSession` whose `click` runs a script is a finding.
- `test_a_planted_adapter_click_that_presses_enter_fails` — layer 6 — fakes: none; planted copy — a class deriving `BrowserSession` whose `click` calls `press` or sends a key is a finding.
- `test_the_ports_own_click_is_no_adapters_click` — layer 6 — fakes: none; planted copy — a class named `BrowserSession` whose `click` raises `NotImplementedError` is no finding, because no class names it as a base.
- `test_a_planted_script_that_calls_click_fails` — layer 6 — fakes: none; planted copy — a string holding `arguments[0].click()` is a finding.
- `test_a_planted_script_that_dispatches_a_mouse_pointer_or_click_event_fails` — layer 6 — fakes: none; planted copies — `el.dispatchEvent(new MouseEvent('mousedown'))`, `dispatchEvent(new PointerEvent('pointerdown'))` and `dispatchEvent(new Event('click'))` are each a finding.
- `test_a_planted_script_split_across_literals_is_read_whole` — layer 6 — fakes: none; planted copy — a script joined by `+` of string constants, whose joined text dispatches `dblclick`, is a finding. So is one built from an f-string whose constant parts dispatch `contextmenu`.
- `test_a_planted_create_event_of_a_mouse_kind_and_init_mouse_event_fail` — layer 6 — fakes: none; planted copies — each is a finding.
- `test_a_planted_docstring_that_holds_a_click_call_fails` — layer 6 — fakes: none; planted copy — every string a module holds is read as a script, so a docstring holding `.click(` is a finding.
- `test_a_script_that_dispatches_only_input_and_change_passes` — layer 6 — fakes: none; planted copy — no finding. The same holds for `focus` and keyboard events.
- `test_an_address_ending_force_true_and_a_click_listener_pass` — layer 6 — fakes: none; planted copies — a string ending `?force=true` is no finding, and `addEventListener('click', …)` in a script is none.
- `test_a_folder_with_no_module_fails` — layer 6 — fakes: none; an empty `tests/e2e/` under `tmp_path` — raises `AssertionError`, through the reader.

#### Implement

Infer from failing tests.

# Hint: Read the syntax tree of each module, never a run. (1) Any call whose function is an attribute named `dispatch_event`. (2) Any call with the keyword `force` bound to the constant `True`. This is stricter than on a click alone, and the committed tree holds no such keyword: its `?force=true` sits in a string. (3) In every class whose bases name `BrowserSession`, the method `click` may call only the adapter's one-match helper (`self._on_one` or `self._acting`) and a `.click()` taking no arguments and no keywords. Every other call inside it is a finding. (4) Every string a module holds is read as a script. Fold `+` of string constants and the constant parts of an f-string, so that a script split across literals is read whole. A finding is `.click(`, or a `dispatchEvent(` whose event is built by `MouseEvent`, `PointerEvent`, `WheelEvent` or `DragEvent`, or by `Event` or `CustomEvent` with a type of the pointer, mouse or click families: a name starting with `pointer` or `mouse`, or `click`, `dblclick`, `auxclick` or `contextmenu`. Also refuse `initMouseEvent` and `createEvent` of a mouse kind. `input`, `change`, `focus` and keyboard events are no finding.

#### Verification gate

The fast gate, typed from the worktree root:

`(cd products/tracker18 && uv run --locked ruff format --check . && uv run --locked ruff check . && uv run --locked mypy main.py errors.py domain application persistence web) && uv run --locked --project products/tracker18 pytest products/tracker18/tests/`

Pass criteria: this task's tests pass; the command exits 0 with no new failure. `findings` is `[]` on the committed tree, so the scripts that Tasks 6 and 10 write are read by this walk as they land.

---

### Task 2: The no-skip walk refuses a rerun (`tests/architecture/test_e2e_no_skip.py`)

**Dependencies:** None

**What to build:** `findings(modules)` keeps its signature, and its findings now also include the rerun class of CP-835: whatever makes one collected test run its body more than once in a single run. Six kinds are the floor, each reported with its file and line: a `flaky` marker, a `repeat` marker, a `pytest_plugins` entry naming `pytest-rerunfailures` or `pytest-repeat`, a `-p` argument naming either, a `--reruns` argument and a `--count` argument. `test_the_harness_as_it_stands_passes` and `test_a_folder_with_no_module_fails` stay as they are. The module's docstring gains the rerun rule.

#### Behaviours to verify (developer adds tests to `tests/architecture/test_e2e_no_skip.py`)

- `test_a_planted_flaky_marker_fails_on_a_test_a_class_and_a_module` — layer 6 Architecture — fakes: none; planted copies under `tmp_path` — `@pytest.mark.flaky(reruns=2)` on a test, on a class, and as the module's `pytestmark`, are each a finding.
- `test_a_planted_repeat_marker_fails_on_a_test_a_class_and_a_module` — layer 6 — fakes: none; planted copies — the same three placements of `pytest.mark.repeat(3)`.
- `test_a_planted_pytest_plugins_naming_a_rerun_or_repeat_plugin_fails` — layer 6 — fakes: none; planted copies — `pytest_plugins = ["pytest_rerunfailures"]` and one naming `pytest_repeat`.
- `test_a_planted_dash_p_argument_naming_either_plugin_fails` — layer 6 — fakes: none; planted copies — the list `"-p", "rerunfailures"`, the string `"-p repeat"` and the string `"-prerunfailures"`.
- `test_a_planted_reruns_argument_fails` — layer 6 — fakes: none; planted copy — a string `"--reruns=2"`.
- `test_a_planted_count_argument_fails` — layer 6 — fakes: none; planted copy — the strings `"--count", "3"` and `"--count=3"`.
- `test_a_plugin_is_named_by_its_distribution_import_or_entry_point_name` — layer 6 — fakes: none; planted copies — `pytest-rerunfailures`, `pytest_rerunfailures` and `rerunfailures`, and `pytest-repeat`, `pytest_repeat` and `repeat`, in a `pytest_plugins` entry, are each a finding.
- `test_itertools_repeat_is_no_finding` — layer 6 — fakes: none; planted copy — `itertools.repeat(1, 3)` in a module under `tests/e2e/`.
- `test_the_walk_still_fails_on_every_skip_kind_it_refused_before` — layer 6 — fakes: none — the existing cases stand unchanged and pass.

#### Implement

Infer from failing tests.

# Hint: Each kind is read from the syntax tree, never from a run. (1) A `flaky` attribute or name, the shape `SKIPPING_NAMES` already reads. (2) `repeat` only as an attribute of a `mark`, such as `pytest.mark.repeat` or `mark.repeat`, so `itertools.repeat` is no finding. (3) An assignment to `pytest_plugins` whose string elements name either plugin. (4) A `"-p"` string followed, in the same list, tuple or call arguments, by a string naming either plugin, and a single `"-p<name>"` or `"-p <name>"` string. (5) A string that starts with `--reruns`. (6) A string that starts with `--count`. A plugin is named by its distribution, import or entry-point name: `pytest-rerunfailures`, `pytest_rerunfailures` and `rerunfailures`, and `pytest-repeat`, `pytest_repeat` and `repeat`.

#### Verification gate

The fast gate (Task 1's command).

Pass criteria: this task's tests pass; the command exits 0 with no new failure.

---

### Task 3: WebKit's fill leaves an emptied date field submittable (`tests/e2e/webkit.py`, `tests/unit/test_e2e_webkit.py`)

**Dependencies:** None

**What to build:** `WebKitSession.fill(target, value)` keeps the port's contract, that the one field holds exactly the value, the empty value included, and now meets it by setting the value through the element's own value setter and dispatching only `input` and `change`, which is what the shared `FILL_SCRIPT` does and what the Selenium session already runs (CP-839, CP-840). It runs for every fill, not only an empty date field, so WebKit takes the step Chrome and Firefox take, with no branch on the field's type or the value (CP-844). The fill clicks nothing and dispatches no pointer, mouse or click event. `click` is unchanged. Today the library's own fill leaves WebKit's date field invalid after `""`, so `test_browser_edit_controls_and_keyboard_focus[webkit]` waits 15 seconds at Enter on Save for a page that never comes.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_webkit.py`)

- `test_fill_evaluates_the_shared_fill_script_on_the_one_match_with_the_value` — layer 1 Unit — fakes: checked mocks of the page and the locator, handed to `WebKitSession` as the file already hands them — one `evaluate` of the fill script on the one match, with the value.
- `test_fill_with_the_empty_value_evaluates_the_script_with_the_empty_string` — layer 1 — fakes: the same checked mocks — the value handed to the script is `""`.
- `test_fill_never_calls_the_locators_fill_or_click` — layer 1 — fakes: the same checked mocks — neither `fill` nor `click` is among the locator's calls.
- `test_fill_raises_not_on_page_on_zero_matches_and_on_two` — layer 1 — fakes: the same checked mocks, the locator's count answering 0, then 2 — `NotOnPage`, and nothing evaluated.
- `test_a_fill_that_times_out_raises_waited_past_bound` — layer 1 — fakes: the same checked mocks, the locator's `evaluate` raising the library's timeout — `WaitedPastBound`.

#### Implement

Infer from failing tests.

# Hint: Run the shared fill script on the one match through the adapter's own element-script helper, the one the computed-style and description reads use, so the element and the value reach the script. It sets the value through the element's own `value` setter and dispatches only `input` and `change`, so the date field is left valid where the library's own fill left it invalid in WebKit. Run it for every fill, with no branch on the field or the value.

#### Verification gate

The full gate, typed from the worktree root — the card's `Test command:` whole:

`(cd products/tracker18 && uv run --locked ruff format --check . && uv run --locked ruff check . && uv run --locked mypy main.py errors.py domain application persistence web) && uv run --locked --project products/tracker18 pytest products/tracker18/tests/ && uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/`

Pass criteria: this task's tests pass, and `test_browser_edit_controls_and_keyboard_focus[webkit]` passes with its steps and assertions as they stand, and `test_browser_task_title_limit_and_native_date[webkit]` and every other `[webkit]` case that fills a field still pass. At the base that edit-controls case is the one red end-to-end case (`change_spec.md`, Verified Claims: 49 passed, 1 failed). On some runs of the same WebKit build the pointer press misses and every clicking `[webkit]` case fails at its first click. That fault is present at the base and is not this task's; no failure is read as this task's unless it is the date field's.

---

### Task 4: The three docstrings of `test_tasks.py` name QC-36 (`tests/e2e/test_tasks.py`)

**Dependencies:** None

**What to build:** The module docstring and the docstrings of `test_browser_task_markup_title_is_literal_on_task_and_project` and `test_browser_edit_title_is_literal_on_task_and_project` name NFDR QC-36 where they gloss typed text shown as text, in place of NFR-4 and NFR-5 (CP-841). The module docstring still names the SRS requirements the file checks, FR-15, FR-16 and FR-24. Every line outside those docstrings is as at the base (CP-842).

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `tests/e2e/test_tasks.py` module docstring (line 5 at the base) — names QC-36 for typed text shown as text, still names FR-15, FR-16 and FR-24, and names neither NFR-4 nor NFR-5. Checked by `grep -n -E 'NFR-4|NFR-5' products/tracker18/tests/e2e/test_tasks.py`, which prints nothing, and by reading the docstring.
- `tests/e2e/test_tasks.py` docstring of `test_browser_task_markup_title_is_literal_on_task_and_project` (line 94 at the base) — names FR-15 and QC-36 and no NFR. Checked by reading it.
- `tests/e2e/test_tasks.py` docstring of `test_browser_edit_title_is_literal_on_task_and_project` (line 117 at the base) — names FR-16 and QC-36 and no NFR. Checked by reading it.
- `tests/e2e/test_tasks.py` changes in docstring text only — checked by `git diff "$(git merge-base main HEAD)" -- products/tracker18/tests/e2e/test_tasks.py`, every added or removed line of which is inside one of the three docstrings; no test name, step or assertion line is in it.
- `tests/e2e/test_smoke.py`, `test_first_project.py`, `test_unreadable_data.py` and `test_start_command.py` unchanged — checked by `git diff "$(git merge-base main HEAD)" -- products/tracker18/tests/e2e/test_smoke.py products/tracker18/tests/e2e/test_first_project.py products/tracker18/tests/e2e/test_unreadable_data.py products/tracker18/tests/e2e/test_start_command.py`, which prints nothing.

#### Implement

Verified by review — no test.

#### Verification gate

The fast gate (Task 1's command), then the four checks above, typed from the worktree root.

Pass criteria: every criterion above is met on reading the diff; the fast gate exits 0, and NFDR QC-11's pointer test, `tests/architecture/test_trace.py`, passes over the file.

---

### Task 5: The walk reader's docstrings count QC-89's walk (`tests/architecture/test_e2e_walk_reader.py`, `tests/conftest.py`)

**Dependencies:** Task 1 (the walk it names)

**What to build:** The module docstring of `test_e2e_walk_reader.py` names QC-89 among the walks that share the reader, and its count of them matches. The docstring of `tests/conftest.py` says the same count where it says "The four layer-6 walks over the end-to-end harness share it". Docstrings only (CP-841's neighbour: nothing else in either file moves).

#### Deliverables verified by review (no test asserts these — the gate is the diff)

- `tests/architecture/test_e2e_walk_reader.py` module docstring — names QC-89 beside QC-74, QC-76, QC-82, QC-86 and QC-88, and counts five walks in place of four. Checked by reading it against `grep -rl end_to_end_walk_of products/tracker18/tests/architecture`, which lists the five walk modules `test_e2e_no_fetch.py`, `test_e2e_page_address.py`, `test_e2e_runtime_socket.py`, `test_e2e_no_skip.py` and `test_e2e_pointer_press.py`, and the reader's own test.
- `tests/conftest.py` docstring (line 34 at the base) — says five layer-6 walks, in place of four. Checked by reading the sentence against the same listing.
- Only docstring text changes in the two files — checked by `git diff "$(git merge-base main HEAD)" -- products/tracker18/tests/architecture/test_e2e_walk_reader.py products/tracker18/tests/conftest.py`, every line of which is inside a module docstring.

#### Implement

Verified by review — no test.

#### Verification gate

The fast gate (Task 1's command).

Pass criteria: every criterion above is met on reading the diff; the fast gate exits 0.

---

### Task 6: The port's two new acts and the bare page's scripts (`tests/e2e/pages.py`, `tests/unit/test_e2e_pages.py`)

**Dependencies:** None

**What to build:** `BrowserSession` gains two acts and the module gains what they use (CP-827 to CP-829). `hold_bare_page(self) -> None` makes the document the browser holds now into the bare page: one button, the start press's target, and no word; it opens no address, fetches nothing, and clears any earlier record of a press. `start_press_reached(self) -> bool` is `True` once the bare page's button itself has received a trusted pointer press, and `False` before that and on any page that is not the bare page. Each base body raises `NotImplementedError`, as every port act does. The module gains `BARE_PAGE_SCRIPT: str` and `START_PRESS_SCRIPT: str`, script bodies that take no element argument, in the form of `MARK_SCRIPT` and `REPLACED_SCRIPT`, and `START_BUTTON: Target`, a CSS target of the bare page's button built with `targets.css`.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_pages.py`)

- `test_each_new_session_method_raises_not_implemented_on_the_port` — layer 1 Unit — fakes: none — the existing test of the port's steps gains `hold_bare_page` and `start_press_reached` (a modified test, and the existing test that the port names every new method once covers both).
- `test_the_start_button_is_a_css_target` — layer 1 — fakes: none — `START_BUTTON` is a target of the CSS kind.
- `test_the_bare_page_script_names_no_address_and_neither_clicks_nor_dispatches` — layer 1 — fakes: none — `BARE_PAGE_SCRIPT` holds no `http`, `src` or `href`, no `.click(` and no `dispatchEvent`.
- `test_the_start_press_script_reads_a_strict_true` — layer 1 — fakes: none — `START_PRESS_SCRIPT` ends in a `=== true` comparison, and holds neither `.click(` nor `dispatchEvent`.

#### Implement

Infer from failing tests.

# Hint: Build the page with DOM calls on the document the session already holds, which is `about:blank` or `data:,` for a new session. No address is opened, nothing is fetched, and no markup is parsed from a string. Make `document.body` when the document has none. The button has `type="button"`, the id `START_BUTTON` selects, no text, and a fixed box of its own set through its `style`, so the press has an area to land on. The press is recorded on `window` under a property named like `MARK_PROPERTY`. The listener sits on the button itself, for `click`, and records only when `event.isTrusted` and `event.target` is the button. The script clears any earlier record when it writes the page. `START_PRESS_SCRIPT` returns that property `=== true`. Neither script may contain `.click(` or a dispatch of any event, so that Task 1's walk passes over them.

#### Verification gate

The fast gate (Task 1's command).

Pass criteria: this task's tests pass; the command exits 0 with no new failure, Task 1's walk over the committed tree included.

---

### Task 7: The count's words (`tests/e2e/releases.py`, `tests/unit/test_e2e_releases.py`)

**Dependencies:** None

**What to build:** `launch_count(launches: int) -> str` gives the number written as a count and its noun in a plural form, in `change_text.md`'s words (CONTENT § Message patterns, *The release line*), for example `1 launch` and `2 launches`. Both the release line and the failures use it. Only this function of sub-job B lands here: `ReleaseLines.record` and the line's shape change with Task 12, so that no commit has a `record` that requires a count while `legs._driving` passes none.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_releases.py`)

- `test_launch_count_writes_one_launch_and_several_launches_in_change_texts_words` — layer 1 Unit — fakes: none — `launch_count(1)` and `launch_count(2)` equal the singular and plural forms `change_text.md` gives, and `launch_count(5)` the plural form with its number.
- `test_launch_count_never_says_why_a_launch_was_repeated` — layer 1 — fakes: none — the result for 1, 2 and 5 holds none of "retried", "again", "flaky" or "unreliable".

#### Implement

Infer from failing tests.

#### Verification gate

The fast gate (Task 1's command).

Pass criteria: this task's tests pass; the command exits 0 with no new failure.

---

### Task 8: The two new failures (`tests/e2e/failures.py`, `tests/unit/test_e2e_failures.py`)

**Dependencies:** Task 7 (`launch_count`)

**What to build:** `StartPressMissed(LegDidNotStart)`, built as `StartPressMissed(browser: str, launches: int, release: str)`, keeping each as an attribute. Its message is the line for a browser that did not start (CP-832), in `change_text.md`'s words: it names the browser and the cause, that the browser's pointer press missed the page on every launch the run made; gives `launch_count(launches)` and `release`, which for WebKit already reads `<version> (playwright <release>)`; and names the one step that clears the cause, a new end-to-end run, with its command written as the reader types it. It never names `uv run playwright install webkit` as the step. `LaunchFailedAfterMiss(LegDidNotStart)`, built as `LaunchFailedAfterMiss(error: LegDidNotStart, launches: int)`, keeps both as attributes. Its message is `str(error)` whole and unchanged, followed by `launch_count(launches)` in `change_text.md`'s words for this case (CP-833).

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_failures.py`)

- `test_a_missed_press_failure_names_the_browser_the_missed_press_the_count_and_the_release` — layer 1 Unit — fakes: none — the message is `change_text.md`'s line with the browser, `launch_count(launches)` and the release in it; for WebKit the release reads `27.2 (playwright 1.65.2)`.
- `test_a_missed_press_failure_names_a_new_end_to_end_run_as_the_step` — layer 1 — fakes: none — the message names the new run in `change_text.md`'s words, and holds neither `playwright install` nor `images/build.sh`.
- `test_a_missed_press_failure_keeps_its_browser_its_launches_and_its_release` — layer 1 — fakes: none — the three attributes read back what was given.
- `test_a_failure_after_a_miss_starts_with_the_wrapped_failures_message_unchanged_and_holds_the_count` — layer 1 — fakes: none — the message begins with `str(error)` character for character and holds `launch_count(launches)` in `change_text.md`'s words for this case; both attributes read back.
- `test_each_failure_that_names_a_browser_is_a_leg_failure_and_an_app_error` — layer 1 — fakes: none — the existing parametrized `test_every_harness_failure_is_a_leg_failure_and_an_app_error` takes an instance of each new failure (a modified test).

#### Implement

Infer from failing tests.

#### Verification gate

The fast gate (Task 1's command).

Pass criteria: this task's tests pass; the command exits 0 with no new failure.

---

### Task 9: The Selenium session's two acts (`tests/e2e/drivers.py`, `tests/unit/test_e2e_drivers.py`)

**Dependencies:** Task 6 (the two acts, the two scripts)

**What to build:** `Session.hold_bare_page` and `Session.start_press_reached` keep Task 6's contract by running the two shared scripts in the page. `Session`'s constructor, `click` and `fill` are unchanged. `tests/unit/test_e2e_drivers.py` is a new module, with a docstring naming SRS NFR-11 and acceptance criterion AC-2, and no `CP-` identifier (NFDR QC-11).

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_drivers.py`)

- `test_hold_bare_page_runs_the_bare_page_script_in_the_page` — layer 1 Unit — fakes: a checked mock of a WebDriver driver, handed to `Session`'s constructor — one `execute_script` of `BARE_PAGE_SCRIPT`, with no element argument.
- `test_start_press_reached_runs_the_press_script_and_answers_its_value_as_a_bool` — layer 1 — fakes: the same checked mock, its `execute_script` answering `True`, then `False`, then nothing — one `execute_script` of `START_PRESS_SCRIPT` per call, and `True`, `False`, `False` read back as `bool`.
- `test_click_calls_the_elements_click_with_no_argument` — layer 1 — fakes: the same checked mock, handing back one element — the element's `click()` is called once, with no argument and no keyword (NFDR QC-89 kept).

#### Implement

Infer from failing tests.

# Hint: Each act is one `execute_script` of its script, as `mark_document` and `document_replaced` are.

#### Verification gate

The fast gate (Task 1's command).

Pass criteria: this task's tests pass; the command exits 0 with no new failure.

---

### Task 10: The WebKit session's two acts (`tests/e2e/webkit.py`, `tests/unit/test_e2e_webkit.py`)

**Dependencies:** Task 6 (the two acts, the two scripts)

**What to build:** `WebKitSession.hold_bare_page` and `WebKitSession.start_press_reached` keep Task 6's contract by evaluating the two shared scripts in the page. `click` is unchanged, and still calls the library's pointer click with no argument and no keyword.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_webkit.py`)

- `test_hold_bare_page_evaluates_the_bare_page_script_in_the_page` — layer 1 Unit — fakes: checked mocks of the page and the locator, as the file already hands them — one `evaluate` of `BARE_PAGE_SCRIPT` wrapped as a regular function, on the page.
- `test_start_press_reached_evaluates_the_press_script_and_answers_a_bool` — layer 1 — fakes: the same checked mocks, the page's `evaluate` answering `True`, then `False` — one `evaluate` of `START_PRESS_SCRIPT` per call, and `True`, `False` read back as `bool`.
- `test_click_calls_the_locators_click_with_no_arguments` — layer 1 — fakes: the same checked mocks — the locator's `click()` is called once, with no argument and no keyword, and no `dispatch_event` and no `force`.

#### Implement

Infer from failing tests.

# Hint: Each act is one `page.evaluate` of its script wrapped in `_PAGE_FUNCTION`, as `mark_document` is.

#### Verification gate

The fast gate (Task 1's command).

Pass criteria: this task's tests pass; the command exits 0 with no new failure.

---

### Task 11: The start press and the relaunch (`tests/e2e/starting.py`, `tests/unit/test_e2e_starting.py`)

**Dependencies:** Task 6 (`START_BUTTON`, the two acts), Task 8 (the two failures)

**What to build:** A new harness module that launches a leg's browser until its start press reaches the button (CP-827 to CP-830, CP-833). It exposes `LAUNCH_LIMIT: int = 5`, the one fixed number of launches for every leg, run and machine; `@dataclass(frozen=True) class Started` with `session: BrowserSession` and `launches: int`; and `start_pressed(launch: Callable[[], BrowserSession], *, browser: str, clock: Clock) -> Started`. For each launch `n` from 1 to `LAUNCH_LIMIT`: `launch()` makes the session, and a `LegDidNotStart` it raises propagates as the same object while no launch has missed, and is raised as `LaunchFailedAfterMiss(error, n)`, chained from the error, once one has. The start press runs on that session in this order: `hold_bare_page()`, then `click(START_BUTTON)`, the port's one click act (CP-837), then `wait_until(session.start_press_reached, …, clock=clock)` under the one bound. A `WaitedPastBound` from the click or the wait is a miss (CP-828), not an error. A press that reaches the button gives `Started(session, n)` and leaves the session open for the leg. On a miss the session's `release()` is read and kept, and the session is closed before the next launch begins (CP-830). Any other error of the start press closes the session and propagates unchanged. After `LAUNCH_LIMIT` misses it raises `StartPressMissed(browser, LAUNCH_LIMIT, <the last release read>)`, with every session a missed launch made closed. `browser` names the leg in a failure and nothing else: no wait, step or limit depends on it (CP-844). `starting.py` is no test module and opens with a docstring of the kind the other harness modules open with, naming SRS NFR-11 and acceptance criterion AC-2 and NFDR QC-82. `tests/unit/test_e2e_starting.py` is a new module whose docstring names the same requirement and criterion and holds no `CP-` identifier (NFDR QC-11).

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_starting.py`)

- `test_a_press_that_reaches_on_the_first_launch_gives_started_with_one_launch_and_leaves_the_session_open` — layer 1 Unit — fakes: a checked mock of `BrowserSession` per launch, handed out by the `launch` callable, its `start_press_reached` answering `True`; a checked mock of `Clock` whose readings step past the bound — one launch; `Started(session, 1)`; the session's calls in order are `hold_bare_page`, `click(START_BUTTON)`, `start_press_reached`; `press`, `open` and `go` are never called; `close` is never called.
- `test_a_miss_then_a_reach_gives_two_launches_and_closes_the_first_session_before_the_second_launch` — layer 1 — fakes: two session mocks, the first answering `False`, the second `True`; the same clock mock — `Started(second, 2)`; the first session's `close` is among the calls before the second `launch` is made.
- `test_a_miss_on_every_launch_raises_start_press_missed_after_exactly_the_limit_with_every_session_closed` — layer 1 — fakes: `LAUNCH_LIMIT` session mocks that never reach, each answering a release; the same clock mock — `StartPressMissed` carrying `LAUNCH_LIMIT` launches and the last release read; exactly `LAUNCH_LIMIT` launches made; every session closed.
- `test_a_wait_past_the_bound_from_the_click_is_a_miss` — layer 1 — fakes: a session mock whose `click` raises `WaitedPastBound`, then one that reaches; the same clock mock — the first launch is a miss and the second starts the leg.
- `test_a_leg_did_not_start_from_the_first_launch_propagates_as_the_same_object_with_no_count` — layer 1 — fakes: a `launch` that raises one `BrowserDidNotStart` — that same object reaches the caller, no `LaunchFailedAfterMiss` is made.
- `test_a_browser_that_does_not_start_after_a_miss_is_wrapped_with_the_count_and_the_earlier_session_is_closed` — layer 1 — fakes: a first session mock that misses, then a `launch` that raises `BrowserDidNotStart` — `LaunchFailedAfterMiss` carrying that error and 2 launches, chained from it; the first session closed.
- `test_an_error_from_hold_bare_page_closes_that_session_and_propagates_unchanged` — layer 1 — fakes: a session mock whose `hold_bare_page` raises an error no harness failure names — the session is closed and the same error reaches the caller.
- `test_an_error_from_the_click_or_the_wait_that_is_no_miss_closes_the_session_and_propagates_unchanged` — layer 1 — fakes: a session mock whose `click` raises such an error, and one whose `start_press_reached` does — each session is closed and the same error reaches the caller, with no count and no further launch.
- `test_the_launch_limit_is_an_int_of_at_least_one` — layer 1 — fakes: none — `LAUNCH_LIMIT` is an `int` and is at least 1.
- `test_browser_reaches_only_the_failure` — layer 1 — fakes: the same mocks for two calls that differ only in `browser`, every launch missing — the two make the same launches, presses and waits, and the two failures differ only in the browser they name.

#### Implement

Infer from failing tests.

# Hint: One loop over `range(1, LAUNCH_LIMIT + 1)`, with a `missed` flag set after the first miss to decide whether a `LegDidNotStart` from `launch()` gains the count. Close a session the press did not start with a `started` flag and a `finally`, as `WebKit.start` closes a failed launch, so no broad `except` is written. Catch `WaitedPastBound` alone as the miss, and `LegDidNotStart` alone at `launch()`.

#### Verification gate

The fast gate (Task 1's command).

Pass criteria: this task's tests pass; the command exits 0 with no new failure.

---

### Task 12: Both legs start through the start press, and each release line ends with its count (`tests/e2e/releases.py`, `tests/e2e/legs.py`)

> The two files are one task: once `ReleaseLines.record` requires the count, `legs._driving`'s call without it fails every leg test that records a release, and `_driving` cannot pass a count to a `record` that does not take one.

**Dependencies:** Task 7 (`launch_count`), Task 9 and Task 10 (the two session acts the legs' start press runs), Task 11 (`start_pressed`, `Started`)

**What to build:** In `releases.py`, `ReleaseLines.record(self, browser: str, version: str, launches: int) -> None` keeps the browser's first record, the version and the count together, and a later record for the same browser changes nothing. `ReleaseLines.lines()` gives each line as `{browser} release: {version}, {launch_count(launches)}`, so the count stands after WebKit's bracket and never inside it; `LINE_SHAPE` carries that shape and the module docstring states it. `release_with_library`, `RELEASE_LINES_KEY`, the fixture and the summary hook are unchanged. In `legs.py`, `drive_in_container` and `drive_webkit` keep their signatures and start their browser through `start_pressed`. `_driving` takes the `Started` value in place of the bare session, records `releases.record(leg.name, session.release(), started.launches)` once its session is up, yields the `DrivenBrowser`, and closes the session however the body ends. For a container leg the socket read, the ping, the image lookup, the way across and the container come first, once for the leg, as at the base; then `start_pressed` with a `launch` that calls `drivers.remote` with the container's driver address and the way across's port, and `browser=leg.name`. A failure before the first launch carries no count, and a relaunch reaches neither the runtime nor the image; the container is removed however the leg ends (CP-830, CP-833; NFDR QC-88). For WebKit, `start_pressed` takes `webkit.start` and `browser=WEBKIT_BROWSER`. The module docstring of `legs.py` states the start press. Both legs call `start_pressed` with no limit of their own.

#### Behaviours to verify (developer adds tests to `tests/unit/test_e2e_releases.py`, `tests/unit/test_e2e_legs.py`, `tests/integration/test_e2e_release_lines.py` and `tests/integration/test_e2e_start_press.py`)

*`tests/unit/test_e2e_releases.py`, modified to expect each line with its count (CP-848):*

- `test_one_line_per_recorded_browser_in_leg_order_each_ending_in_its_count` — layer 1 Unit — fakes: none — the existing leg-order test (line 15 at the base), with a count passed to each `record` and each expected line ending in it; the three lines in leg order, the version unchanged.
- `test_a_second_record_for_a_browser_keeps_the_first_version_and_the_first_count` — layer 1 — fakes: none — the existing test (line 27), now with two counts.
- `test_an_unrecorded_browser_gets_no_line` and `test_a_browser_outside_the_three_legs_still_gets_its_line_after_them` — layer 1 — fakes: none — the existing tests (lines 34 and 41), each with the count on its line.
- `test_webkits_count_stands_after_its_bracket_and_never_inside_it` — layer 1 — fakes: none — `WebKit release: 27.2 (playwright 1.65.2), 2 launches`, in `change_text.md`'s words for the count.
- `test_no_line_holds_retried_again_flaky_or_unreliable` — layer 1 — fakes: none — for a count of 1 and of 2.

*`tests/unit/test_e2e_legs.py`, modified and new:*

- `test_the_release_is_recorded_once_before_the_yield_with_its_count_and_not_at_all_when_the_start_fails` — layer 1 — fakes: a checked mock of `ReleaseLines`; session mocks that report the start press reached; a checked mock of `Clock` whose readings `wait_until` can add the bound to (the existing `clock_of` reading never moves, and the helper changes as the design says) — the record is made once with the count, after the start, and not at all when the start fails (CP-848). It keeps all three clauses of the existing test (line 297 at the base).
- `test_a_container_leg_whose_first_press_misses_asks_the_drivers_again_in_the_same_container` — layer 1 — fakes: checked mocks of `Engine`, `Drivers`, `BrowserSession`, `Clock` and the way across, as the file hands them — `drivers.remote` is called twice with the same driver address and proxy port; the image is listed and the container created once; the engine gets no request between the launches.
- `test_a_container_leg_removes_its_container_and_closes_every_session_when_every_launch_misses` — layer 1 — fakes: the same mocks, every press missing — `StartPressMissed` reaches the caller, `LAUNCH_LIMIT` sessions are closed, the container is removed, and nothing is recorded.
- `test_a_container_leg_records_its_release_with_two_launches_after_one_miss` — layer 1 — fakes: the same mocks — one miss then a reach; the record carries 2 launches.
- `test_a_webkit_leg_whose_first_press_misses_starts_the_adapter_again_and_closes_the_first_session` — layer 1 — fakes: checked mocks of `WebKit` and `BrowserSession`, and of `Clock` — `webkit.start` is called twice; the first session is closed; the record carries 2 launches.
- `test_a_no_runtime_from_the_ping_and_an_image_not_built_propagate_unchanged_with_no_launch_made` — layer 1 — fakes: as the file hands them — the existing tests (lines 199 and 207), kept; `drivers.remote` is never called.

*`tests/integration/test_e2e_release_lines.py`, modified (CP-848):*

- The tests at lines 32, 46, 59, 71 and 97 to 100 each pass a count to `record`, and each expected line ends with it — layer 2 Integration — fakes: none; the release plugin in a `pytester` run in this process, as now. The check at line 102 that WebKit's line ends with its bracket becomes a check that the bracket comes before the count. The tests at lines 65 and 79 keep their checks: no line for a browser the run did not drive, and no line in a second run in the same process.

*`tests/integration/test_e2e_start_press.py`, new — the harness test NFDR QC-82's *verified by* names (CP-836):*

All seven are layer 2 Integration, with, in the planted conftest, a checked-mock WebKit adapter whose `start` hands out checked-mock sessions with their presses scripted, and a checked-mock `Clock`; `drive_webkit` and `ReleaseLines` are the real ones, with `-p tests.e2e.releases` loaded. Each runs pytest through `pytester` over a planted session `browser` fixture that calls the real `drive_webkit`, and two planted tests that use it, one of them clicking. The count is read only from the release line and the failure line.

- `test_a_leg_whose_press_misses_on_every_launch_errors_each_test_naming_the_fault_and_prints_no_release_line` — every launch misses: the outcomes are errors only, one per test, with no `passed`, `skipped` or `failed` result. Each error report names the missed press, `launch_count(LAUNCH_LIMIT)` and `27.2 (playwright 1.65.2)`. No `WebKit release:` line is printed. It fails on a harness that skips, passes, fails without naming the fault, or leaves the count off the failure line.
- `test_a_miss_then_a_reach_prints_two_launches_on_the_release_line` — the release line reads `WebKit release: 27.2 (playwright 1.65.2), 2 launches`.
- `test_a_reach_on_the_first_launch_prints_one_launch_on_the_release_line` — the line ends with `launch_count(1)`, so the count is printed every time, 1 included.
- `test_a_webkit_build_that_is_not_installed_fails_with_the_bases_words_and_no_count` — the first `start` raises `WebKitNotInstalled`: its report holds the base's words, and no count.
- `test_a_first_launch_that_ends_in_a_library_error_fails_with_the_bases_words_the_librarys_message_and_no_count` — the first `start` raises `BrowserDidNotStart`.
- `test_a_launch_that_ends_in_a_library_error_after_a_miss_fails_with_the_bases_words_the_librarys_message_and_the_count` — a miss, then a `start` that raises `BrowserDidNotStart`: the report holds the base's words, the library's message and `launch_count(2)`.
- `test_each_collected_id_is_reported_once_with_one_outcome_on_a_run_where_a_launch_missed` — under `-v`, every collected id appears once.

#### Held by review (omit when every rule of this task reaches a test)

- CP-843 — the tracker's own code and the images are not touched. No test asserts it (a guard written into the suite would keep asserting a fixed commit after the seal). It is held by `git diff "$(git merge-base main HEAD)" --stat -- products/tracker18/main.py products/tracker18/errors.py products/tracker18/domain products/tracker18/application products/tracker18/persistence products/tracker18/web products/tracker18/images`, which prints nothing, typed from the worktree root.
- CP-834 — no dependency is added and no test is run again. `git diff "$(git merge-base main HEAD)" -- products/tracker18/pyproject.toml products/tracker18/uv.lock` prints nothing, and NFDR QC-39's `tests/architecture/test_pins.py` passes. The second half is held by Task 2's walk and by the collected ids in `-v` output, each once.
- CP-844 and CP-845 — nothing the change adds waits, steps or limits differently by leg, browser name, release or operating system, and no test asserts a speed. Held by reading the diff, and by `tests/architecture/test_harness_timers.py` (NFDR QC-48), which passes. `start_pressed`'s `browser` reaches only the failure (Task 11's last test).
- CP-846 — the collection is the base's 50 ids. Checked by `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ --collect-only -q`, which lists 50 test ids, 16 for each leg and 2 with no browser id, and by `tests/integration/test_e2e_collection.py`, which passes as it stands.

#### Implement

Infer from failing tests.

#### Verification gate

The full gate (Task 3's command), typed from the worktree root.

Pass criteria: this task's tests pass, and `test_e2e_without_runtime.py`, `test_e2e_webkit_absent.py`, `test_e2e_collection.py` and every walk of `tests/architecture/` pass as they stand. On a run in which each leg's start press reaches its button within the limit, the command exits 0, and `uv run --locked --project products/tracker18 pytest products/tracker18/tests/e2e/ -v -rs` reports each of the 50 tests PASSED, no `SKIPPED`, `XFAIL`, `XPASS` or `RERUN` line, and one release line for each of Chrome, Firefox and WebKit in that order, each ending in its count (CP-849, CP-850). On a run in which WebKit's press misses on every launch, the 16 `[webkit]` tests end as errors with the missed-press failure and the run exits non-zero: NFDR § 9 records that as correct, so such a run is neither this task's red nor its pass.
