# Self-answer report — CONTENT.md

## Header

- **Companion:** `products/tracker18/docs/CONTENT_open_issues.md`
- **Document:** `products/tracker18/docs/CONTENT.md`
- **Decided by:** `companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-11-23
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository.

## Items worked

### 3.1 — Whether the language governs the lines the end-to-end run prints to the person who runs it

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the verbal language
- **Verdict:** raised upstream
- **Why:** The scope of the verbal language does not widen to these lines yet. The change goes to the
  UXD first, and the slot says so. Four checks, in order:
  1. *Whose it is.* The edit would land in `CONTENT.md` § Scope, which is this seat's, and nothing in
     it is a call only the owner may make. The order of the edit is the question. tracker17's RN-25,
     which gave this clause its reason, says that § Scope follows the UXD if the UXD ever makes a run's
     output something the reader is told to read. `CONTENT.md` here carries the same clause and no
     review note of its own for it, so RN-25's condition is the one on record. The UXD does not make
     it so. Its UX-F1 ends at the browser, and its § 10 puts the tests outside the tracker's interface.
     So the change reaches the UXD first, and that is the second outcome of check 1.
  2. *Whether the question holds.* It is one question with a conditional rider. The rider asks about
     "administrator rights" only if the language comes to govern these lines, so it cannot be split
     off as a half with its own seat, and it is answered in the same slot. The item does cite an
     occurrence, which is why it is not answered "not until it occurs". Both files it names exist and
     print these lines: `tests/e2e/failures.py` (the `LEG_START_PREFIX` messages, line 21 onward, and
     the Linux form at line 123) and `tests/e2e/releases.py` (the line shape at line 20).
  3. *Whether the answer contradicts what is settled.* Widening the scope now would contradict RN-25's
     order, which was an owner answer on tracker17 (its trail, cycle 10 § 3.1). Narrowing it for good
     would contradict the settled FDR and NFDR, which have the setup instructions describe these
     lines (R-203, R-204, R-208) and require them (QC-82). The verbal language also traces each rule to
     a state or a concept, and no UXD state names these lines. The upstream moves since this document
     was authored (the PRD at version 5, the UXD at version 3, the SRS at version 5) change which browsers the tests drive. `CONTENT.md`
     names none of them (searched for Edge, Safari, WebKit and browser), so they owe it no change.
  4. *Whether it holds on the failure paths.* The answer says the scope clause, when it widens, covers
     only the message of a browser that cannot start and the release line. It leaves out the words the
     runtime, the browser or the tracker print after them, which are governed where they are written,
     as tracker17's RN-35 does for the system's error text. Two cases stay uncovered and are named: a
     run that prints nothing, and the test framework's own lines. Neither is a message of this product.
  - *The rider.* "Rights" does not reach the row that bars "right". The row's reason is that a string
    can't locate a control by position, colour or shape. "Rights" in "administrator rights" is a noun
    that locates nothing, so the table needs no change whichever way the UXD answers.
  - *What would have tipped it.* Answering "widen now" was the close alternative. It fails only on RN-25's
    order. If the owner holds that the FDR's requirement is enough for the scope to move without a UXD
    state, that answer is the one to give instead, and it needs no change to what the UXD companion
    asks.
  - *Where it is carried.* `products/tracker18/docs/UXD_open_issues.md` § 2.1, opened by this run
    and committed before the slot was written.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/tracker18/docs/UXD_open_issues.md** — **opened** — companion to `UXD.md`, landed in commit `c7f280d0`

## Launchers owed

- **products/tracker18/docs/CONTENT.md** — `<CORE>/launchers/skill/launcher.sh product-content tracker18`
- **products/tracker18/docs/UXD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 UXD`
