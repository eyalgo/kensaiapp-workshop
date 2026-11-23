# Self-answer report — SDD.md

## Header

- **Companion:** products/tracker18/docs/SDD_open_issues.md
- **Document:** products/tracker18/docs/SDD.md, version 8
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-11-23
- **Sources re-read:** None. The one answer rests on files inside this repository: the SDD, the
  SRS, the FDR, the NFDR, ADR-0009, the end-to-end harness and the suite's own collection, each
  read on this day. No claim it leans on comes from a source outside the repository.

## Items worked

### 5.1 — TS-1 says every end-to-end test runs once in each leg, and a test that opens no page runs once

- **Bucket:** 5. Raised from downstream — an item from a seat that did not write the SDD
- **Verdict:** confirmed with addition
- **Why:** The draft's distinction is right and is taken; two things are added, and one word is
  moved to the SRS's term.

  *The seat.* The item names `cto`, and the sentence sits in § 4 under "Tests and the trace — CTO",
  which § *Who decides what* gives the CTO. The change lands in the SDD and nowhere else. It binds no
  person, no outside party and no risk the owner carries: it is a statement about what the suite does,
  and the suite is on disk. So the item is this seat's, in the owner's seat, and no part of it is the
  owner's own.

  *The draft holds, and the item's facts hold.* `uv run --locked pytest tests/e2e/ --collect-only -q`,
  run today from the product root, listed 50 ids: 16 under `[chrome]`, 16 under `[firefox]`, 16
  under `[webkit]` and 2 with no browser id, as the item says. The two are
  `tests/e2e/test_start_command.py::test_the_real_start_command_with_the_address_held` and
  `tests/e2e/test_first_project.py::test_the_first_output_is_the_ready_message_address_before_location`.
  Neither asks for the `browser` fixture; the first starts the real start command against a held
  address and the second reads the started tracker's console line. The sentence TS-1 carries at
  lines 620 to 622 of SDD version 8, "runs every test once in Chrome, once in Firefox and once in
  WebKit", is false of them. So this is a correction of a statement found false, not a widening,
  and it cites its occurrence; § *A widening item waits until it occurs* does not apply.

  *The one word moved.* The draft says "opens a page" / "opens no page". The SRS, which TS-1
  serves, already draws the same line in its own words: "A test that drives no browser runs once"
  (SRS version 5 § 8, its first rule), and the FDR's PD-8 repeats "the tests that drive no browser"
  (`products/tracker18/docs/fdr.md` lines 161, 350 and 606). The harness's own docstrings use the
  same term (`tests/e2e/test_start_command.py` line 4). The two sets are the same today, because
  every browser-driving test opens a page, but the mechanism is the `browser` fixture and not a
  page, and three documents saying it one way is what single-source asks for. So the answer uses
  "drives a browser" / "drives no browser". The conclusion is the draft's; the term is the SRS's.

  *First addition: the mechanism.* `tests/e2e/conftest.py`'s module docstring states it: the
  `browser` fixture is session-scoped and takes one parameter for each leg, so a test that asks for
  it is collected once per leg and a test that does not is collected once. Naming it in TS-1 is what
  lets a reader predict the count for a test not yet written.

  *Second addition: § 9 TO-8.* Its heading, at line 1424, reads "Every end-to-end test runs in three
  legs", the same overstatement in a second place, which the item does not name. I did not raise it
  as a separate item: it is the same sentence and the same correction, and a companion that grows a
  second item for one defect is what the one-item rule exists to prevent. The answer names it so the
  fold takes both. (This is the shape RN-28 records for R-2: a count the item did not name, fixed in
  the same fold.)

  *Check 3, the settled record.* Nothing moves against it. SRS NFR-11 says every run drives all
  three legs, whatever machine it runs on; a test with no browser id is not a leg, so a run still
  drives all three. NFDR QC-82 forbids a leg being dropped for the machine, and its walk fails on a
  skip or xfail keyed to a browser or a leg; a test that never asks for a browser is neither. FDR
  PD-8 says the tests that drive no browser still run when a browser cannot start, which the
  corrected sentence keeps true. ADR-0009 § Decision line 37 carries the same sentence, and the PM
  has already raised it on the architecture companion as § 3.2 (`architecture_open_issues.md`),
  where the Principal Architect decides it; I opened nothing there, and the two items say the same
  thing. The station the work sits under, `2026-11-22_carried-e2e-through-browsers`, already states
  in its bar 3 that `test_start_command.py`'s test is listed once with no browser id, so the SDD
  catches up with the route rather than the route moving.

  *Check 4, the failure paths.* Empty: a `tests/e2e/` with no browser-free test leaves the sentence
  true and vacuous. Absent: a leg whose browser cannot start fails every test that asked for it and
  does not skip, and the browser-free tests still run and pass; TS-1's sentence on that is unchanged.
  Stale: a later test that drives no browser falls under the sentence as written. Concurrent and
  refused do not reach a sentence about collection.

  I was not close to another verdict. "Confirmed" alone would have left TO-8 and the term unsaid;
  "overridden" would overstate what moved, since the draft's distinction stands as it was.

## Left for the owner

None this run.

## Skipped

None this run. The companion holds one item, 5.1, and its slot was at its placeholder when the run
began; no slot was already filled and no item is addressed to another actor.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd tracker18`
