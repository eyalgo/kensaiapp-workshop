# Self-answer report — products/tracker18/docs/adr/ and products/tracker18/docs/nfdr.md

## Header

- **Companion:** products/tracker18/docs/architecture_open_issues.md
- **Document:** products/tracker18/docs/adr/ (ADR-0009 Accepted, ADR-0005 and ADR-0008 Superseded) and products/tracker18/docs/nfdr.md, version 28
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-11-24
- **Sources re-read:** None. No answer rests on a source outside this repository. The answers rest on
  `nfdr.md` version 28, read whole; tracker17's `nfdr.md` version 34, QC-19 and QC-64; the pinned
  `testing_doctrine.md` version 2.13.1, § *Below end-to-end, a test's double is the language's
  checked library mock* and § *A fake is verified against its port's contract*; the pinned
  `languages/python/testing.md`, its two bullets on the seam and the contract suite; `CONTENT.md`
  version 6, its two lines for a missed press; and, as they stood on 2026-11-24,
  `tests/e2e/starting.py`, `tests/e2e/pages.py`, `tests/unit/test_e2e_drivers.py`,
  `tests/unit/test_e2e_webkit.py` and `tests/architecture/test_selenium_imports.py`. One
  measurement was made, with the product's own environment and in a scratch folder outside the
  product. It is under item 3.1.

## Items worked

### 2.1 — QC-82 says a press that "does not reach the page" fails the leg, and the measured fault reaches the page and misses the button

- **Bucket:** 2. Choices to confirm — the Principal Architect drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** Change QC-82's sentence to say the press missed the button it was aimed at, as the item
  proposes. Three additions: correct RN-36 with a mark instead of rewriting it, fix the same loose
  words in § 9's bullet heading, and move nothing else. The item's "draft" is a proposed change and
  not a decision written into the records, so it was weighed as a proposal. Four checks, in order:
  1. *Whose it is.* The edit lands in `nfdr.md` and binds nothing but that document's agreement with
     its own § 9 and with the harness. That is the owner's seat, answered here. No person, outside
     party or risk is committed.
  2. *Whether the proposal holds.* It holds, for the reason it gives. § 9's *pointer press* bullet
     records that the press "reached the page at about (-1141, 1159), on the `html` element". So in
     the fault the press reached the page. A check built from QC-82's first sentence alone, "does not
     reach the page", would pass in the fault QC-82 exists to fail. The harness checks the right
     thing: `_press_reaches` in `tests/e2e/starting.py` waits for `start_press_reached`, which
     `tests/e2e/pages.py` defines as "the bare page's button itself has received a trusted pointer
     press". QC-82's next sentences, "presses one button on a bare page" and "When that press
     misses", are already exact. The new words are CONTENT's at version 6 ("missed the button it was
     aimed at", lines 326 and 359), which are also the words `StartPressMissed` prints. The words
     stay "start press" and not "pointer press", because QC-82 calls it that two sentences later.
  3. *Whether it contradicts what is settled.* The proposal's second half, rewording RN-36, conflicts
     with how this document treats its Review Notes. A note that was true when written stays as
     history, and a note that was wrong when written keeps its words and gains a correction mark. RN-28's
     *What the files say* bullet carries "*Corrected at version 22*", and RN-32 records that rule.
     RN-36's restatement was as loose as QC-82 on the day it was written, so it is the marked case.
     The fold adds a *Corrected at version 29* note to RN-36's bullet and states the correction in
     its own new note. That is the first addition. I came close to calling this half "overridden".
     What kept it at "confirmed with addition" is that the outcome is the one the item wants: no
     note in the document still reads as the rule in the loose words. The Version line's account
     of version 27 says the same loose thing, and it stays as history for the same reason. The
     answer agrees with QC-89, which already keeps a dispatched click or a key from counting as the
     press, so the word "trusted" is not needed in QC-82.
  4. *Whether it holds on the failure paths.* *Absent:* a press that lands nowhere on the page also
     misses the button, so the new words cover every case the old words did, and the measured one as
     well. *Empty:* a leg that failed before any launch made no press, and QC-82 already says it
     prints no count. *Stale:* the words name what the harness checks, not a coordinate, so they
     still hold if a later build misses by a different amount. *Concurrent* and *Refused:* not
     reached. Each leg makes its own start press.
  - *The second addition, found by reading the document whole.* § 9's bullet heading reads "The
    WebKit leg rests on its build delivering a pointer press to the page in a headless window", and
    QC-82's trace cites that heading. The same fault makes it loose: the build did deliver a press to
    the page, at the wrong point. The heading becomes "delivering a pointer press to the point it was
    aimed at in a headless window", and QC-82's trace follows it. This belongs in this item because
    it is the same defect in the same document, and leaving it would keep a second copy of the loose
    words a reader could build the same wrong check from.
  - *The third addition.* Nothing else moves. QC-82's rule, its harness test, § 10's QC-82 row
    ("a missed start press among them") and every record stay. ADR-0009 is Accepted and does not use
    the phrase.

### 3.1 — The stand-ins for the browser libraries in the harness's unit tests have no home and nothing verifies them

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** answered
- **Why:** Both halves the item asks for, and the second governs. QC-64 does not reach the browser
  libraries, and QC-64 should say so. A new entry should hold the harness's unit tests to the testing
  rule's checked mock for every Selenium or Playwright object, with no stand-in class of their own.
  The two adapters' own unit tests may then import their library, and nothing else outside
  `tests/e2e/` may. The item offers two outcomes and leans to neither, so it is answered from
  scratch. It widens the NFDR, and it cites an occurrence, `tests/unit/test_e2e_drivers.py`
  (`FakeDriver`, `FakeElement`) and `tests/unit/test_e2e_webkit.py` (`FakePage`, `FakeBrowser`,
  `FakeLocator` and the rest). I read both files and the classes are there, so the widening is taken.
  Four checks, in order:
  1. *Whose it is.* The change lands in `nfdr.md`, in its test-strategy realization, which is this
     seat's own. It applies kensaiapp's testing rule and makes a technical choice about where test
     doubles stand, which is one of the three kinds the prompt never leaves for the owner. No
     exception to the rule is asked for. The answer stays inside it.
  2. *Whether the question holds.* It does, and it holds two questions with one seat. Whether QC-64
     reaches the libraries is a reading. QC-64's text (tracker17's NFDR, carried) covers "each
     contract `application/contracts.py` states — saving the whole state and the clock today", and
     its walk reads the method names off those `Protocol` classes only. So by its text it does not
     reach them. Saying only that would answer the smaller question and leave the stand-ins
     governed by nothing in the NFDR, while the testing rule does govern them. That is the
     second question, and it is the one that matters. One premise in the item is narrower than it
     reads. QC-19's text lets any module under `tests/` import a third-party module, and QC-74's
     forbids a library type only in a test "above the harness". The rule that only `tests/e2e/` may
     import Selenium or Playwright is the import walk's, `tests/architecture/test_selenium_imports.py`,
     whose docstring reads QC-74 and QC-19 that way. The unit tests' own docstring
     (`test_e2e_drivers.py`) says the stand-ins were written by hand because of that walk.
  3. *Whether it contradicts what is settled.* The pinned `testing_doctrine.md` is version 2.13.1,
     and the NFDR's inputs last named version 2.12.0. Its § *Below end-to-end* says a double at layers
     1 to 4 is the language's checked mock, which in Python is
     `create_autospec(<class>, spec_set=True, instance=True)` (`languages/python/testing.md`). A
     hand-written fake is allowed only for a language with no mock library, or for a port that keeps
     state or drives time. A browser session is a running process's handle, so the second case could
     be claimed. But § *A fake is verified against its port's contract* then requires a contract suite
     at layer 2, run against the real thing, and a layer-2 run "starts only a program the test wrote
     or the suite's own interpreter". A browser is neither, so that allowance cannot be met for these
     objects. The checked mock is the form the rule leaves. It does not conflict with QC-74: an
     adapter's own unit tests are not "above the harness", and replacing a library already means
     rewriting them, because the hand-written stand-ins copy that library's methods today. It does
     not conflict with QC-76, because importing either library fetches and starts nothing. It does
     not conflict with QC-89, because a checked mock of `WebElement` still records a `click()` with
     no argument. § 9's layer-1 row names only `domain`. The fold should add the harness's unit tests
     to it, with their doubles.
  4. *Whether it holds on the failure paths.* *Stale:* this is the drift the item names, and the
     checked mock is built from the installed library's class on every run. When the pin moves
     (QC-39), a method that is renamed or loses an argument fails the unit test that calls it, where
     today's stand-in would pass. *Absent:* both libraries are in the suite's `dev` group, which
     `uv sync --locked` installs, and neither import needs a browser, the WebKit build or a container
     runtime. A machine without them fails at import, which is a red test and not a skip. What the
     mock does not cover: it checks the interface, not what the library does. That half is checked
     at layer 5, where every leg drives the real adapter on every card run. I name it here so a reader
     does not take the unit tests for that check. *Empty:* a harness module with no library object
     needs no mock and is untouched. *Concurrent* and *Refused:* not reached.
  - *The measurement, 2026-11-24.* With the product's own environment (`selenium==4.53.0`,
    `playwright==1.65.2`), run from a scratch folder in an isolated interpreter, checked mocks were
    built from `WebDriver`, `WebElement`, `Page`, `Locator`, `Browser`, `BrowserType` and `Playwright`.
    Every method the stand-ins carry was found, `click(1)` was refused with "too many positional
    arguments", a method `Page` lacks was refused, and no browser started.
  - *What the entry's checks are.* The import walk, with its allowance narrowed to the unit tests of
    `tests/e2e/drivers.py` and `tests/e2e/webkit.py`. Also a layer-6 walk that fails on a class in
    those tests that the adapter is handed in place of a library object. How that walk tells such a
    class from a test's own helper is `development-design`'s to decide. Until the walk exists, it is a
    review there. A scanner reading only class names would be easy to get past.
  - *What it leaves to the delivery tier.* The harness does not meet the entry yet. Replacing
    `FakeDriver`, `FakeElement`, `FakePage`, `FakeBrowser`, `FakeLocator`, `FakeWebKitType`,
    `FakeLibrary` and `FakeEntryPoint` with checked mocks is a change's work. The NFDR says so in the
    form RN-35 used for "the harness does not meet these entries yet".
  - *What would have tipped it.* If the walk's stricter reading had been an owner's ruling rather
    than the delivery tier's reading of QC-74, loosening it would have been the owner's call. I found
    no such ruling: the walk's docstring cites only QC-74 and QC-19, and neither entry's text says it.
    Also, no record should move. ADR-0009 decides the libraries and not their test doubles, and an
    entry about where a double stands is cheap to reverse, so it fails the significance test.
  - The item's *Tracked by* line names a journey seed. The NFDR cites nothing under `journey/`, so
    the fold traces the entry to this item and the testing rule, not to the seed.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/adr/ and products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
