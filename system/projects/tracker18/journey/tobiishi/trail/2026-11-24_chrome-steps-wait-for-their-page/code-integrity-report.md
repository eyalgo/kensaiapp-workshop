# Code integrity report

Integrity: pass
Environment: owners-mac — no CI

**Change:** `2026-11-24_chrome-steps-wait-for-their-page`, tracker18. A step that loads a page waits
until the page the press loads is the one in the browser.
**Mode:** workflow. **Outcome:** clean pass. The code already did what its intent says, and the six
tests this review added went green on the code as the developer left it.

## The deferrals

**None.** The newest closing marker (`developer: 2026-11-24_chrome-steps-wait-for-their-page —
implementation complete`, commit `33f344e7`) carries no `Deferred:` line and no `Failing:` line. So
none of the four checks applied, and no case was set aside as a deferral's.

## What was reviewed

The product's code changed on the branch against its merge base with `main`. Paths are under
`products/tracker18/`:

- `tests/e2e/pages.py`: `DocumentReading` (`from_probe`, `replaces`), `_origin`, `READING_LENGTH`,
  `MARK_SCRIPT` and `READING_SCRIPT` (built from one `_READING_VALUES` expression), and the removal of
  `REPLACED_SCRIPT`. Also the docstrings of `BrowserSession.mark_document` and `document_replaced`.
- `tests/e2e/drivers.py`: `Session.mark_document`, `Session.document_replaced`, the kept `_marked`
  reading, and the import list.
- `tests/e2e/webkit.py`: `WebKitSession.mark_document`, `document_replaced`, `_marked`, and the
  import list.
- `tests/architecture/test_selenium_imports.py`: `is_allowed` (it replaced `is_under`), the two allowed
  sets, the docstrings, and five planted cases.
- `tests/unit/test_e2e_pages.py`, `tests/unit/test_e2e_drivers.py`, `tests/unit/test_e2e_webkit.py`:
  the cases the plan lists, and the two module docstrings it says to correct.

The two records of Tasks 1 and 4 (`load_wait_evidence.md` in this folder) were read for the cause
the adapter cases are written from. That cause is the browser's own error document,
`chrome-error://chromewebdata/`, complete, with its load ended and no mark. The records are deliverables
held by review, and a test cannot prove them. This review read them against the plan's criteria and
found each criterion addressed. The judgement on them stays with the seal and the PM.

## The intent it was checked against

1. `tl_instruction.md`: the primary intent. Task 2's and Task 3's `What to build` and
   `#### Behaviours to verify` sections, and the TL's added behaviours (a five-value answer whose time
   origin is not a number is no reading; `mark_document` lets a library error propagate; an exact-path
   allowance is not a prefix).
2. `change_spec.md`: CP-851 to CP-871, chiefly CP-852 (the same address, the redirect), CP-853 (each
   step its own page), CP-854 (a library error is "not yet"), CP-855 (one rule in every leg), CP-860
   and CP-861 (checked mocks and the import walk), and CP-862 to CP-869 (what stays as it is).
3. `docs/fdr.md`: context only. Nothing in it bears on how the harness waits.

## The tests added or fixed

**No test was wrong.** Every case the developer wrote asserts the plan's behaviour, not the code's.
The ones that matter most were checked against code that is wrong:

- The named-state cases of both adapters (error document, the old page torn down, `about:blank`)
  would fail against the base's `document_replaced`. It returns `bool` of the script's answer, so any
  five-value answer reads as `True`.
- `test_a_mark_other_than_the_last_one_handed_is_not_yet` fails if the adapter drops the mark check.
- `test_a_marking_answer_that_is_not_a_reading_leaves_every_poll_for_that_mark_false` fails if the
  adapter drops the check for a marked reading of `None`.

All plan cases are present: 13 in the pages module, 9 per adapter and 5 in the import walk.

**Six tests added**, all in `tests/unit/test_e2e_pages.py`, layer 1, no doubles (plain values):

- `test_the_reading_script_returns_the_five_values_in_the_order_a_reading_reads_them`. The plan
  states what `READING_SCRIPT` returns and in what order: `documentURI`, `performance.timeOrigin`,
  `readyState === 'complete'`, the first navigation entry's `loadEventEnd` above 0 (a missing entry
  read as not ended), and `window.__endToEndDocumentMark === arguments[0]`. `from_probe` reads them by
  position, so a script that swapped two of them would be read wrongly in every leg. No test held
  that. The case uses the module's existing shape for an in-page script, the order check of
  `FILL_SCRIPT`.
- `test_the_reading_script_reads_the_mark_and_never_sets_it`. A reading script that set the mark
  would make every document hold it, so no page would ever replace the marked one.
- `test_the_mark_script_sets_the_mark_and_then_returns_the_reading_of_that_document`. The plan says
  `MARK_SCRIPT` sets the mark and then returns the five values of the document it marked. The case
  holds both: the assignment comes first, and the values returned are `READING_SCRIPT`'s own.
- `test_a_reading_is_read_from_a_tuple_of_five_values`. The plan says `from_probe` refuses any answer
  that is not "a list or tuple of exactly five values". Only the list half had a case.
- `test_a_whole_number_time_origin_is_read_as_a_number`. The evidence record shows Chrome answering
  an integral time origin (`1795561376194`, the error document's), which Selenium hands back as an
  `int`. If `from_probe` refused an integral time origin, that answer would read as no reading, and a
  real answer page with an integral time origin would never be accepted: the step would wait out its
  bound. The case pins that a whole number is a number.
- `test_a_five_value_answer_with_a_true_or_false_time_origin_is_no_reading`. This pins the developer's
  reading that a boolean is not a number for this rule (see *Calls made*).

The module docstring of `tests/unit/test_e2e_pages.py` gained one paragraph saying that the module
now also tests how the answer page is told. Before, it described only the served-page verdict and
the loads. The paragraph holds no `CP-` identifier, and QC-11's walk passes.

## The finding

**No issues.** No bug was found and nothing was moved. Every behaviour of the intent now has a test
that asserts it, all of them pass on the code as the developer left it, and the card's whole
`Test command:` exits 0.

Checked by reading the diff, as the plan's *Held by review* asks:

- Both port docstrings state the tightened contract, and `document_replaced`'s names the five
  `False` cases the plan lists.
- `git grep -n REPLACED_SCRIPT -- products/tracker18` prints nothing.
- Neither adapter gains a sleep, a clock read, or a branch on the browser's name or the machine's
  system. `tests/architecture/test_harness_timers.py` and `test_e2e_no_skip.py` pass in the card's
  run.
- The two adapter unit-test module docstrings are corrected as the plan's *Corrections owed* says.
- No class is defined in either adapter's unit-test module for the new cases. Every new adapter case
  stands in with `create_autospec(<class>, spec_set=True, instance=True)` handed through the
  constructor, and the base's eight hand-written stand-ins are unchanged.
- `tests/e2e/legs.py`, `tests/unit/test_e2e_legs.py` and the five test modules under `tests/e2e/` do
  not appear in the branch's diff. No file under `main.py`, `errors.py`, `domain/`,
  `application/`, `persistence/`, `web/` or `images/` changed.

Two things the review saw that are not findings against this change:

- **The adapters' bookkeeping is the same in both.** The adapters' `document_replaced` repeat the same
  four lines (the kept-mark check, `from_probe`, `replaces`). `change_design.md` § 2 places it in each
  adapter and the judgement in the port's module, so this is the design's shape. Lifting it into the
  port would change the port, which is a redesign and not this review's to make.
- **A product record is now false.** The plan names a sentence of NFDR QC-90's *verified by* that this
  change makes false. It says the walk allows neither unit-test module, and it now allows one module
  for each library. The plan names it as owed outside this change's reach, and the developer's marker
  repeats it. No companion item or `deferred_decisions.md` entry carries it yet, so it is named here
  for the PM's re-read of the route (`shukuba-refine`).

## Calls made

- **Is a boolean time origin a number?** The plan says `from_probe` gives `None` for an answer
  "whose time origin is not a number". Python's `bool` is a subclass of `int`, so one reading accepts
  `True` as the number 1. The developer took the other reading and refuses a boolean, and the code
  does so. **Taken: a boolean is not a number.** The values come from the browser, where `true` is a
  boolean and not a number, and a time origin of `1.0` read from `true` would be a reading of nothing.
  The rule's words favour this reading, and it keeps the TL's added behaviour meaning what it says.
  The new case pins it. **Whose:** the Tech Lead's (`tl_instruction.md` Task 3). **If reversed:** a
  boolean time origin would be read as a number, and the new case would be removed. No real browser
  answers a boolean there, so no end-to-end case would change.

## Placement

The parts table is `docs/SDD.md` § 3. It places the tracker's six parts (`domain`, `application`,
`persistence`, `web`, `surface`, `main`), and no part's `Owns` covers `tests/`. The plan records the
same (`tl_instruction.md` § *Project layout*).

- `DocumentReading`, `_origin`, `READING_LENGTH`, `MARK_SCRIPT`, `READING_SCRIPT` in
  `tests/e2e/pages.py`: **no owning part.** They stay in the port's module, where `change_design.md`
  § 2 and NFDR QC-74 put plain values and the judgement.
- The kept-mark bookkeeping in `Session` (`tests/e2e/drivers.py`) and `WebKitSession`
  (`tests/e2e/webkit.py`): **no owning part.** Each library call stays in its own adapter.
- `is_allowed` and the two allowed files in `tests/architecture/test_selenium_imports.py`: **no
  owning part.** They stay in the layer-6 walk they belong to.

Nothing was moved, so there is no `— placement` commit.

## The language resolution

- **Python.** Step 1 of the chain: `project.md` `Languages: Python, JavaScript, Shell`. The packet
  is `<CORE>/doctrine/engineering/languages/python/`. Its README routes seven concerns, and all seven
  were read: `toolchain.md`, `layout.md`, `quality_gates.md`, `conventions.md`, `errors_logging.md`,
  `testing.md` and `environment.md`. `<CORE>/doctrine/engineering/arch_defaults.md`,
  `arch_defaults_python.md` and `<CORE>/doctrine/engineering/testing_doctrine.md` were read beside
  them. What bore on the code:
  - `conventions.md` § *Constructs* ("A module is given its collaborators; it constructs none") and
    `arch_defaults.md` § *Dependency Graph Rules*: `Session` is handed its driver and `WebKitSession`
    its page, browser and library. The change builds no collaborator inside a unit.
  - `testing.md` ("the double handed through it is `unittest.mock`'s checked mock") and
    `testing_doctrine.md` § *Below end-to-end, a test's double is the language's checked library
    mock*: every new adapter case uses `create_autospec(..., spec_set=True, instance=True)` through
    the constructor, with no `monkeypatch` and no bare `Mock`.
  - `testing_doctrine.md` § *A unit test hands its unit fakes and touches nothing real*: no new unit
    case starts a process, opens a connection, reads the clock or writes a file. The six cases this
    review added read only module constants and plain values.
  - `testing.md` § Layer 6 ("Enumerate from disk, never from a list"): the import walk still walks
    the tree from disk. The two named files are the rule's allowed set, not the list of modules it
    walks.
  - `conventions.md` § *Surface style* and § *Typing*: lines within 100 columns, double quotes,
    builtin generics and PEP 604 unions. `ruff format --check`, `ruff check` and `mypy` pass in the
    card's run.

  The rest of the packet bore on nothing this change wrote: `layout.md`, `errors_logging.md` (no
  exception was added, and the adapters keep the base's library-error handling) and `toolchain.md`
  beyond `uv run --locked`.
- **JavaScript.** Step 1, `project.md`. The packet README at
  `<CORE>/doctrine/engineering/languages/javascript/README.md` routes its concerns. No JavaScript file
  is touched. The in-page scripts are Python string constants, held by the Python tests above.
- **Shell.** Step 1, `project.md`. The packet README at
  `<CORE>/doctrine/engineering/languages/shell/README.md`. No shell file of the product is touched.

## Test evidence

- The plan's three unit modules, the import walk and QC-11's walk were run first, after the six cases
  were added, as a narrowed check from the product root (`uv run --locked pytest -q -p
  no:cacheprovider tests/unit/test_e2e_pages.py tests/unit/test_e2e_drivers.py
  tests/unit/test_e2e_webkit.py tests/architecture/test_trace.py
  tests/architecture/test_selenium_imports.py`): `169 passed`. Ruff's format check and lint passed on
  the changed module.
- The card's whole `Test command:` ran once, through the gate tool, with the evidence the plan's
  *Gate environment inputs* gives. This review checked that evidence again: the product tracks no CI
  configuration, the only Dockerfiles are the two browser images, and § 8 of `docs/nfdr.md` holds no
  environment entry. The run exited 0 and printed `Environment: owners-mac — no CI`. The format
  check found 328 files already formatted, lint passed, and mypy reported `Success: no issues found
  in 28 source files`. `pytest tests/` gave `4204 passed, 2 skipped`: the developer's closing run's
  4198 plus this review's six, with the same two skips. `pytest tests/e2e/` gave `50 passed`, with
  the release lines `Chrome release: 158.0.8127.36, 1 launch`, `Firefox release: 160.0.1, 1 launch`
  and `WebKit release: 27.2 (playwright 1.65.2), 1 launch`, in that order.
- No earlier full-card run was made by this review.
