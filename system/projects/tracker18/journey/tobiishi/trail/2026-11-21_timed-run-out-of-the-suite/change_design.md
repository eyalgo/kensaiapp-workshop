# Change Design — the timed run out of the suite

**Date:** 2026-11-21
**Category:** nfdr
**Behaviour:** changing
**Publishes text:** no
<!-- The change edits and adds test modules only. A failing walk names a file and a line to the developer who runs the suite; no page, message or label of the tracker changes. -->
**Language resolution:** Python — step 1, `project.md` `Languages:` — `python/README.md` opened, its six concern files and `testing_python.md` read; JavaScript — step 1, `project.md` `Languages:` — `javascript/README.md` opened, and the change writes no JavaScript; Shell — step 1, `project.md` `Languages:` — `shell/README.md` opened, and the change writes no shell

Every path below is relative to the product root, `products/tracker18`, unless it says otherwise.
"The harness" is `tests/timed_run.py`. Rule numbers (`CP-…`) are `change_spec.md`'s.

---

## 1. Change Summary

The suite stops measuring the tracker's speed. Three test files change, and no part of the tracker
does. In `tests/integration/test_timed_run.py` the four tests that call the harness's `main` with no
timer get the file's existing whole-run readings timer, and nothing else in the file changes. A new
layer-6 module, `tests/architecture/test_harness_timers.py`, walks every Python module under `tests/`
except the harness and fails on each harness call that hands in no timer (NFDR QC-48's *verified
by*). It also holds the planted-folder tests that show the walk failing. In
`tests/integration/test_fresh_clone.py`, `STAND_IN_DEADLINE_SECONDS` rises from 4 to 30 (NFDR RN-28),
and one stand-in test is added for the spec's 10-second example. The harness, the card's
`Test command:` and every other wait bound stay as they are.

---

## 2. Blast Radius

No part in `docs/SDD.md` § 3's parts table owns test code: `tests/` sits in the root unit's frame
beside the six parts (SDD § 3, *The units*; NFDR QC-1), so the change has no placement to make by the
table (Architect Review Notes, kind (e)). Every module of `docs/nfdr.md` § 1.2's module set is
unchanged, so no public surface changes and no importing module is affected. The rows below are the
three test files the change touches.

| Module | Status | What changes |
|---|---|---|
| `domain/` | Unchanged | — |
| `application/` | Unchanged | — |
| `persistence/` | Unchanged | — |
| `web/` (with `web/surface/`) | Unchanged | — |
| `main.py`, `errors.py` | Unchanged | — |
| `tests/timed_run.py` (the harness) | Unchanged | — (CP-521: byte for byte the base's) |
| `tests/integration/test_timed_run.py` | Modified | The calls at lines 90, 221, 502 and 803 each gain the file's `_run_readings()` as their second argument (CP-509). No assertion and no other test changes (CP-510). |
| `tests/architecture/test_harness_timers.py` | New | The layer-6 walk of NFDR QC-48: reads the harness's own function set and signatures, reads every module under the folder it is handed, and returns one finding per harness call that hands in no timer, plus a finding when it reads no module or finds no harness call (CP-511 to CP-514, CP-518). Holds the real-tree pass (CP-515), the planted-folder tests (CP-516) and a docstring naming SRS NFR-1, AC-15 and NFDR QC-48 (CP-517). |
| `tests/integration/test_fresh_clone.py` | Modified | `STAND_IN_DEADLINE_SECONDS = 30` (CP-519). One new stand-in test: a first line printed 10 seconds after the start is not failed for want of a first line. Every other constant and bound stays (CP-520). |
| `tests/conftest.py`, `tests/fakes.py`, every other module under `tests/` | Unchanged | — (read by the walk, never edited) |

No transitive blast radius: nothing imports a test module, and the new module imports no module of
the tracker.

---

## 3. Sub-jobs

No module of § 1.2 is touched, so one-sub-job-per-module gives nothing to cut by. The cut is one
sub-job per test file, because the three files change for separate reasons and one ordering edge
runs between two of them (Architect Review Notes, kind (d)).

### Sub-job A — `tests/integration/test_timed_run.py`
**Scope:** in each of `test_timed_run_exercises_and_reports_task_volume`,
`test_timed_run_reports_edit_and_landing_at_exact_volume`,
`test_timed_run_reports_label_add_and_remove_at_volume` and
`test_timed_run_reports_name_save_and_landing_at_exact_volume`, the call
`status = harness.main(tmp_path)` becomes `status = harness.main(tmp_path, _run_readings())`.
Nothing else in the file changes: no assertion, no helper, no other test (CP-510).
**Exposes:** a tree on which no module under `tests/` calls the harness without a timer, which is
what Sub-job B's real-tree test asserts.
**Depends on:** none.

### Sub-job B — `tests/architecture/test_harness_timers.py` (new)
**Scope:** the walk and its tests. The walk's rules:

1. **What it reads.** Every `*.py` file under the folder it is handed, at any depth, by `rglob`,
   except the file that is the harness it is handed (compared by resolved path). On the product's
   tree the folder is `tests/` and the harness is `tests/timed_run.py`. A planted folder holds no
   harness, so nothing in it is skipped. Each module is parsed with `ast`; nothing is imported or run.
2. **The harness's function set.** Read from the harness file's own syntax tree: every top-level
   `def` named `main` or beginning `measure_` or `timed_`. For each, from its signature: the
   positional index of a parameter named `timer` among its positional parameters
   (positional-only, then positional-or-keyword), or none when `timer` is keyword-only. A function
   the harness gains later is in the set without the walk being edited (CP-512, last sentence). The
   harness's import name is its folder's name and its stem, `tests.timed_run`.
3. **Names bound to the harness (CP-512's three ways).** Within each walked module, by name, with
   no flow order, until no new name is bound:
   - **Import.** `import tests.timed_run as X` binds `X` to the module. A plain
     `import tests.timed_run` makes `tests.timed_run.<f>(…)` a harness call. `from tests import
     timed_run [as X]` binds the module. `from tests.timed_run import <f> [as X]` binds `X`, or `<f>`,
     to function `<f>`, and `from tests.timed_run import *` binds every function of the set under its
     own name. A relative import is resolved by reading the walked folder as the package named
     `tests`, so `from ..timed_run import main` in `<folder>/integration/x.py` is an import of the
     harness. A call of `importlib.import_module` with the constant string `"tests.timed_run"`
     binds the target it is assigned to, or the fixture that returns it. The call may be spelled
     `importlib.import_module`, with `importlib` under any name an `import` gives it, or as
     `import_module` under any name a `from importlib import` gives it. That call is the way the
     tree binds its one harness name today, in the `harness` fixture of
     `tests/integration/test_timed_run.py`.
   - **Assignment.** `Y = <e>` or `Y: <type> = <e>`, where `<e>` is a bound name, `<module
     name>.<f>` for `<f>` in the set, or the `import_module` call above.
   - **Fixture.** A function decorated `@pytest.fixture` or `@pytest.fixture(…)`, or by `fixture`
     imported from `pytest` under any name, whose `return` or `yield` value is a bound expression,
     read with the fixture's own parameters and locals in scope. Its fixture name is the function's
     name, or the constant `name=` its decorator gives. A parameter of that name, on any function,
     binds that name inside that function. The fixture is visible where pytest makes it visible: in
     its own module, and for one defined in a `conftest.py`, in every module in that file's folder
     and below. Fixtures may chain, so the fixpoint runs across modules.
4. **Harness calls.** A call whose function is `<module name>.<f>`, `getattr(<module name>,
   "<f>")` with `<f>` a constant string, or a name bound to function `<f>`, for `<f>` in the set.
   A name built at run time, such as an f-string handed to `getattr`, is outside the domain. So is
   a same-named function of another module, the tracker's own `main.main()` among them (CP-512).
5. **A timer handed in (CP-513).** A harness call hands one in when any of these holds:
   - a keyword argument named `timer`;
   - a `**` argument that is a dict display with the constant key `"timer"`;
   - an argument whose place is the function's `timer` index. Places count from the first
     argument. Each item of a `*` list or tuple display takes one place, and an item that is itself
     a `*` of a display is counted the same way. Once a `*` argument or item that is not a display
     stands, no later argument has a known place.
   A `*` or `**` argument that is not a display shows no timer. Nothing about what the timer is
   is judged.
6. **The verdict.** A list of finding lines, empty when the walk passes. There is one line per
   harness call with no timer, `<path under the folder, POSIX form>:<line>: <f> called with no
   timer` (CP-511), in path then line order. When the walk reads no module, it returns one line
   saying so. When it reads modules but finds no harness call, it returns one line saying so
   (CP-514).

**Exposes:** `timerless_harness_calls(folder: Path, harness: Path) -> list[str]`, module-level, the
one entry every test in the module calls. On the product's tree it is called with `tests/` and
`tests/timed_run.py`. A CP-516 test calls it with a folder under its own `tmp_path` and the
product's real harness, or with a planted harness for the "gains a function" test. The walk reads
only the two paths it is handed and the files under the first. It reaches nothing else, and nothing
is hidden behind a default.
**Depends on:** Sub-job A, because the real-tree test (CP-515) passes only once the four calls hand
in a timer. The planted-folder tests do not depend on A.

### Sub-job C — `tests/integration/test_fresh_clone.py`
**Scope:** line 456, `STAND_IN_DEADLINE_SECONDS = 30`. Every reader of the constant reads the new
value, line 545's assertion included in its unchanged form, so it now bounds the run at 45 seconds
(CP-519). One new test is placed beside `test_a_run_that_prints_nothing_fails_at_its_deadline`. It
runs `_stand_in_run` with a stand-in that sleeps 10 seconds, prints its first line, then sleeps 60.
It asserts that no finding says "printed no first line", that a finding names the page (the
stand-in serves none), and that nothing of the run is left. `STOP_BOUND_SECONDS`,
`PAGE_RETRY_SECONDS`, `REQUEST_TIMEOUT_SECONDS`, `README_DEADLINE_SECONDS`, the `timeout=2` at line 119
and the `deadline_seconds = 0.5` at line 637 are untouched (CP-520).
**Exposes:** nothing another sub-job uses.
**Depends on:** none.

**Build sequence:**
```
Parallel start: Sub-job A, Sub-job C, and Sub-job B's planted-folder tests
After A: Sub-job B's real-tree test (CP-515)
```
No atomic-landing edge: the tree is green after A alone, after C alone, and after B's
planted-folder tests alone.

---

## 4. Code Strategy

| Sub-job / change | Hint |
|---|---|
| A — four calls gain a timer | `_run_readings()` is the timer to hand in. It holds exactly the readings one full passing run takes, each under the bar. `Ticks` raises `StopIteration` when it runs out, so a timer with fewer readings breaks the run for a reason that is not the test's. The spec's constructed tree used this timer and passed (Verified Claims). The helper is defined below the four tests, which is fine, because the name is read when the test runs. |
| B — reading the harness's function set | Read the harness with `ast`, never by importing it. Importing would run the harness module's top level and is not needed for a signature. The `timer` index is its position in `posonlyargs + args`. A `timer` in `kwonlyargs` has no positional place. |
| B — the binding fixpoint | Keep a per-module map from name to what it binds to, either the module or one function. Grow it from imports, then assignments, then fixtures, and repeat over all walked modules until one pass adds nothing, because a fixture in a `conftest.py` can feed a module read earlier. Fixture parameters bind per function: collect them from the function's `args`, `posonlyargs` and `kwonlyargs`, and look a call's names up in its enclosing function's parameter bindings before the module's own. The walk is name-based and ignores flow order, so a name bound to the harness anywhere in a module stays bound everywhere in it (Architect Review Notes). |
| B — counting places through `*` displays | Walk `call.args` in order with a running place counter. A `Starred` whose value is an `ast.List` or `ast.Tuple` adds its items one by one, and a nested `Starred` display is handled the same way, recursively. Any other `Starred` stops the counter. The counter runs only to the first unknown place. `call.keywords` with `arg is None` are the `**` arguments: only an `ast.Dict` whose keys include `ast.Constant("timer")` counts. |
| B — the module is itself swept by the pointer test | `tests/architecture/test_trace.py` reads every docstring and comment of the new module. In them, no `CP-` number and no bare `T`/`P` plus digit token may appear. Every path written must resolve from the product root, so write `tests/timed_run.py` and `tests/conftest.py`, never `timed_run.py`, `conftest.py` or a planted file's name. The planted modules' text lives in string literals, which the sweep does not read. A planted text must not be a function's first statement, because the sweep would read it as a docstring. |
| C — constant and the 10-second stand-in | None |

---

## 5. Test Additions

All three sub-jobs' tests are pytest under `pytest tests/`. Every new test is layer 6, except
Sub-job C's, which is layer 2, the fresh-clone file's own layer (NFDR § 9). No new test reads a
clock, compares a duration with a bar, or starts a process (CP-518, CP-523), except C's stand-in
test, which starts the stand-in the way every test in its file does.

| Sub-job | Test file | Layer | Fakes handed in | What to add / modify |
|---|---|---|---|---|
| A | `tests/integration/test_timed_run.py` | 3 — Application (its own layer, unchanged) | the timer, `_run_readings()`, handed to `main` | Modify the four calls only (CP-509). Every assertion in the four stays word for word (CP-510; Example: the label test still asserts both fixtures, both length lines, and no `over` or `refused`). After the change, `grep -n 'harness\.main(tmp_path)' tests/integration/test_timed_run.py` prints nothing and exits 1 (Example, CP-509). The command is run at implementation, and the walk's real-tree test below holds the same property in the suite. |
| B | `tests/architecture/test_harness_timers.py` | 6 — Architecture | none: the walk is handed the product's `tests/` or a folder under the test's own `tmp_path`, with a harness path | **Real tree:** `timerless_harness_calls(tests/, tests/timed_run.py) == []` (CP-515; Examples: `pytest tests/architecture/` passes; the line-5968 form `harness.main(tmp_path, timer, **handed_in)` passes; CP-523's walk half). The empty list also shows the walk found harness calls on the tree, since finding none is itself a finding (CP-514). So the `harness` fixture's `importlib.import_module` binding is read. |
| B | same | 6 | none (planted folder under `tmp_path`) | **Fails, naming path and line:** `test_planted.py` with `harness.main(tmp_path)` at line 2 gives a finding naming `test_planted.py` and line 2. A module in a subfolder is named by its path under the planted folder, `sub/test_planted.py`. A `measure_` call with no timer fails, and so does a `timed_` call, `harness.timed_creates(site=s, to_time=[])` (CP-516 first bullet; Examples). |
| B | same | 6 | none | **Passes on each timer form:** `harness.main(tmp_path, ticks)`; `harness.measure_task_edit(site, data, ticks)`; `harness.measure_comment_add(site=s, saved_data=d, timer=ticks)`; `harness.main(tmp_path, **{"timer": ticks})`; `harness.main(tmp_path, *[ticks])`; `harness.main(tmp_path, ticks, **handed_in)`. The folder gives no finding (CP-513, CP-516 second bullet; Examples). |
| B | same | 6 | none | **No timer through unpacking or place:** each of these fails. `harness.main(tmp_path, **handed_in)` (CP-516 third bullet; Example). `harness.main(*args, ticks)`: a non-display `*` makes later places unknown. `harness.main(tmp_path, *[])`: the display is empty. `harness.measure_comment_add(s, d, ticks)`: a keyword-only timer has no place. Each case comes from CP-513's place rule, a rule-implied edge. |
| B | same | 6 | none | **Each binding way fails a timerless call:** `import tests.timed_run as h` then `h.main(tmp_path)`. `from tests.timed_run import measure_task_volume` then `measure_task_volume(site, saved_data)`. A fixture returning the harness module, defined in the planted folder, taken as `runner`, then `runner.measure_task_volume(site, saved_data)` (CP-516 fourth bullet; Examples). The fixture is written as the tree writes it, `importlib.import_module("tests.timed_run")`. Added for the design's syntax choices: the assignment way, `run = h.main` then `run(tmp_path)`. A renamed function import, `from tests.timed_run import main as go` then `go(tmp_path)`. A relative import, `from ..timed_run import main` in a subfolder module. A `conftest.py` fixture used by a module in a subfolder. `getattr(h, "main")(tmp_path)`. Each fails. |
| B | same | 6 | none | **Outside the domain passes:** `getattr(harness, f"measure_label_{action}")(site, saved_data)` beside a timer-handing call passes (Example, Out of Scope). `main.main()` of the tracker, through `import main`, beside `harness.main(tmp_path, ticks)`, passes (CP-516 fifth bullet; Example). A parameter named like a fixture defined in another, non-`conftest.py` module is not bound, so `harness.main()` through it passes (the visibility rule). |
| B | same | 6 | none | **Empty cases fail (CP-514):** an empty folder gives the "read no module" finding. A folder whose modules hold no harness call gives the "no harness call" finding (CP-516 sixth bullet; Examples). |
| B | same | 6 | a planted harness file under `tmp_path`, handed in as the harness path | **The set is the harness's own:** a planted harness defining `measure_new_action(*, site, saved_data, timer)`, and a module calling `h.measure_new_action(site=s, saved_data=d)`, fails. No edit of the walk is needed (CP-512, last sentence). |
| B | same | 6 | none | **The walk reads files only (CP-518; Example):** the new module's own import list names none of `time`, `datetime`, `subprocess`, `multiprocessing`, `threading`, `socket` or `tests.timed_run`, read from its own syntax tree. |
| B | `tests/architecture/test_trace.py` (unchanged) | 6 | — | Covered by `test_every_test_module_names_a_requirement_or_acceptance_criterion` and `test_every_docstring_and_comment_of_the_real_tree_passes_the_sweep`, which read the new module's docstring for SRS NFR-1, AC-15 and NFDR QC-48 (CP-517; Example). No addition. |
| C | `tests/integration/test_fresh_clone.py` | 2 — Integration | none (a stand-in tracker in the test's own `tmp_path`, as the file's other stand-in tests) | **New:** the 10-second stand-in passes the first-line check, and the run fails on the page and leaves nothing behind (CP-519; Example "a stand-in that prints its first line 10 seconds after it starts"). **Unchanged, now at 30:** `test_a_run_that_prints_nothing_fails_at_its_deadline` still finds "printed no first line" and ends under 45 seconds (CP-519; Example). |

**Covered without a new test:**
- **CP-509 and CP-510 on a loaded machine (Example, load average 100).** The four tests take every
  reading from the test's own `_run_readings()`, so no reading comes from the machine's clock and
  load cannot reach the verdict. The B real-tree test keeps a clock-reading call from coming back. No
  load test is added, because it would read the machine it runs on.
- **CP-520 (Example: the four constants).** Sub-job C's diff touches line 456 and adds one test.
  Tech Lead conformance reads the diff for any other bound, in this file and every other module.
- **CP-521 (Example: the by-hand run).** `git diff` on the branch shows no change to
  `tests/timed_run.py`. `python3 tests/timed_run.py` from the product root exits 0 at
  `development-implementation` on the owner's machine.
- **CP-522 (Example: the card).** `project.md` is not in the diff, and the card's `Test command:`
  exits 0 at the suite gate.
- **CP-523 (Example).** The walk half is B's real-tree test. The review half is recorded under
  Architect Review Notes.

**What the change stops proving:** nothing is retired. The four tests keep every assertion, and the
one clause they no longer prove is that the real measurement comes in under 1 second on the machine
running the suite. That clause moves out of the suite on purpose, to `python3 tests/timed_run.py` at
`development-implementation` on the owner's machine (NFDR QC-48; § 10's response-time row).
Raising the constant retires no assertion: line 545 keeps its form and still proves that the run
ends at its deadline, not at the stand-in's 60-second end.

---

## Testing the change from outside the code

None — the recorded way in is `browser` (`docs/nfdr.md` § 9, `Behave way in:`), and no behaviour this
change adds, changes or keeps is shown in a page the tracker serves. Each lives in the suite's own
source, in a constant of a test module or in the by-hand timed run, as QA's no-reach record for this
change sets out. This design picks no other way in.

---

## Records this change makes false

- `docs/nfdr.md` § 5, QC-48, *verified by* — "The walk is written with the change that takes the
  measurement out of `tests/integration/test_timed_run.py`, whose four tests at lines 90, 221, 502
  and 803 run it today." goes false when this change lands: the walk exists and those four tests
  hand in a timer. → It should say that the walk is `tests/architecture/test_harness_timers.py` and
  that no test the suite runs calls the harness with no timer. The same clause's "because each
  defaults to `time.perf_counter`" was false before this change. Five of the harness's eighteen such
  functions default `timer` (`main`, `measure_task_volume`, `measure_task_edit`,
  `measure_label_add`, `measure_label_remove`), and the other thirteen take it as a keyword with no
  default (spec, Verified Claims and Locked Answers gap 1). This change does not make that sentence
  false. It is listed here so the correction travels with the one above, to the NFDR's own seat
  (spec, Out of Scope, last bullet). → "because five of them default it to `time.perf_counter` and
  the rest require it".

Read for this section: `docs/adr/` (ADR-0001 to ADR-0008 and its README), `docs/nfdr.md` §§ 1, 5, 9
and 10 and the RN-28 note, `docs/SDD.md` § 3, and `docs/fdr.md` by search for the timed run and the
suite. Nothing else in them goes false. The Review Notes that name the 4-second deadline, RN-28 and
the version line among them, are dated history and stay as written.

---

## Architect Review Notes

- **QC-48's review at `development-design` (NFDR § 10, closing paragraph; spec CP-523) — passes.**
  This change adds or changes the four Sub-job A tests, the walk module's tests and one fresh-clone
  stand-in test. I read each for a duration compared with a bar. The four compare none: their
  readings come from `_run_readings()`, and `"over" not in report` now checks the harness's verdict
  on those readings, not the machine's speed. The walk module reads no clock (a test of its own
  holds that). The new stand-in test asserts which findings a run gives, and no elapsed time. The
  one comparison the change touches, line 545, bounds how long a test waits for its run to end,
  which QC-48's last sentence puts outside the entry, and it keeps its form. No test this change
  adds or changes fails because an action of the tracker took longer than a bar.
- **QC-40's every-review moment (tracker17's QC-40, carried) — the packages pass, the browser holds
  under RN-20, the feed is down, and two readings are owed.**
  - **The packages.** `uv audit --locked`, from the product root at the branch's base, found "no
    known vulnerabilities and no adverse project statuses in 29 packages". `uv audit --locked
    --project .behave` found the same in 16 packages.
  - **The browser.** The browser build `.behave/` installs, Chromium 158.0.8127.18, is past
    Chrome's Critical sets under RN-20's dated exception, which holds until 2027-01-15. Today is
    2026-11-21.
  - **The feed.** The repository's Dependabot alerts endpoint refused with "Dependabot alerts are
    disabled for this repository", so the feed is down. I checked the dependency graph with the
    synchronous `dependency-graph/sbom` call, which the entry says never to use. It answered 404,
    which is not a reading. The graph-listing moment stays owed, as the entry provides, and no
    discrepancy is raised.
  - **Owed readings.** This run had no way to read Chrome's or Debian's security posts. So whether
    a Critical set newer than RN-20's two, or an advisory against `debian:trixie-20261104-slim`, has
    been published is not read here. No end-to-end run exists for QC-82's release line to be
    compared with. This change touches no dependency, pin, lock file or build definition.
- **The other reviews delegated to this stage are not triggered.** QC-1 (`images/`), QC-23,
  QC-27, QC-39, QC-46, QC-73, QC-74, QC-78/QC-87 and QC-80 each name a change that touches
  something this change does not touch: `images/`, `web/`, `web/surface/`, `.behave/`, a saved
  field, `motion.js`, `tests/e2e/`'s harness, a build definition, or the first test in `tests/e2e/`.
- **(e) No part owns the new logic.** The walk and the four timer edits are test code. SDD § 3's
  `Owns` column covers the tracker's six parts, and `tests/` is placed in the root unit's frame
  outside them. So the logic goes where NFDR § 9 and `testing_python.md` put a layer-6 test,
  `tests/architecture/test_<property>.py`.
- **(d) Sub-jobs cut by file, not by module.** No § 1.2 module is touched, so the skill's
  one-sub-job-per-module rule has nothing to cut by. The three test files change for separate
  reasons, with one ordering edge (A before B's real-tree test), so each file is its own sub-job.
- **(b) The walk's entry takes the folder and the harness as arguments.** The CP-516 tests must
  hand the walk a folder (CP-516). Handing the harness in too lets a test plant a harness that has
  gained a function, which proves CP-512's last sentence by construction. It also leaves the walk
  with no collaborator it reaches from its own body (`python/conventions.md` § *Constructs*).
- **(b) Which syntax each binding way reads (CP-512 leaves it to this stage).** The set is in
  Sub-job B, rule 3. `importlib.import_module("tests.timed_run")` counts as an import "with the
  module's name written out". It is the only way the tree binds the harness today, so a walk that
  read only `import` statements would find no harness call on the tree and fail it by CP-514.
  Renamed function imports count: CP-512 binds a function imported "under its own name or another",
  so the call is read through the name the import gives. Reading only the literal name `main` in
  the call would leave that clause with nothing to catch. `getattr` with a constant string counts,
  because the name is written in the call's text. Only a name built at run time is outside
  (Out of Scope). Relative imports are resolved with the walked folder read as `tests`. `yield`
  fixtures count with `return` ones, because both hand the test its value. Names bound by
  `functools.partial`, by tuple unpacking or by `__import__` are not among the three ways, and they
  stay outside the domain.
- **(b) Binding is by name, ignoring flow order, within a module; fixture visibility follows
  pytest.** A name bound to the harness anywhere in a module is read as bound everywhere in it.
  That errs toward failing a call, never toward letting one through. Fixture parameters are scoped
  to the function that takes them, and a fixture is visible in its own module and, from a
  `conftest.py`, in its folder and below, as pytest makes it. A module elsewhere that names a
  different fixture `harness` is then not read as the timed harness.
- **(b) A harness function with no `timer` parameter.** None exists today: all eighteen take
  `timer`. If the harness gains one under a covered name, every call of it fails the walk, because
  no call can hand in a timer. That is CP-511's words applied as written, and the change that adds
  such a function meets it there.
- **(a) CP-512's "every way passes CP-516's planted case for it" against CP-516's list.** CP-516
  plants two import forms and a fixture, and plants no case for the assignment way CP-512 names. §5
  adds the assignment case, so both lines hold. No line is set aside.
- **(b) Sub-job C adds one test for the spec's 10-second example.** CP-519's Examples row states
  that behaviour, and no existing test shows it, so §5 gives it a row (the Examples floor). The test
  costs about 30 seconds of waiting per suite run, the length of the new deadline, because the
  stand-in serves no page. It compares no duration with a bar.
- **(b) The four calls take `_run_readings()`.** The spec's "a timer of the test's own" leaves
  which one open. The file's whole-run timer is the one the spec's constructed tree used and passed
  (Verified Claims), and the one every other whole-run call in the file hands in.
