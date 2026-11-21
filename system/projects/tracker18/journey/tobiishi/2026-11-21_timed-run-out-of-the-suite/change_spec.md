# Change Spec — the timed run out of the suite

**Date:** 2026-11-21
**Category:** nfdr
**Behaviour:** changing
**Request:** the **Request** of `change_request.md` in this folder, quoted whole:

> Take the timed-run measurement out of the suite, so the suite stops failing on a slow or loaded
> machine when nothing is wrong with the code. Four tests and one constant do this today, and one new
> check keeps it from coming back:
>
> 1. **The four tests that read the machine's clock.** In
>    `products/tracker18/tests/integration/test_timed_run.py`, the calls `status = harness.main(tmp_path)`
>    at lines 90, 221, 502 and 803 hand the harness no timer, so `main` falls back to its default
>    `time.perf_counter` and each test then asserts the real measurement came in under its bar
>    (`"over" not in report`). Give each of the four a timer of the test's own, the way every other call
>    in that file already does, so each one checks the harness's verdict, its report and its refusals
>    and nothing that depends on how fast the machine is. What each test checks about the verdict,
>    report and refusals stays the same; only where the time readings come from changes. After the
>    change, `grep -n 'harness\.main(tmp_path)'` on that file finds none of the four.
> 2. **The layer-6 walk QC-48 names.** Add a test under `products/tracker18/tests/architecture/` that
>    walks every Python module under `products/tracker18/tests/` except `tests/timed_run.py` and fails on
>    any call of the harness's `main`, or of any of its `measure_` or `timed_` functions, that hands in
>    no timer of its own. All of these default `timer` to `time.perf_counter`, so such a call is a test
>    reading the machine's clock through the harness (NFDR QC-48, its *verified by* clause, read whole).
>    It passes on the committed tree, and it must be shown to fail on a temporary copy of a test that
>    makes such a call. That copy is made in a disposable directory, never in the product's main
>    checkout.
> 3. **The fresh-clone deadline.** Raise `STAND_IN_DEADLINE_SECONDS` in
>    `products/tracker18/tests/integration/test_fresh_clone.py` from 4 to a value above 4. NFDR RN-28
>    says raising that bound is owed now. Its value is a bound on how long the test waits, not a speed
>    bar, and any assertion built from it (such as the one at line 545) moves with it.
>
> What must not be weakened:
>
> - The harness `tests/timed_run.py` keeps its 1-second bar and its measurements. The by-hand run is not
>   changed. `python3 tests/timed_run.py`, run from `products/tracker18`, still exits 0.
> - No test asserts a speed, and none is added that does. Every other bound on how long a test waits
>   for something to happen stays as it is.
> - The project card's `Test command:` is not edited, and it exits 0 at the end. Putting the end-to-end
>   run back into it is the `browser-harness` station's.
> - Not in this change: the browser legs and the images' start (`browser-harness`), the carried
>   end-to-end tests (`carried-e2e-through-browsers`), and the README text (`setup-text`).

**Language resolution:** Python — step 1, `project.md` `Languages:` — `python/README.md` opened; JavaScript — step 1, `project.md` `Languages:` — `javascript/README.md` opened; Shell — step 1, `project.md` `Languages:` — `shell/README.md` opened

Every path below is relative to the product root, the directory `project.md` `Product path:` names,
unless it says otherwise. "The harness" is `tests/timed_run.py`.

**Review folded:** 83472b238ab09181

---

## Change Summary

The suite stops measuring the tracker's speed. The four harness tests that run the real measurement
get timers of their own, a new layer-6 walk fails on any test that calls the harness with no timer
(NFDR QC-48), and the fresh-clone test's stand-in deadline rises from 4 to 30 seconds (NFDR RN-28).
The by-hand timed run, its 1-second bar and every other wait bound stay as they are.

---

## Rules

### The four tests that read the machine's clock

- **CP-509:** In `tests/integration/test_timed_run.py`, each of the four tests whose call
  `status = harness.main(tmp_path)` stands at line 90, 221, 502 and 803 on the base —
  `test_timed_run_exercises_and_reports_task_volume`,
  `test_timed_run_reports_edit_and_landing_at_exact_volume`,
  `test_timed_run_reports_label_add_and_remove_at_volume` and
  `test_timed_run_reports_name_save_and_landing_at_exact_volume` — hands the harness's `main` a timer
  of the test's own as an argument of that call. The timer's readings are values the test sets, and
  they put every timed action under the harness's 1-second bar, so each test's outcome is the same on
  a quiet machine and a loaded one. After the change,
  `grep -n 'harness\.main(tmp_path)' tests/integration/test_timed_run.py` prints nothing and exits 1.
- **CP-510:** Each of the four keeps every assertion it makes on the base: the run's exit status is
  `0`, each report line it names is present, the fixture it saved holds the counts and values it
  checks, and the report holds neither `over` nor `refused`. None of those assertions is dropped or
  loosened. No other test in the file changes.

### The layer-6 walk (NFDR QC-48)

- **CP-511:** A new test module under `tests/architecture/` holds the walk that NFDR QC-48's
  *verified by* names (§ 5), and § 10's row "no test in the suite times the tracker with the
  machine's clock" — `pytest tests/` · layer 6, gated at the suite. It reads every Python module under
  `tests/`, at any depth, except the harness itself, and fails on every **harness call that hands in
  no timer** (CP-512, CP-513). Its failure names, for each such call, the module's path relative to
  the folder the walk reads, and the call's line number. On the product's tree that folder is
  `tests/`, so the path is the module's path under `tests/`. For a folder a CP-516 test hands it, the
  path is the module's path under that folder.
- **CP-512 — which calls are harness calls.** A harness call is a call whose function name is
  written in the call's own text, as `main` or as a name beginning `measure_` or `timed_`, and is
  reached through a name that the text of the modules the walk reads binds to the harness module or
  to one of those functions of it. A name is so bound in exactly three ways, each written in a walked
  module: by an import of the harness module or of one of its functions, under its own name or another,
  with the module's name written out; by an assignment from a name already so bound; or by a pytest
  fixture, defined in a walked module, that returns the harness module or one of those functions,
  reached as a test's parameter. That is the whole domain, and its boundary is the walked modules'
  text. Which syntax the walk reads for each of the three ways is `development-design`'s, and every
  way passes CP-516's planted case for it. Two kinds of call fall outside the domain and never fail
  the walk: a call whose function name is built at run time rather than written in the call (Out of
  Scope), and a call of a function of the same name that belongs to another module — the tracker's own
  `main` in `main.py`. The set of harness functions is the harness's own, so a function the harness
  gains later under one of those names is in it without the walk being edited.
- **CP-513 — what handing in a timer is.** A harness call hands in a timer when the call's own text
  shows one, in any of four forms: an argument named `timer`; an argument in the place the called
  function's own signature gives its `timer` parameter; the key `"timer"`, written as a string, in a
  dict display the call unpacks with `**`; or an item of a list or tuple display the call unpacks with
  `*` that lands in the timer's place. An argument's place is counted from the call's first argument,
  each item of a `*` display taking one place; once a `*` argument that is not a display stands in the
  call, no later argument has a known place. A `*` or `**` argument that is not a display — a name, a
  call or any other expression — shows no timer, so a call whose timer could come only through such an
  argument hands in none. The walk judges whether a timer is handed in, never what the handed-in timer
  is.
- **CP-514:** The walk fails when it reads no module, and fails when the modules it reads hold no
  harness call at all. (The first is NFDR § 9's rule that every layer-6 walk fails when what it
  reads holds nothing.)
- **CP-515:** The walk passes on the tree as this change leaves it.
- **CP-516:** The walk is shown to fail by tests of its own. Each builds a folder of modules in a
  temporary directory the test makes, never under the product's `tests/` and never anywhere in the
  product's checkout, and hands that folder to the walk:
  - a module that calls the harness's `main` with no timer, one that calls a `measure_` function with
    no timer, and one that calls a `timed_` function with no timer each fail the walk, and the
    failure names that module and that line;
  - a module whose harness calls all hand in a timer, by name, in the timer's place, by the key
    `"timer"` in a `**` dict display, and as an item of a `*` list display in the timer's place,
    passes;
  - a module that calls the harness's `main` with a mapping unpacked by name as its only possible
    timer fails;
  - for each of CP-512's three ways of binding a name — an import of the harness module under another
    name, an import of one of its functions, and a fixture defined in the folder that returns the
    harness module — a call through that name with no timer fails;
  - a folder whose modules hold a call of the tracker's own `main` with no argument, beside harness
    calls that all hand in a timer, passes;
  - an empty folder fails, and so does a folder whose modules hold no harness call (CP-514).
- **CP-517:** The new module's opening docstring names the SRS requirement and the acceptance
  criterion it checks — SRS NFR-1 and AC-15, the ones QC-48 traces to — and names NFDR QC-48 as its
  clause, so the pointer test passes on it (NFDR QC-11, which requires every test module to name the
  requirements or acceptance criteria it checks).
- **CP-518:** The walk reads files only. It starts no process and no tracker, reads no clock, and
  asserts no duration.

### The fresh-clone deadline (NFDR RN-28)

- **CP-519:** `STAND_IN_DEADLINE_SECONDS` in `tests/integration/test_fresh_clone.py` rises from `4`
  to `30`. Every place that reads it reads the new value, the assertion of
  `test_a_run_that_prints_nothing_fails_at_its_deadline` (line 545 on the base,
  `elapsed < STAND_IN_DEADLINE_SECONDS + STOP_BOUND_SECONDS + 5`) included. That assertion keeps its
  form, so it now bounds the run at 45 seconds, still under the 60 seconds the stand-in sleeps, and
  the test still shows the run ending at its deadline and not at the stand-in's end.
- **CP-520:** Every other bound on how long a test waits stays as it is. In
  `tests/integration/test_fresh_clone.py` those are `STOP_BOUND_SECONDS = 10`,
  `PAGE_RETRY_SECONDS = 0.1`, `REQUEST_TIMEOUT_SECONDS = 2`, `README_DEADLINE_SECONDS = 600`, the
  2-second connection timeout at line 119 and the 0.5-second deadline at line 637. In every other
  module under `tests/`, every wait bound stays as it is.

### What stays as it is

- **CP-521:** The change does not edit the harness. It keeps its 1-second bar, its measurements and
  their defaults. `python3 tests/timed_run.py`, run from the product root at
  `development-implementation` on the owner's machine, exits 0, as it did at the base. That run is
  the one that counts, because NFDR QC-48's *verified by* and § 10's response-time row gate the
  measurement there and in no gate the card's `Test command:` runs. A run elsewhere, or under another
  load, neither meets nor breaks this rule.
- **CP-522:** The project card's `Test command:` is not edited, and it exits 0 on the tree this
  change leaves.
- **CP-523 — no test asserts a speed.** On the tree this change leaves, no test the suite runs
  asserts a speed: none calls the harness's `main`, or one of its `measure_` or `timed_` functions,
  with the machine's clock as its timer, and none fails because an action of the tracker took longer
  than a bar (NFDR QC-48). Every test this change adds or changes — the four CP-509 names, the walk
  CP-511 holds and the tests CP-516 adds — compares no duration with a bar. At the base, the four
  CP-509 names are the only tests that run the harness's real measurement (Verified Claims), and the
  walk holds the harness half from this change on. That no other test fails on a duration is
  QC-48's review at `development-design`, which NFDR § 10's closing paragraph names, because a
  scanner cannot tell a bar on the tracker's speed from a bound on a wait. A bound on how long a test
  waits for something to happen is not a speed bar (QC-48's last sentence), so CP-519's deadline and
  CP-520's bounds are not speed assertions.

---

## Examples

| Scenario | Expected behavior |
|---|---|
| CP-509: after the change, `grep -n 'harness\.main(tmp_path)' tests/integration/test_timed_run.py` | prints nothing; exit 1 |
| CP-509, CP-510: the four tests run on a machine with a load average of 100 | each passes, as on a quiet machine: exit status `0`, its report lines present, no `over`, no `refused` |
| CP-510: `test_timed_run_reports_label_add_and_remove_at_volume` after the change | still asserts both label fixtures at 1,000 tasks of 20 comments, both length lines, and no `over` or `refused` in the report |
| CP-511, CP-515: `pytest tests/architecture/` on the tree the change leaves | the walk passes |
| CP-511, CP-516: a planted module `test_planted.py`, line 2 `harness.main(tmp_path)`, in a folder the test hands the walk | the walk fails, naming `test_planted.py` by its path under that folder, and line 2 |
| CP-512, CP-516: a planted module, `from tests.timed_run import measure_task_volume` then `measure_task_volume(site, saved_data)` | the walk fails on that call |
| CP-512, CP-516: a planted module, `harness.timed_creates(site=s, to_time=[])` | the walk fails on that call |
| CP-513, CP-516: `harness.main(tmp_path, ticks)`; `harness.measure_task_edit(site, data, ticks)`; `harness.measure_comment_add(site=s, saved_data=d, timer=ticks)` | each hands in a timer; none fails the walk |
| CP-513: `harness.main(tmp_path, timer, **handed_in)` (line 5968 on the base) | hands in a timer in the timer's place; does not fail |
| CP-513, CP-516: `harness.main(tmp_path, **{"timer": ticks})` | the key `"timer"` is written in the dict display; hands in a timer; does not fail |
| CP-513, CP-516: `harness.main(tmp_path, *[ticks])` | the display's one item lands in `main`'s second place, the timer's; does not fail |
| CP-513, CP-516: `harness.main(tmp_path, **handed_in)` | a mapping unpacked by name shows no timer, and nothing else hands one in; fails the walk |
| CP-512, CP-516: a planted module, `import tests.timed_run as h`, then `h.main(tmp_path)` | the walk fails on that call |
| CP-512, CP-516: a planted folder whose fixture returns the harness module, and a test taking that fixture as `runner` that calls `runner.measure_task_volume(site, saved_data)` | the walk fails on that call |
| CP-512: `getattr(harness, f"measure_label_{action}")(site, saved_data)` | the function name is built at run time; outside the walk's domain; does not fail it (Out of Scope) |
| CP-512, CP-516: a planted folder holding `main.main()` of the tracker's `main.py` beside `harness.main(tmp_path, ticks)` | `main.main()` is not a harness call; the walk passes |
| CP-514, CP-516: the walk handed an empty folder | fails |
| CP-514, CP-516: the walk handed a folder of modules with no harness call | fails |
| CP-517: the pointer test over the new module | passes; its docstring names SRS NFR-1, AC-15 and NFDR QC-48 |
| CP-518: the walk's module read for what it starts | no process, no tracker, no clock read, no duration asserted |
| CP-519: `test_a_run_that_prints_nothing_fails_at_its_deadline` after the change | its finding is "printed no first line" and the run ends in under 45 seconds |
| CP-519: a stand-in that prints its first line 10 seconds after it starts | inside the 30-second deadline, so the run does not fail for want of a first line (it failed at 4) |
| CP-520: `README_DEADLINE_SECONDS`, `STOP_BOUND_SECONDS`, `PAGE_RETRY_SECONDS`, `REQUEST_TIMEOUT_SECONDS` after the change | 600, 10, 0.1 and 2, as on the base |
| CP-521: `python3 tests/timed_run.py` from the product root, at `development-implementation` on the owner's machine | exits 0; the harness file is byte for byte the base's |
| CP-522: the card's `Test command:` after the change | the same line as on the base; exits 0 |
| CP-523: the tests this change adds and changes, read for a comparison of a duration with a bar | none holds one; the walk passes on the tree, so no test calls the harness with no timer |

---

## Verified Claims

All runs below were made at the base commit `07ee548a` (the commit the change's worktree was cut
from), in a throwaway clone of the repository checked out at that commit and removed afterwards, on
the owner's Mac with the real clock and no harness swapped in. "The scan" is a short AST script
written for this check: it lists each attribute call named `main`, or beginning `measure_` or
`timed_`, under `tests/` (the harness left out) that passes no `timer=` and nothing in the timer's
place. It stands in for nothing the change builds. It only shows that the predicate CP-512 and
CP-513 state separates the tree as claimed.

| Claim | Verified by | What came back |
|---|---|---|
| The four calls at lines 90, 221, 502 and 803 of `tests/integration/test_timed_run.py` are `status = harness.main(tmp_path)`, and every other harness call in that file hands in a timer (CP-509) | the scan over `tests/` at the base; the four lines read | `07ee548a`: the scan flags exactly those four lines. The file holds 151 lines naming `harness.main`, `harness.measure_` or `harness.timed_` |
| No module under `tests/` but `test_timed_run.py` and the harness names the harness (CP-512) | `grep -rln timed_run tests` at the base | `07ee548a`: those two files only |
| Only `main`, `measure_task_volume`, `measure_task_edit`, `measure_label_add` and `measure_label_remove` default `timer` to `time.perf_counter`. `timed_creates` and the other twelve `measure_` functions take `timer` as a keyword with no default (Locked Answers, gap 1) | an AST read of the harness's function signatures at the base | `07ee548a`: as stated, 18 functions in all, `main` at line 1821 |
| Two harness calls hand arguments through `**` unpacking, and both pass the timer in its place (CP-513) | AST read of `tests/` at the base | `07ee548a`: lines 5412 (`harness.main(tmp_path, _run_readings(), **{name: rejected})`) and 5968 (`harness.main(tmp_path, timer, **handed_in)`) |
| No test calls the tracker's own `main` in-process today, and `main.py`'s `main` takes `argv` (CP-512) | `grep` for `main.main(` under `tests/`; `main.py:197` read | `07ee548a`: no match; `def main(argv: list[str] \| None = None) -> int:` |
| The four tests pass at the base on the real clock (CP-510, the assertions they keep) | `pytest` on the four tests by id | `07ee548a`: 4 passed in 16.83 s |
| On a post-change tree, the four tests pass with a timer of their own and keep every assertion, and the grep finds none of the four (CP-509, CP-510, CP-515) | constructed in the clone: each of the four calls given the file's existing whole-run readings timer as its second argument, nothing else changed; then the grep, the scan, and `pytest tests/integration/test_timed_run.py tests/integration/test_fresh_clone.py` | grep exit 1; the scan flags nothing; 401 passed in 1081 s |
| A module calling `main`, a `measure_` and a `timed_` function with no timer is told apart from the tree (CP-516) | a planted `tests/unit/test_planted.py` in the clone, then the scan | the scan flags `main` (line 2), `measure_task_volume` (line 3), `measure_comment_add` (line 4) and `timed_creates` (line 5) |
| `STAND_IN_DEADLINE_SECONDS = 4` at line 456, and line 545 reads `assert elapsed < STAND_IN_DEADLINE_SECONDS + STOP_BOUND_SECONDS + 5` (CP-519) | the file read at the base | `07ee548a`: as stated |
| At 30, the fresh-clone tests still pass, the deadline test included (CP-519) | the constructed tree above, with `STAND_IN_DEADLINE_SECONDS = 30` | passed (within the 401) |
| The stand-ins that wait out the deadline sleep 60 seconds (CP-519) | `grep -n 'sleep(' tests/integration/test_fresh_clone.py` at the base | `07ee548a`: lines 542, 550, 558 and 636, each `time.sleep(60)` |
| The other wait bounds at the base (CP-520) | `grep` for `_SECONDS =` and `timeout=` in `tests/integration/test_fresh_clone.py` | `07ee548a`: lines 39–41 hold 10, 0.1 and 2; line 119 `timeout=2`; line 455 holds 600; line 637 `deadline_seconds = 0.5` |
| The harness's bar is 1 second (CP-521) | `tests/timed_run.py:108` read | `07ee548a`: `LIMIT_SECONDS = 1.0` |
| `python3 tests/timed_run.py`, run from the product root, exits 0 (CP-521) | the command, in the clone | `07ee548a`: exit 0, 4.03 s, 106 report lines |
| The card's `Test command:` runs pytest over `products/tracker18/tests/`, so it collects a new module under `tests/architecture/` (CP-511, CP-522) | `project.md` line 10 read | `07ee548a`: as stated. The full command was not run at the base; CP-522's exit 0 is the implementation's suite gate |
| The highest `CP-` number in the project's record is 508 | `grep -rhoE 'CP-[0-9]+'` over the project's change folders and the product | 508; this spec starts at 509 |

No rule pins output that renders a language-level fact, so there are no language-rendering rows.

---

## Out of Scope

- The browser legs and the images' start (`browser-harness`), the carried end-to-end tests
  (`carried-e2e-through-browsers`), the README text (`setup-text`), and putting the end-to-end run
  back into the card's `Test command:` (`browser-harness`).
- QC-80's load test and how the card's run leaves it out. NFDR QC-80 places that in the change that
  writes that test.
- A harness call whose function name is built at run time rather than written in the call, such as
  `getattr(harness, f"measure_label_{action}")`. It is outside CP-512's domain, and the walk does not
  decide it. CP-523 and QC-48's obligation still bind it, and § 10's review at `development-design`
  holds it.
- What a handed-in timer is. A test that hands in `time.perf_counter` by name passes the walk
  (CP-513). CP-523 and QC-48's obligation still forbid it, and RN-28 leaves it to review because the
  walk is narrow on purpose.
- Editing a test outside `tests/integration/test_timed_run.py` and
  `tests/integration/test_fresh_clone.py`, beyond adding the walk's module and CP-516's tests. A bound
  on a wait in another module is not a speed bar (QC-48's last sentence), and stays (CP-520). Whether
  some other test fails on a duration is held by CP-523 and QC-48's review, not by an edit here.
- Editing any product document. QC-48's *verified by* and RN-28 both say every harness function
  defaults its timer to `time.perf_counter`, and the harness holds five that do and thirteen that
  require one (Verified Claims). Correcting that wording is the document owner's, not this change's.

---

## Locked Answers (the divergence record — self-review 2026-11-21)

- **Gap 1 — the harness functions' defaults (b):** the request says that all of the harness's `main`,
  `measure_` and `timed_` functions default `timer` to `time.perf_counter`. Five do, and the other
  thirteen take a required keyword `timer`. The walk still covers all of them, by name (CP-512),
  because that is the set the request and QC-48 name. A call of a required-timer function with no
  timer is a test that cannot run as intended, and a function the harness later gives a default
  would read the clock. Reason: the rule must not rest on a claim the tree contradicts, and covering
  the whole named set costs nothing on the tree as it stands.
- **Gap 2 — a timer handed in through unpacking (b):** a timer the call's own text shows counts,
  including the key `"timer"` in a `**` dict display and an item of a `*` display in the timer's
  place, and a `*` or `**` argument that is not a display shows none (CP-513). Reason: the request
  fails only a call that hands in no timer, and a display written in the call shows its contents, so
  failing it would fail a call the request does not ask to fail. What a name or a call unpacks is not
  in the call's text, and passing such a call would let a clock-reading call through unread. The two
  unpacking calls the tree holds both pass the timer in its place, so none fails. This is reversible:
  loosening it later breaks no test.
- **Gap 3 — what counts as a harness call (b):** the request names the harness's functions but not
  how a module reaches them. CP-512 closes the domain at the walked modules' text: a function name
  written in the call, through a name bound by an import, an assignment or a fixture written in a
  walked module, with CP-516 planting each of the three. It leaves the syntax for each way to design.
  Reason: a boundary a reader can apply to one call lets a later session tell whether the walk should
  have caught it, where "every way" did not. A name built at run time is outside, because the text
  does not show which function it calls. It rules out a same-named function of another module,
  because the tracker's own `main` is also called `main`, and a walk failing on it would fail a
  correct test.
- **Gap 4 — the walk fails when it finds no harness call (b):** CP-514's second half. Reason: a walk
  whose recognition of harness calls broke would otherwise pass on every tree. The tree holds 151
  harness-call lines, so the walk passes on it.
- **Gap 5 — the walk fails when it reads nothing (e):** NFDR § 9 says every layer-6 walk fails when
  the directory or file it reads holds nothing. The request does not say so, and the record requires
  it, so CP-514's first half states it.
- **Gap 6 — the new module names what it checks (e):** NFDR QC-11 requires every test module to
  name the requirements or acceptance criteria it checks, and the pointer test fails a module whose
  docstring names none. The request does not say so. CP-517 states it, with the identifiers QC-48
  traces to.
- **Gap 7 — the walk's failure names each call (b):** CP-511 has the failure name each call's module,
  by its path under the folder the walk reads, and line. Reason: a reader can then find the call that
  read the clock without running anything else, and the same words hold for the product's `tests/`
  and for a folder a CP-516 test makes. It is additive and reversible.
- **Gap 8 — the deadline's new value, 30 (b):** the request asks for a value above 4. The instance
  finding of 2026-11-21 measured the suite running about five times slower under the load that
  halted the seals (41 to 42 minutes against 8). Five times the old 4 seconds is 20, so 30 leaves
  room above that. At 30, the deadline test's bound (deadline + 10 + 5) is 45 seconds, under the
  60 seconds its stand-in sleeps, so the test still proves the run ends at its deadline (CP-519). The
  cost is time: each fresh-clone stand-in test that waits out the deadline takes up to 26 seconds
  longer on a quiet machine. It is reversible.
- **Gap 9 — the harness is not edited (b):** the request says the harness keeps its bar and its
  measurements and the by-hand run is unchanged. CP-521 states that as the harness file not being
  edited. Reason: nothing in the change needs the harness edited, and an unedited file is the plainest
  way to show the by-hand run unchanged.
- **Gap 10 — the walk itself reads no clock (b):** CP-518. Reason: the request says no test added
  asserts a speed. A walk that reads only files cannot, and that keeps the new test free of the load
  this change removes.
- **Gap 11 — which run of the timed run counts (e):** the request says `python3 tests/timed_run.py`
  still exits 0 and names no machine or step. CP-521 names the run at `development-implementation` on
  the owner's machine. Reason: NFDR QC-48's *verified by* and § 10's response-time row gate the
  measurement there, and its reading moves with the machine's load, so a rule that named no run
  would be met and broken by the same tree.

---

## Review fold

1. No test asserts a speed, for the suite and for every test the change adds — fixed: CP-523 added for the suite and for every test the change adds; CP-510's duration sentence moved into it; Out of Scope's lines on other tests and on a handed-in timer rewritten; Examples gain a CP-523 row
2. The walk's failure names a path under `tests/` for a module that is not there — fixed: CP-511 names the module's path relative to the folder the walk reads; the CP-511, CP-516 Examples row; Locked Answers gap 7
3. A timer handed in through a mapping the walk can read is still failed — fixed: CP-513 reads the key `"timer"` in a `**` dict display and a `*` display item in the timer's place as a timer; CP-516's planted cases; Examples rows for CP-513; Locked Answers gap 2
4. "Every way a module's text can name the harness" has no measure — fixed: CP-512 closes the domain at the walked modules' text, three ways of binding, and puts a function name built at run time outside it; CP-516 plants each way; Examples rows for CP-512; Out of Scope's run-time-name line; Locked Answers gap 3
5. The timed run's exit 0 names no machine and no step — fixed: CP-521 names the run at `development-implementation` on the owner's machine as the one that counts; the CP-521 Examples row; Locked Answers gap 11
