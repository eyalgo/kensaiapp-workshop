# Spec review: 2026-11-21_timed-run-out-of-the-suite

Read at 5e7731a3.

**Read:** `change_request.md`, `change_spec.md`, `project.md`, `docs/CONTENT.md`, `docs/DESIGN.md`, `docs/PRD.md`, `docs/SDD.md`, `docs/SRS.md`, `docs/UXD.md`, `docs/fdr.md`, `docs/nfdr.md`, `docs/adr/0001-carry-tracker17s-decisions-and-constraints-by-reference.md`, `docs/adr/0002-keep-tracker17s-core-and-pages-and-add-the-surface-as-a-sixth-part.md`, `docs/adr/0003-run-one-bounded-script-in-every-page.md`, `docs/adr/0004-draw-the-travel-as-a-cross-document-view-transition.md`, `docs/adr/0005-drive-the-four-released-browsers-through-webdriver-with-selenium.md`, `docs/adr/0006-keep-the-display-choices-in-the-saved-state-and-on-the-root-element.md`, `docs/adr/0007-copy-tracker17s-code-and-import-nothing-from-it.md`, `docs/adr/0008-drive-chrome-and-firefox-from-published-images-and-safari-on-the-mac-and-drop-edge.md`, `docs/adr/README.md`

**Spec digest:** c75bc43451b2bba0

**Findings:** 5

## Coverage map

### The request

- `change_request.md` L10-11: "Take the timed-run measurement out of the suite, so the suite stops failing on a slow or loaded machine when nothing is wrong with the code" → CP-509, `change_spec.md` L71-73: "The timer's readings are values the test sets, and they put every timed action under the harness's 1-second bar, so each test's outcome is the same on a quiet machine and a loaded one"; and CP-519, `change_spec.md` L124-125: "`STAND_IN_DEADLINE_SECONDS` in `tests/integration/test_fresh_clone.py` rises from `4` to `30`"
- `change_request.md` L17-18: "Give each of the four a timer of the test's own" → CP-509, `change_spec.md` L65-71: "each of the four tests whose call `status = harness.main(tmp_path)` stands at line 90, 221, 502 and 803 on the base … hands the harness's `main` a timer of the test's own as an argument of that call"
- `change_request.md` L18-19: "the way every other call in that file already does" → CP-509, `change_spec.md` L70-71: "a timer of the test's own as an argument of that call"
- `change_request.md` L19-20: "so each one checks the harness's verdict, its report and its refusals and nothing that depends on how fast the machine is" → CP-509, `change_spec.md` L71-73: "so each test's outcome is the same on a quiet machine and a loaded one"; CP-510, `change_spec.md` L75-77: "the run's exit status is `0`, each report line it names is present, the fixture it saved holds the counts and values it checks, and the report holds neither `over` nor `refused`"
- `change_request.md` L20-21: "What each test checks about the verdict, report and refusals stays the same; only where the time readings come from changes" → CP-510, `change_spec.md` L75-78: "Each of the four keeps every assertion it makes on the base … None of those assertions is dropped or loosened. … No other test in the file changes."
- `change_request.md` L21-22: "After the change, `grep -n 'harness\.main(tmp_path)'` on that file finds none of the four" → CP-509, `change_spec.md` L73-74: "`grep -n 'harness\.main(tmp_path)' tests/integration/test_timed_run.py` prints nothing and exits 1"
- `change_request.md` L23: "Add a test under `products/tracker18/tests/architecture/`" → CP-511, `change_spec.md` L82: "A new test module under `tests/architecture/` holds the walk"
- `change_request.md` L23-24: "walks every Python module under `products/tracker18/tests/` except `tests/timed_run.py`" → CP-511, `change_spec.md` L84-85: "It reads every Python module under `tests/`, at any depth, except the harness itself"
- `change_request.md` L24-26: "fails on any call of the harness's `main`, or of any of its `measure_` or `timed_` functions, that hands in no timer of its own" → CP-511, `change_spec.md` L85-86: "fails on every **harness call that hands in no timer**"; CP-512, `change_spec.md` L88-90: "a call that reaches the harness's `main`, or a function of the harness whose name begins `measure_` or `timed_`"; CP-513, `change_spec.md` L97-99: "passes an argument named `timer`, or passes an argument in the place the called function's own signature gives its `timer` parameter" (see finding 3)
- `change_request.md` L26-27: "All of these default `timer` to `time.perf_counter`" → a reason, not an ask; the spec records it as a divergence, `change_spec.md` L230-232: "Five do, and the other thirteen take a required keyword `timer`. The walk still covers all of them, by name (CP-512)". The claim is about code and is not judged here.
- `change_request.md` L28: "It passes on the committed tree" → CP-515, `change_spec.md` L104: "The walk passes on the tree as this change leaves it."
- `change_request.md` L28-29: "it must be shown to fail on a temporary copy of a test that makes such a call" → CP-516, `change_spec.md` L105-110: "The walk is shown to fail by tests of its own. … a module that calls the harness's `main` with no timer … each fail the walk". The part reads two ways: a showing made once, as evidence, or tests the suite keeps. The spec carries the second.
- `change_request.md` L29-30: "That copy is made in a disposable directory, never in the product's main checkout" → CP-516, `change_spec.md` L105-107: "in a temporary directory the test makes, never under the product's `tests/` and never anywhere in the product's checkout"
- `change_request.md` L31-32: "Raise `STAND_IN_DEADLINE_SECONDS` … from 4 to a value above 4" → CP-519, `change_spec.md` L124-125: "rises from `4` to `30`"
- `change_request.md` L33-34: "any assertion built from it (such as the one at line 545) moves with it" → CP-519, `change_spec.md` L125-129: "Every place that reads it reads the new value, the assertion of `test_a_run_that_prints_nothing_fails_at_its_deadline` … included. That assertion keeps its form, so it now bounds the run at 45 seconds"
- `change_request.md` L38: "The harness `tests/timed_run.py` keeps its 1-second bar and its measurements" → CP-521, `change_spec.md` L138-139: "The change does not edit the harness. It keeps its 1-second bar, its measurements and their defaults"
- `change_request.md` L38-39: "The by-hand run is not changed" → CP-521, `change_spec.md` L138: "The change does not edit the harness."
- `change_request.md` L39: "`python3 tests/timed_run.py`, run from `products/tracker18`, still exits 0" → CP-521, `change_spec.md` L139-140: "`python3 tests/timed_run.py`, run from the product root, exits 0, as on the base" (see finding 5)
- `change_request.md` L40: "No test asserts a speed" → not carried for the suite as a whole; nearest, CP-510, `change_spec.md` L78, and Out of Scope, `change_spec.md` L220-221 (see finding 1)
- `change_request.md` L40: "and none is added that does" → CP-510, `change_spec.md` L78: "None is added that compares a duration with a bar"; CP-518, `change_spec.md` L119-120: "The walk … asserts no duration" — the tests CP-516 adds are in neither (see finding 1)
- `change_request.md` L40-41: "Every other bound on how long a test waits for something to happen stays as it is" → CP-520, `change_spec.md` L130-134: "Every other bound on how long a test waits stays as it is. … In every other module under `tests/`, every wait bound stays as it is."
- `change_request.md` L42: "The project card's `Test command:` is not edited" → CP-522, `change_spec.md` L141: "The project card's `Test command:` is not edited"
- `change_request.md` L42: "and it exits 0 at the end" → CP-522, `change_spec.md` L141-142: "and it exits 0 on the tree this change leaves"
- `change_request.md` L42-43: "Putting the end-to-end run back into it is the `browser-harness` station's" → Out of Scope, `change_spec.md` L209-210: "putting the end-to-end run back into the card's `Test command:` (`browser-harness`)"
- `change_request.md` L44: "Not in this change: the browser legs and the images' start (`browser-harness`)" → Out of Scope, `change_spec.md` L208: "The browser legs and the images' start (`browser-harness`)"
- `change_request.md` L44-45: "the carried end-to-end tests (`carried-e2e-through-browsers`)" → Out of Scope, `change_spec.md` L208-209: "the carried end-to-end tests (`carried-e2e-through-browsers`)"
- `change_request.md` L45: "and the README text (`setup-text`)" → Out of Scope, `change_spec.md` L209: "the README text (`setup-text`)"
- `change_request.md` L49-50: "The four test fixes, the walk that enforces them, and the deadline raise are that one responsibility's obligations, so they ride one merge" → a sizing of the change, not a behaviour of the product; the spec holds all three under one change, `change_spec.md` L54-56: "The four harness tests that run the real measurement get timers of their own, a new layer-6 walk fails … and the fresh-clone test's stand-in deadline rises from 4 to 30 seconds"

### The records

- `docs/nfdr.md` L489-490: "The measurement runs once, at `development-implementation`, on the owner's machine, and in no gate the project card's `Test command:` runs." → CP-522, `change_spec.md` L141: "The project card's `Test command:` is not edited"; CP-509, `change_spec.md` L71-73
- `docs/nfdr.md` L490-492: "No test the suite runs asserts a speed: none calls the harness's `main`, or one of its measurements, with the machine's clock as its timer, and none fails because an action of the tracker took longer than a bar." → CP-509, `change_spec.md` L70-73; CP-511, `change_spec.md` L85-86; a timer handed in by name is left to review, Out of Scope, `change_spec.md` L217-219: "A test that hands in `time.perf_counter` by name passes the walk (CP-513). QC-48's obligation still forbids it"
- `docs/nfdr.md` L492-494: "The suite's tests of the harness hand it a timer of their own and check what does not depend on how fast the machine is that day: its verdict, its report and its refusals." → CP-509, `change_spec.md` L70-73; CP-510, `change_spec.md` L75-78
- `docs/nfdr.md` L494-496: "A bound on how long a test waits for something to happen … is not a speed bar, and this entry does not reach it." → CP-520, `change_spec.md` L130; Out of Scope, `change_spec.md` L220-221: "A bound on a wait is not a speed bar (QC-48's last sentence)"
- `docs/nfdr.md` L497-498: "`python3 tests/timed_run.py` exits 0, run at `development-implementation` on the owner's machine" → CP-521, `change_spec.md` L139-140: "`python3 tests/timed_run.py`, run from the product root, exits 0, as on the base" (see finding 5)
- `docs/nfdr.md` L500-503: "a walk of every module under `tests/` but `tests/timed_run.py` that fails on a call of the harness's `main`, or of one of its `measure_` or `timed_` functions, that hands in no timer … The walk is written with the change that takes the measurement out of `tests/integration/test_timed_run.py`" → CP-511, CP-512, CP-513, `change_spec.md` L82-100
- `docs/nfdr.md` L505-507: "That no other test fails on a duration is a review at `development-design` for a change that adds a test reading the clock" → Out of Scope, `change_spec.md` L220-221: "Any test outside `tests/integration/test_timed_run.py` that bounds a duration"
- `docs/nfdr.md` L611-613: "layer 6 is written as plain pytest under `tests/architecture/` with the change that first builds what it checks, and every walk fails when the directory or file it reads holds nothing" → CP-511, `change_spec.md` L82; CP-514, `change_spec.md` L101: "The walk fails when it reads no module"
- `docs/nfdr.md` L823: "| QC-48 | no test in the suite times the tracker with the machine's clock | `pytest tests/` · layer 6 | the tree | suite |" → CP-511, `change_spec.md` L82-84: "§ 10's row \"no test in the suite times the tracker with the machine's clock\" — `pytest tests/` · layer 6, gated at the suite"
- `docs/nfdr.md` L100-101: "Every test module names the requirements or acceptance criteria it checks." → CP-517, `change_spec.md` L115-118: "The new module's opening docstring names the SRS requirement and the acceptance criterion it checks — SRS NFR-1 and AC-15"; both are carried by `docs/SRS.md` L107 and L110
- `docs/nfdr.md` L1454-1456: "With the timed run out of the suite, the fresh-clone bounds are what is left to halt a seal on load, so raising the one that failed is owed now." → CP-519, `change_spec.md` L124-125
- `docs/nfdr.md` L513-515: QC-80's measurement runs "in no gate the project card's `Test command:` runs", and L518-519 "It lands in the change that writes this test" → Out of Scope, `change_spec.md` L211-212: "QC-80's load test and how the card's run leaves it out. NFDR QC-80 places that in the change that writes that test."

## Not carried

### 1. No test asserts a speed, for the suite and for every test the change adds

`change_request.md` L40: "No test asserts a speed, and none is added that does."
`change_spec.md` L78: "None is added that compares a duration with a bar."
`change_spec.md` L119-120: "The walk reads files only. It starts no process and no tracker, reads no clock, and asserts no duration."

The request states two things: that no test asserts a speed, and that the change adds none that does. The spec states the second only inside CP-510, whose subject is the four existing tests' assertions, and inside CP-518, whose subject is the walk. The tests CP-516 adds, which build folders and hand them to the walk, are new tests that neither rule reaches. The first half, that no test in the suite asserts a speed once the change lands, is stated by no rule. Its nearest words, `change_spec.md` L220-221, put tests outside `test_timed_run.py` that bound a duration out of scope, which says what the change leaves alone rather than what the suite holds.

## Contradicted

### 2. The walk's failure names a path under `tests/` for a module that is not there

`change_spec.md` L86-87: "Its failure names, for each such call, the module's path under `tests/` and the call's line number."
`change_spec.md` L105-110: "Each builds a folder of modules in a temporary directory the test makes, never under the product's `tests/` … and the failure names that module and that line"

CP-511 fixes the failure to name each module by its path under `tests/`. CP-516 requires the walk to fail on modules that are, by its own words, never under `tests/`, and to name them. A module in a temporary folder has no path under `tests/`, so the two rules cannot both hold for the same failure.

### 3. A timer handed in through a mapping the walk can read is still failed

`change_spec.md` L159: "| CP-513: `harness.main(tmp_path, **{\"timer\": ticks})` | the timer comes only through `**` unpacking; fails the walk |"
`change_spec.md` L238-239: "Reason: the walk cannot see what an unpacked mapping holds, and passing such a call would let a clock-reading call through unread."
`change_request.md` L25-26: "fails on any call of the harness's `main`, or of any of its `measure_` or `timed_` functions, that hands in no timer of its own"

The request asks the walk to fail a call that hands in no timer. The spec's own example hands in a timer, `ticks`, under the key `timer`, in a mapping written out in the call's text, and the spec has the walk fail it. The reason the Locked Answers give is that the walk cannot see what an unpacked mapping holds. That reason fails for this example, because a mapping written as a literal in the call is text the walk reads. So the rule fails a call the request does not ask it to fail, on a reason that does not hold for the case the spec itself shows.

## Not checkable

### 4. "Every way a module's text can name the harness" has no measure

`change_spec.md` L92-93: "The members of that domain are not fixed here; the walk must cover every way a module's text can name the harness or one of those functions."
`change_request.md` L24-25: "fails on any call of the harness's `main`, or of any of its `measure_` or `timed_` functions, that hands in no timer of its own"

The clause asks for coverage of an open set and leaves its members unnamed, so no test or command could show it met: a passing set of planted cases shows only the ways planted, and nothing marks where "every way" ends. The spec's own Out of Scope, `change_spec.md` L213-216, puts `getattr(harness, f"measure_label_{action}")` outside the walk, although that call reaches the harness through a name, `harness`, that the module's text holds. The boundary of "every way" is therefore not one a later session could read off the rule.

### 5. The timed run's exit 0 names no machine and no step

`change_spec.md` L139-140: "`python3 tests/timed_run.py`, run from the product root, exits 0, as on the base."
`docs/nfdr.md` L497-499: "`python3 tests/timed_run.py` exits 0, run at `development-implementation` on the owner's machine. It is kept out of the suite because its reading moves with the machine's load when the tree has not"

The harness's verdict moves with the machine's load, as the record says. CP-521 states its exit 0 with no machine and no step it is run at, and drops the record's "run at `development-implementation` on the owner's machine". As written, an exit 1 on a loaded machine and an exit 0 on a quiet one are both runs of the clause, and neither shows it met or broken, because the rule does not say which run counts.
