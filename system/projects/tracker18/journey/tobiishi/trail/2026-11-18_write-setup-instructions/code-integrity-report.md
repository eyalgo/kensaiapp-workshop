# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

**Change:** `tracker18 · tobiishi · 2026-11-18_write-setup-instructions`. tracker18's README gets its
setup instructions, and a new test proves them from a fresh clone.
**Reviewed by:** the Senior Engineer, `development-code-integrity`, 2026-11-18.
**Commits:** `fc8a6b290f0c6d63d0b7234f21c4be8b070af284` is the red commit: the tests, two of them
failing as the run left them. The green commit that carries this report follows it, with the two
fixes.

## The verdict, in brief

The README does what the spec asks. Its nine parts are in order, its words are `change_text.md`'s,
and its two kept sections are byte for byte the base's. The fresh-clone test passes and does what
CP-49 to CP-57 ask, with two exceptions, both in its runner:

- a run whose clone failed left its disposable directory behind, which CP-54 forbids;
- a page request that hung could hold the run up to two seconds past its deadline, which CP-53
  forbids.

Both are fixed on this branch, in test code. No product code changed. The full suite passes with
three new cases, and both Ruff commands exit 0.

## Deferrals

None. The closing marker (`72ca5e0`, `developer: 2026-11-18_write-setup-instructions —
implementation complete`) carries no `Deferred:` line and no `Failing:` line.

## What was reviewed

Everything the developer's commits wrote under `products/tracker18/`:

- `README.md`;
- `tests/integration/test_start.py`: the section reader, the block reader, the address check, the
  structure check and the sixteen new or changed cases;
- `tests/integration/test_fresh_clone.py`, new: the checks, the runner and its eighteen cases.

QA's scenarios under `.behave/` were not reviewed. They are QA's committed red, and the close runs
them.

## The intent it was checked against

- `tl_instruction.md`, tasks 1 to 3, with each task's behaviours to verify and its *Held by review*
  items.
- `change_spec.md`, CP-32 to CP-59, its Examples table and its Locked Answers.
- `change_design.md` § 3 to § 5 and its Architect Review Notes, for how the runner was meant to be
  built and how it squares with the testing doctrine.
- `change_text.md`, for the README's words.
- `deferred_decisions.md`, for what the change hands on.
- `docs/fdr.md` was not needed beyond what the spec cites.

## Language resolution

- **Python, JavaScript.** Both are declared on the project card's `Languages:` line, which is step 1
  of the chain.
- **Python packet opened.** `<CORE>/doctrine/engineering/languages/python/README.md` routes seven
  concerns, and each was read: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`,
  `errors_logging.md`, `environment.md`, and `testing_python.md`, which sits outside the folder.
  `<CORE>/doctrine/engineering/arch_defaults.md` and
  `<CORE>/doctrine/engineering/testing_doctrine.md` were read beside them.
- **JavaScript packet opened.** `<CORE>/doctrine/engineering/languages/javascript/README.md` routes
  its seven concerns to its own folder. None bears on this change, which writes no `.js`, `.mjs` or
  `.cjs` file.
- **What the bar found.** The code follows `conventions.md`:
  - lines stay within 100 columns;
  - it uses builtin generics and `X | None`;
  - each module opens with `from __future__ import annotations`;
  - its one value class is a frozen dataclass.

  *A module is given its collaborators* binds non-test modules, and this change adds test code
  only. Every new test is layer 2, so the rule that a unit test touches nothing real is not in play.
  The fresh-clone test reads the machine's `git`, `/bin/sh` and the fixed address
  `127.0.0.1:8018`, which `testing_doctrine.md` § *A test reads nothing of the machine it runs on*
  forbids. The design settled that rule by rule: the commands under test are the test's subject, so
  they cannot be faked (`change_design.md`, Architect Review Notes, first bullet). The record it makes
  false is named under *Still owed*, below. No packet departure is handed on, and
  `deferred_decisions.md` is not added to.

## Placement

No new logic. The change wrote README text and test code. `docs/SDD.md` § 3's units paragraph
places both in the root unit's frame, and no part owns either, so nothing was moved and there is no
placement commit.

## Tests added or fixed

All four are in `tests/integration/test_fresh_clone.py`, at layer 2.

- **`test_a_run_whose_clone_fails_leaves_no_scratch_behind`**, new and red. CP-54 says that
  "whether the test passes or fails", the runner removes its disposable directory. The case hands
  the runner a source that is in no Git repository and sends the scratch to a directory of its own,
  then checks that the directory is empty afterwards. Against the developer's code, one scratch was
  left behind.
- **`test_a_page_that_never_answers_does_not_hold_the_run_past_its_deadline`**, new and red. CP-53
  says the test "never waits past the ten minutes plus the time it takes to stop". The case hands
  the page wait a live process, a valid first line and a port where a socket listens but never
  answers, with a deadline of 0.5 s. Against the developer's code the wait took 2.1 s, because each
  request had a fixed two-second timeout.
- **`test_a_run_with_something_at_the_address_runs_nothing`**, new and green. CP-50 says the test
  "runs nothing" when something already answers at the address. Only the address check itself had a
  case. This one holds the rule at the runner: it reports that something answers there, and it makes
  no scratch and starts no process.
- **`test_the_readmes_fresh_copy_commands_start_the_tracker_from_a_fresh_clone`**, changed and green.
  It now applies the part-three check to the README block before it runs that block (CP-49; see
  *Calls made*, 1).

Every other test was read against the intent and left as it is. Each case in `test_start.py` asserts
the rule its name gives, and fails for that reason on the constructed text it is fed. Each part-three,
interpreter, environment, first-line and page case does the same in `test_fresh_clone.py`.

## The finding

Two bugs, both in the fresh-clone runner, and both fixed in the green commit:

1. **A failed clone left its scratch behind (CP-54).** `run_fresh_clone` made the scratch, then
   cloned, but only guarded what came after the start. Now everything after the scratch is made runs
   inside the `try`, and the `finally` stops the process and the reader only when they exist, then
   removes the scratch.
2. **A hung page request outran the deadline (CP-53).** The request timeout is now the smaller of
   two seconds and what is left of the deadline, so no request ends past it.

Two smaller fixes rode along:

- After the stop, a run that still found something answering at the address reported "Something
  already answers at …, so nothing was run". That is false after a run. It now reports that
  something still answers there after the stop (see *Calls made*, 4).
- `_quoted_lines` in `test_start.py` was already on `main` before this change. mypy
  reported two errors in it, because two lists were built without annotations. They now carry
  annotations, and the behaviour is unchanged. mypy is no gate over `tests/` (`docs/nfdr.md` QC-62
  names the product's own directories only), but this change edits the module
  (`found_while_walking.md` § *The rule*).

**Held by review, checked:**

- **The two kept sections are word for word the base's (CP-44).** The README from `## Starting the
  tracker again` up to the next part was compared with the base's. The only difference is the two
  base sections that moved above the prerequisites.
- **The README's words.** Every line the change added to the README appears in `change_text.md`,
  except three things. The two moved sections are the base's own text (CP-33). The clone line puts in
  the public address, as `change_text.md` itself says to.
- **The opening (CP-34).** It gives the purpose ("exists to show what Claude design can do") and
  says the look is the same for now. No sentence says the new look exists.
- **Parts 2, 4, 5, 8 and 9 (CP-35 to CP-46).** Each says what its rule asks for. Part 2 covers the
  older-Python step, "checked on macOS only", Windows, and the network sentences. Parts 4 and 5 cover
  the reader's own location, Ctrl-C, and that a clean deletes the data. Part 8 covers the uv install
  and the Git-repository sentence. Part 9 covers both trackers running at once on data of their own.
  On CP-45's "once", see *Calls made*, 6.
- **The real test passes 600 seconds.** `README_DEADLINE_SECONDS = 600`, and that is the deadline the
  real test hands the runner. The cases with a stand-in program use 4.
- **The runner passes the built mapping to the commands.** `env=commands_environment(scratch,
  interpreter)`, the same function the environment case checks.

## Calls made

1. **Does the test that runs the README's commands also apply CP-49's check?** CP-49 says "a new
   integration test reads the README's part-3 command block. It fails when the block is not exactly
   three commands…". The developer had that check in its own case over the real README, while the
   real test ran whatever followed the clone line. Two readings: the module as a whole satisfies CP-49,
   or the test that reads and runs the block refuses a wrong one. **Taken:** the second. The real test
   now asserts that the block gives no finding before it runs it. It is the reading closer to the
   spec's words and its Examples row ("the fresh-clone test fails"). It is also the smaller change: one
   line, and the separate case stays. *Whose:* the Product Owner's spec. *If reversed:* the line comes
   out, and the separate case still fails a wrong block.
2. **What does a failed clone report?** The spec says the directory is removed "whether the test
   passes or fails", and says nothing of how a failed clone shows itself. **Taken:** the git error
   still propagates, so the test fails with `git`'s own message, and the scratch is now removed on the
   way out. The new case accepts that, or a run that returns a finding. This is the smaller fix, and
   it changes no finding text. *Whose:* the Tech Lead's plan. *If reversed:* the runner catches the
   error and returns a finding naming the clone, and the case still holds.
3. **Does the deadline bound the clone too?** The deadline starts as the clone starts (CP-53), and
   the clone runs with no timeout. **Taken:** only the page request was bounded. The clone reads a
   repository on disk and has no network to wait on. Bounding it would mean handing `_clone` the
   deadline, and no case could hold that without a clone that hangs. *Whose:* the Tech Lead's plan.
   *If reversed:* `_clone` takes the remaining time as each `git` call's timeout.
4. **The message after the stop.** No rule fixes it. It said "so nothing was run" after a run that
   did run something. **Taken:** "after the stop, something still answers at http://127.0.0.1:8018",
   which is accurate. CP-50's message, from the check before the run, is unchanged. *Whose:* the Tech
   Lead's plan. *If reversed:* the old wording returns, and no test changes.
5. **The uv address in part 8 may be any address (the developer's call, confirmed).** CP-48 lists
   "any address part 8 names for installing uv" and names no host. The developer let any address in
   part 8 stand except tracker18's, tracker17's and the public one. A narrower check would have to
   invent a host the spec does not give, so the call stands. *Whose:* the Product Owner's spec. *If
   reversed:* the spec names the host, and the address check confines part 8 to it.
6. **Part 8 and "once" (CP-45).** CP-45 asks part 8 to say that `uv sync --locked` "is the step that
   needs the network connection, once". Part 8 says it is "the only one of the three commands that
   needs a network connection". It then says a later run uses the virtual environment that
   `uv sync --locked` already made, and part 2 says "once" in so many words. **Taken:** the rule
   holds. The words are `change_text.md`'s, and nothing was changed. *Whose:* the Content Editor's
   text. *If reversed:* part 8 gains the word in the next change that touches it.
7. **Part 8 is the second section from the end, not the third (the developer's reading,
   confirmed).** The plan's hint says "third from last". The order the same task fixes ends with parts
   7, 8 and 9 after `Starting the tracker again`, so part 8 is second from last. The developer built it
   to the order and logged the hint as a slip, and that reading is right. *Whose:* the Tech Lead's
   plan, whose hint is wrong. *If reversed:* nothing changes, because the order binds.

## Still owed, outside this change's reach

- `docs/nfdr.md` § 9 must name the fresh-clone test beside layer 5, with what it reads: `git`, the
  commit the checkout is on, `/bin/sh`, the system's command directories and `127.0.0.1:8018`. The
  design lists this under *Records this change makes false*, and the plan carries it under
  *Corrections owed while there*. It is a product document, and no code stage edits it. It is for
  `shukuba-refine` to place.

## Test evidence

- `uv run --locked --project products/tracker18 pytest products/tracker18/tests/integration/test_fresh_clone.py`,
  with the new cases and before any fix: 2 failed, 19 passed. Each failure was the one its case
  names: one scratch left in the case's directory, and 2.11 s spent against a 0.5 s deadline.
- The same module with the architecture tests, after the fixes: 143 passed.
- `test_fresh_clone.py`, `test_start.py` and the architecture tests, after the annotation fix: 244
  passed.
- From `products/tracker18`, `uv run --locked ruff format --check .` reported "178 files already
  formatted", and `uv run --locked ruff check .` reported "All checks passed!". Both exited 0.
  `uv run --locked mypy` over the two touched test modules reported "no issues found".
- The card's full command, `uv run --locked --project products/tracker18 pytest
  products/tracker18/tests/`, ran through `gate_suite.py run --gate code-integrity` and exited 0:
  3471 passed, 2 skipped, in 427.54 s. That is the developer's 3468 passes plus the three new cases,
  and the base's two skips. It is this run's only full-card run, and the verdict rests on it. Its one
  `Environment:` line is the one under the verdict.
- The run's six warnings are pytest failing to remove a leftover temporary directory from an earlier
  run elsewhere on the machine. No file under `products/tracker18` names that directory.
