# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

**Change:** `tracker18 · tobiishi · 2026-11-21_browser-harness`, workflow mode, full lane.
**Reviewer:** Senior Engineer, `development-code-integrity`.
**Commits of this review:** `code-integrity: 2026-11-21_browser-harness — red` (`ec81f4b5`), then
the green commit this report rides with. Step 0 made no placement commit.

---

## The verdict, in short

The harness does what its intent says, with one code defect fixed and three of its layer-6 walks
made to hold what they claim. The code defect: the end-to-end composition root imported Selenium
itself, where the plan has the Selenium adapter be the only module that does. The walk defects
were three checks that passed over code that broke their rule. The QC-76 walk could not see the
harness's own Safari start, so dropping Safari's driver path would have passed it. The QC-88 walk
let through a `unix://` address written as an f-string. The QC-82 walk let a skip through on the
words its condition held, so a skip of every leg but Safari on a Mac passed. Each walk is now red
on that form and green on the committed tree.

The whole card's command, through the gate tool, ran to one failing case:
`test_the_first_page_opens[safari]`. It belongs to the developer's deferral of task 10, which is
real (§ The deferrals). Every other case passed: Ruff format, Ruff lint and mypy passed, and the
`pytest products/tracker18/tests/` run gave 3798 passed and 2 skipped. In the end-to-end run Chrome
and Firefox opened the first page and printed `Chrome release: 158.0.8127.36` and
`Firefox release: 160.0.1`.

---

## The deferrals

The newest closing marker, `developer: 2026-11-21_browser-harness — implementation complete`
(`41dca142`), carries one line:

> Deferred: task 10 — the first page opens in Safari: the owner has not turned on Safari's remote automation, which is the owner's setting and not this run's to change — system/projects/tracker18/journey/tobiishi/2026-11-21_browser-harness/tl_instruction.md § Task 10

| Check | Result |
|---|---|
| 1. The task exists | Holds. `tl_instruction.md` has `### Task 10: The composition root and the smoke test`. |
| 2. No delivered task is deferred | Holds, by a call (Calls made, 2). Task 10 has a landing subject, `developer: task 10 composition root — green` (`75555a5f`). The task's contract is not delivered: its layer-5 behaviour `test_the_first_page_opens` errors in Safari, and that green commit's own body says the smoke test was not run. The marker names the unmet case and the command with what it returned. This run's gate reproduced the error against the current tree: `SafariDidNotStart`, carrying Safari's own "You must enable 'Allow remote automation' in the Developer section of Safari Settings". The marker does not name the landing commit by its subject. |
| 3. The case is in the tree | Holds. `tests/e2e/test_smoke.py::test_the_first_page_opens` is committed as written, collected for `safari` on this Mac, and is not skipped, deselected, weakened or marked expected to fail. |
| 4. The record exists | Holds. `system/projects/tracker18/journey/tobiishi/2026-11-21_browser-harness/tl_instruction.md` exists on the branch, with its `### Task 10` section. |

**Whose failing case is which.** Read off the gate run, not off the marker's `Failing:` line. The
one failing case is `products/tracker18/tests/e2e/test_smoke.py::test_the_first_page_opens[safari]`.
It is task 10's layer-5 behaviour (`#### Behaviours to verify`, `test_the_first_page_opens`, "once
per leg, in the real browsers"), in the file task 10 names. It belongs to the real deferral and is
not a finding. No other case failed. This review touched nothing inside task 10's deferred case.

---

## What was reviewed

The branch `2026-11-21_browser-harness` against `main` at `c3d12dea`. That covers every file under
`products/tracker18/tests/e2e/`: the nine harness modules, the end-to-end `conftest.py`, the child
entry point and the smoke test. It also covers the harness's own tests under `tests/unit/`,
`tests/integration/` and `tests/architecture/`, the walk reader added to `tests/conftest.py`, the two
docstring edits and the card's `Test command:` line.

## The intent it was checked against

- `tl_instruction.md`, all eighteen tasks: the primary intent, with each task's
  `#### Behaviours to verify` and its review-verified deliverables.
- `change_spec.md`, CP-716 to CP-747.
- `change_design.md`, §§ 2 to 5 and the Architect Review Notes.
- `change_text.md`, for the words of every message, checked verbatim against `tests/e2e/failures.py`.
  Each string matches.
- `docs/fdr.md` was not needed: the spec states every rule this review read against.

---

## The tests added or fixed

| Test | Added or fixed | Why |
|---|---|---|
| `tests/unit/test_e2e_legs.py::test_a_container_leg_starts_in_its_steps_order_and_closes_in_the_reverse` | Added, green | Task 9 gives `drive_in_container`'s steps "in order", nine of them, closing with the session and then the container and the way across. No test held the order. The test records every step through the checked mocks and asserts the whole sequence. |
| `tests/architecture/test_e2e_no_fetch.py::test_the_harness_with_its_safari_driver_path_dropped_fails` | Added, red then green | CP-736: the QC-76 walk fails "when the module that creates the Safari driver hands it no driver path". The test copies the harness's own `drivers.py`, with `service=…` dropped from its Safari start, and its own `conftest.py`. The walk passed that copy. |
| `tests/architecture/test_e2e_no_fetch.py::test_the_harness_with_its_safari_driver_path_dropped_fails_the_driver_manager_check` | Added, red then green | CP-747 and design § 4 J: the driver-manager check holds "`Safari` only with the path". Same copy, same gap. |
| `tests/architecture/test_e2e_runtime_socket.py::test_each_of_these_planted_forms_fails[unix-address-as-an-f-string]` | Added, red then green | CP-734 fails "`unix://` followed by anything". The plan reads an f-string head as a literal ("A literal is a literal wherever it sits"). `f"unix://{path}"` passed the walk, because its constant head is exactly the prefix. |
| `tests/architecture/test_e2e_no_skip.py::test_a_planted_skip_that_is_not_safari_off_macos_fails`, two cases | Added, red then green | CP-735 lets through a skip only "where it is keyed to Safari's leg on a machine that does not run macOS". The walk read the condition's words, so `LEG != "Safari" and sys.platform == "darwin"`, which skips Chrome and Firefox on a Mac, passed. So did `LEG == "Safari" or sys.platform != "darwin"`, which skips every leg off a Mac. |
| `tests/integration/test_e2e_without_runtime.py::test_chrome_and_firefox_each_fail_naming_docker_host_when_nothing_listens` | Fixed, green | CP-740 and task 10: "the Chrome and Firefox legs each end in an error whose message names `DOCKER_HOST` and that path". The test counted the message over the whole output, which proves two occurrences, not one for each leg. A run that printed one leg's message twice and failed the other leg for another reason would pass it. It also asserted the rest of the sentence, which the plan forbids. It now reads each leg's own setup-error report and asserts `DOCKER_HOST` and the path in each. |

Every other behaviour the plan names already had a test that matched the intent, and those were left
as they stand. Task 8's, task 17's and task 18's review-verified deliverables were checked by reading
the diff. Each holds but one: `tests/e2e/drivers.py` is the only module under `tests/` that imports
`selenium`. That one is the finding below.

---

## The finding

1. **Code: Selenium was imported by the composition root as well as by the adapter.**
   `tests/e2e/conftest.py` imported `Remote`, `Safari` and `Service` from `selenium`. Task 8's
   deliverable is "`tests/e2e/drivers.py` imports `selenium`, and no other file under `tests/` does".
   The design's QC-74 review rests its verdict on "Selenium is imported by `drivers.py` alone", so
   that replacing Selenium touches that module alone. Fixed: `drivers.py` imports the three
   constructors and lists them in its `__all__`, and the composition root takes them from it and
   still hands them to `Drivers` itself. Task 10's "builds `Drivers` (with Selenium's `Remote`,
   `Safari` and Safari `Service`)" still holds. The plan's own grep now lists `drivers.py` lines only.
2. **Walk: the QC-76 walk and the driver-manager check could not see the harness's Safari start.**
   They read a call spelled `Safari(…)`, but the harness hands the constructor in and calls it as
   `self._safari(…)`. So the committed tree passed without the rule being read, and a `drivers.py`
   with its path dropped passed too. Fixed in `tests/architecture/test_e2e_no_fetch.py`: the walk
   now finds every name the constructor is called under across the harness. That is `Safari`, each
   keyword a call hands `Safari` under (`safari=Safari`), and each attribute that keyword's value is
   kept in (`self._safari`). The port's own method, `drivers.safari()`, is not one of them.
3. **Walk: the QC-88 walk let through a `unix://` address assembled in an f-string.** Fixed in
   `tests/architecture/test_e2e_runtime_socket.py`: an f-string whose head is exactly `unix://` and
   which fills in more after it is a finding. The prefix constant `UNIX_PREFIX` and the
   `f"{UNIX_PREFIX}/"` test in `runtime.py` still pass.
4. **Walk: the QC-82 walk let a skip through on its words.** Fixed in
   `tests/architecture/test_e2e_no_skip.py`: the condition is now read as a condition. It must be a
   conjunction, with one part that holds for Safari's leg (an `==`, `is` or `in` comparison naming
   Safari, or a name naming it) and one part that holds off macOS (a `!=`, `is not` or `not in`
   comparison, or a `not`, over the platform). The plan's planted Safari-off-macOS skip still passes.

No misplacement was found (§ Placement).

---

## Calls made

1. **The driver's host port is the port it listens on, not one the runtime picks.**
   - *The question:* the plan and design have the create request bind `HostPort` empty, so the
     runtime picks. Task 7's listed test asserts "an empty host port". The developer published the
     port at the driver's own number and changed that test's assertion in a red commit and a green
     one. The reason given: geckodriver 0.37.1 answers "Invalid Host header" to a request whose Host
     port is not its own, and the real run confirmed it.
   - *Readings weighed:* hold the plan's means and fail the Firefox leg; or hold the spec's end,
     CP-716 and CP-730 (Firefox opens the first page), and accept the means that reaches it.
   - *Taken:* the second. The empty host port is a means the plan chose, and the spec's rule is the
     end. This run's gate shows the Firefox leg passing with the change.
   - *Whose:* the Tech Lead's plan (task 7) and the Architect's design (§ 4, Sub-job C).
   - *If ruled the other way:* the Firefox leg fails at session start until another way past
     geckodriver's Host check is designed. The cost of the call as taken is a fixed loopback port on
     the host, 4444 for Firefox and 9515 for Chrome. Two end-to-end runs at once on one machine
     collide, and the second fails at its container's start with the runtime's message. It is not
     skipped.
2. **Check 2 on task 10's deferral holds, though the marker does not name the landing commit.**
   - *The question:* `development-implementation` § *A landing commit* asks a marker that defers a
     task with a landing subject to identify that commit, the unmet requirement and the falsifying
     proof. The marker gives the second and the third, and names task 10. Task 10 has exactly one
     landing subject, `developer: task 10 composition root — green`. The marker does not quote it.
   - *Readings weighed:* the missing subject makes the deferral unreal, so `Integrity: stopped`; or
     the deferral is identified by its task, whose one landing commit the reader finds by its
     subject, and the evidence is what the check exists to read.
   - *Taken:* the second. The check guards against a deferral that hides delivered work. This one
     hides none: the case fails against the current tree for the reason given, and that green
     commit's own body says the smoke test was not run.
   - *Whose:* the Developer's marker. The PM re-runs the four checks at the seal.
   - *If ruled the other way:* the verdict becomes `Integrity: stopped`, and the developer re-closes
     with a marker that names `75555a5f`. Nothing in the code changes.
3. **Selenium's constructors pass through the adapter to the composition root.**
   - *The question:* task 8 has `drivers.py` alone import `selenium`, and task 10 has the
     composition root build `Drivers` with Selenium's constructors. As written, the code met task 10
     by breaking task 8.
   - *Taken:* both hold if the adapter names the constructors and the root hands them back in. That
     is the smaller fix, and it keeps the design's QC-74 review true as written. The root still
     builds every concrete collaborator, and the adapter builds no Selenium object.
   - *Whose:* the Tech Lead's plan, tasks 8 and 10.
   - *If ruled the other way:* `conftest.py` imports `selenium` again, and the design's QC-74 review
     ("Selenium is imported by `drivers.py` alone") needs its wording changed by the Architect.
4. **The QC-76 walk follows the injected Safari constructor, rather than a layer-1 test of
   `Drivers` holding the driver path.**
   - *The question:* design § 5, row H, puts "its creation of the Safari driver with a path" at
     layer 6. Design § 4 J's form, "a `Safari(…)` call", never appears in a harness that injects the
     constructor, so the rule was held by nothing.
   - *Readings weighed:* add a layer-1 test of `Drivers.safari` with checked mocks of the
     constructors, which task 8's TL note rules out; or make the walk read the injected call.
   - *Taken:* the walk. That keeps the design's own placement and the plan's "no layer-1 test of
     `Drivers`" both true.
   - *Whose:* the Architect's design, § 4 J and § 5 row H.
   - *If ruled the other way:* a unit test of `Drivers.safari` replaces the walk's widening. Then
     the walk's committed-tree case again reads nothing for Safari.
5. **What the QC-82 walk lets through is read from the condition's structure.**
   - *The question:* CP-735's allowed form is a skip "keyed to Safari's leg on a machine that does
     not run macOS". The plan says "whose condition names Safari and a check that the platform is
     not macOS".
   - *Taken:* a conjunction of a part true for Safari and a part true off macOS. It is the narrowest
     reading under which the skip can remove only Safari, and only off macOS.
   - *Whose:* the Architect's design, § 4 J. QA owns layer 6.
   - *If ruled the other way:* a broader reading lets through the two planted skips that now fail.
6. **CP-738's "the same eight values give what `images/build.sh` gives them".**
   - *Taken:* this states the expected verdicts, which the spec measured against `images/build.sh` in
     its Verified Claims. It does not ask the layer-1 test to run that script. The test holds the
     eight values to those verdicts.
   - *Whose:* the Tech Lead's plan, task 5.
   - *If ruled the other way:* a layer-2 test runs `images/build.sh` with a stand-in `curl` beside
     `socket_path`, so the two cannot drift.
7. **Firefox's "five proxy preferences" are the four the approach lists.**
   - *The question:* task 8's deliverable says five, and its approach names four:
     `network.proxy.type`, `network.proxy.http`, `network.proxy.http_port` and
     `network.proxy.allow_hijacking_localhost`.
   - *Taken:* four, the ones the approach names, which the code sets. The Firefox leg opens the page
     through the proxy in this run's gate.
   - *Whose:* the Tech Lead's plan, task 8.
   - *If ruled the other way:* the plan names the fifth, and the adapter sets it.

---

## Placement

**No owning part.** `docs/SDD.md` § 3's parts table has six parts, and none owns test code. The
root unit's frame places `tests/` without giving it a part. Every piece of logic this change added
lies under `products/tracker18/tests/` and was walked, with no owning part for any of it. That
covers the nine harness modules, the composition root, the walk reader in `tests/conftest.py`, the
four walks and the harness's own tests. The plan and the design place them by NFDR § 9's layer-5
and layer-6 rows, and that is where they are. Nothing was moved, and no placement commit was made.

---

## The language resolution

- **Python**: declared in `project.md` `Languages:`, so chain step 1 answered. Read: the packet
  router `languages/python/README.md`, and each of its seven concerns. Those are `toolchain.md`,
  `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`, `environment.md`, and
  `testing_python.md` for testing. Beside them: `arch_defaults.md`, `arch_defaults_python.md` and
  `testing_doctrine.md`. Held against them:
  - collaborators handed in, built only at the composition root: holds;
  - keyword-only collaborators with no default: holds;
  - checked mocks handed through the seam, no monkeypatching of the module under test: holds. The
    `monkeypatch.setenv` in `test_e2e_without_runtime.py` sets the environment a child process
    inherits, which `testing_python.md` exempts;
  - no unit test touches a real resource: holds;
  - failures derive from `errors.py`'s one base: holds;
  - the narrowest catch, and best-effort catches named in their docstrings: holds;
  - `raise … from` the caught error: holds;
  - lines within 100 columns, Ruff format and Ruff lint pass: holds.

  `__version__` is not carried by the test-tree modules, as the plan and design state. That is a
  departure from `conventions.md`'s "every non-test module" only if a harness module counts as a
  non-test module. The design reads it as test-tree code, like `tests/fakes.py`, and this review
  takes that reading.
- **JavaScript**: declared, chain step 1. The router `languages/javascript/README.md` was resolved.
  No JavaScript file is in the change, so its concern files bore on nothing reviewed.
- **Shell**: declared, chain step 1. The router `languages/shell/README.md` was resolved. No shell
  file is in the change, so its concern files bore on nothing reviewed.

---

## The test evidence

- The whole card's `Test command:`, run once through the gate tool with gate `code-integrity`, after
  the fix. It exited 1. Ruff format reported 273 files already formatted, Ruff lint reported all
  checks passed, mypy passed, and `pytest products/tracker18/tests/` gave 3798 passed and 2 skipped.
  The end-to-end run gave 2 passed and 1 error: `test_the_first_page_opens[safari]`, task 10's
  deferred case. Its output held `Chrome release: 158.0.8127.36` and `Firefox release: 160.0.1`. It
  held no Safari line, because Safari's session did not start (CP-729). The run's `Environment:`
  line is the one under the verdict.
- Before the red commit, the five new or changed test files ran against the developer's code. The
  five intent-derived cases named under § The tests added or fixed failed, each because the walk
  found nothing. The order test and the tightened no-runtime test passed.
- After the fix, `tests/architecture/`, `tests/unit/test_e2e_legs.py`,
  `tests/unit/test_e2e_containers.py`, `tests/integration/test_e2e_without_runtime.py` and
  `tests/integration/test_e2e_collection.py` ran: 362 passed. `import tests.e2e.drivers,
  tests.e2e.conftest` exited 0.
- These targeted runs were the reviewer's own, in the change worktree. They are not the verdict: the
  verdict rests on the gate run above.
