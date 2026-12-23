# Self-answer report — products/tracker18/docs/adr/ and products/tracker18/docs/nfdr.md

## Header

- **Companion:** products/tracker18/docs/architecture_open_issues.md
- **Document:** products/tracker18/docs/adr/ (ADR-0009 Accepted) and products/tracker18/docs/nfdr.md, version 29
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-22
- **Sources re-read:** None. No answer rests on a source outside this repository. The answer rests
  on `nfdr.md` version 29, QC-90 (lines 307 to 336) and RN-38 (lines 1985 to 2021), and on the
  product's code as it stood on 2026-12-22: `tests/architecture/test_selenium_imports.py` (its
  docstring, lines 1 to 14, its constants at lines 26 to 33, `is_allowed` at lines 76 to 79, and the
  two allowed lists at lines 110 and 116), `tests/unit/test_e2e_drivers.py` and
  `tests/unit/test_e2e_webkit.py`. The code was read, not run.

## Items worked

### 3.1 — QC-90's *verified by* says the import walk allows neither unit-test module, and the walk now allows both

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** confirmed with addition
- **Why:** The sentence is false and should be replaced, as the item says. The addition is the
  wording: replace it with a dated reading, "As read on 2026-12-22 the walk does this, allowing each
  unit-test module as one exact path, so a module whose name only begins like it is still a
  finding." The item proposed a sentence, so it was weighed as a draft. Four checks, in order:
  1. *Whose it is.* The edit lands in `nfdr.md` and commits nothing beyond that document matching
     the code it describes. It is a correction, not a widening: the document states something false,
     and the fix states what is true. It is this document's, answered in the owner's seat.
  2. *Whether the draft holds.* The finding holds. The walk's `selenium` list is `tests/e2e` plus
     `tests/unit/test_e2e_drivers.py` (line 110). Its `playwright` list is `tests/e2e`, `.behave`
     and `tests/unit/test_e2e_webkit.py` (line 116). `is_allowed` matches a file only by its exact
     path (line 79). The developer commit that made this change is dated 2026-11-25, the day after
     QC-90's reading. The draft's wording does not hold as well. Its first half repeats the clause
     just before it in the same *verified by*, which already says where the walk fails. Its second
     half drops the date that every other reading in QC-90 carries ("as read on 2026-11-24",
     "measured 2026-11-24"). An undated present-tense claim goes stale silently, which is exactly
     how this sentence became false. So the replacement says the walk does what the clause before it
     describes, and dates the reading. It also keeps the exact-path point the item cites, because
     that point is what stops a file such as `test_e2e_drivers_extra.py` from being allowed.
  3. *Whether it contradicts what is settled.* No. QC-90's rule already allows the two modules, so
     the code now meets the rule's import half, and the sentence was the only part that disagreed.
     The rest of the entry is still true, read again on 2026-12-22. The class walk does not exist.
     `tests/unit/test_e2e_drivers.py` still defines `FakeElement` (line 28) and `FakeDriver`
     (line 38). `tests/unit/test_e2e_webkit.py` still defines `FakeLocator`, `FakePage`,
     `FakeBrowser`, `FakeWebKitType`, `FakeLibrary` and `FakeEntryPoint` (lines 50 to 182). So "The
     entry starts unmet" and its 2026-11-24 list stay as they are. Both unit-test modules now also
     build some checked mocks with `create_autospec` (for example `test_e2e_drivers.py` line 97,
     `test_e2e_webkit.py` lines 468 to 472). That is progress toward QC-90, but the classes remain, so
     the entry is still unmet. RN-38 says the walk "changes with QC-90". That was true when written
     and stays as history, the same treatment this document gives every Review Note. The header's
     "The harness does not meet QC-90 yet" also stays true. § 10's QC-90 row does not change.
  4. *Whether it holds on the failure paths.* *Stale:* the replacement carries its date, so a later
     change to the walk makes it an old reading, not a false rule. *Absent:* if a later change
     removed an allowed path, the walk's own planted-tree cases (lines 247 to 290) would show it, and
     QC-90's rule, not this sentence, says what the walk must allow. *Empty*, *Concurrent* and
     *Refused* are not reached by a sentence about what one test file allows.
  I came close to "confirmed", because the substance is the item's. What made it "confirmed with
  addition" is that the item's sentence would have brought back the undated claim that caused the
  defect.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/adr/ and products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
