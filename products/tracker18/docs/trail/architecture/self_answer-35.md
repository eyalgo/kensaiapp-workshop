# Self-answer report — products/tracker18/docs/adr/ and products/tracker18/docs/nfdr.md

## Header

- **Companion:** products/tracker18/docs/architecture_open_issues.md
- **Document:** products/tracker18/docs/adr/ (ADR-0009 Accepted, ADR-0005 and ADR-0008 Superseded) and products/tracker18/docs/nfdr.md, version 27
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-11-24
- **Sources re-read:** None. No answer rests on a source outside this repository. The answer rests on
  `nfdr.md` version 27 (its header, the carry rule, § 7 QC-82 and RN-36), `CONTENT.md` version 4 (its
  § Scope and § Message patterns, *The end-to-end run's lines*, and RN-17 and RN-18), UXD UX-S12, SRS
  NFR-11, the twenty-third companion's answered items (`products/tracker18/docs/trail/architecture/cycle-23.md`
  §§ 3.1 and 3.2), and `tests/e2e/releases.py`, which prints the release line today. The rest of
  `nfdr.md` was read through its headings and RN-36, not line by line. Its other entries do not
  touch the end-to-end run's lines.

## Items worked

### 3.1 — QC-82 has each leg's release line print its number of launches, and CONTENT's release line has no place for it

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write these records
- **Verdict:** raised upstream
- **Why:** QC-82 stands, and `CONTENT.md`'s release line is owed a place for the count. That change
  is carried on `products/tracker18/docs/CONTENT_open_issues.md` item 2.1, a choice to confirm with
  its slot left for the next round. The item's supporting text is accurate. Every quotation it gives
  of QC-82, of CONTENT's *The release line* and of RN-36 matches the files, and
  `tests/e2e/releases.py` prints exactly CONTENT's shape (`LINE_SHAPE = "{browser} release: {version}"`).
  The two documents do contradict each other, and the item fairly offers both ways out.
  - **Check 1, the seat.** The question is a technical one about this document's consistency with
    another document, not a call about what the product does for its user, and nobody's taste or
    commitment rides on it. So it is not the owner's. Of the two ways out, the edit that clears the
    block lands in `CONTENT.md`, which is the Content Manager's, because the constraint set says only
    what a line of the end-to-end run names and `CONTENT.md` writes its words (`nfdr.md` RN-36,
    "this document sets only what the line names"). Hence *raised upstream*. The answer also gives
    this document's fold one clarification, below, so I was close to *answered*. What tipped it is
    that without the CONTENT change the harness still cannot be built, and with it the NFDR change
    is only a sharper sentence.
  - **Check 2, the question.** It is one question, which of the two documents moves, and its two
    halves cannot be separated. The CONTENT half exists only because the NFDR keeps the count, so
    the item does not split. On the merits, the count belongs on the release line. QC-82 allows a
    relaunch so that a fault which a fresh launch clears does not fail the leg. The cost of that is
    a pass that hides the fault, and the count on the leg's line is what keeps it visible to the
    person checking the Works bar. A passing leg prints one line, its release line (CONTENT, *The
    release line*; UX-S12, "One release line per browser that started"), so that is the only place
    the count can sit without adding a line. A separate count line would break QC-82's "one line
    per leg naming what it drove". It would also be a line none of UX-S12's three forms covers, so
    `CONTENT.md`'s § Scope would leave it ungoverned. That gets round the standard instead of
    meeting it.
  - **Check 3, the settled record.** Keeping the count contradicts nothing settled apart from the
    one formula the item names. The count does not make the line claim that a release is current,
    which is what CONTENT's formula forbids. It adds a fact to UX-S12's release-line form and adds
    no new form, so neither UX-S12 nor CONTENT's § Scope is broken. Whether UX-S12 wants a word
    for it is left to the Content Manager in item 2.1. SRS NFR-11 asks that each run name what it
    drove, and the count is part of that. My answer agrees with the twenty-third round's answer
    (`cycle-23.md` § 3.1, "the run's line for the leg prints it"), which this item does not reopen.
  - **Check 4, the failure paths.** QC-82's "the leg's line" did not say which line a leg prints
    when it does not start. CONTENT and UX-S12 give such a leg no release line, so the harness
    test's "a leg's line lacks its number of launches" had no line to read. My answer covers each
    case. **Empty:** a leg launched once, the ordinary case in every Chrome and Firefox run, still
    prints its count, 1, so the harness test checks every started leg and a reader can tell one
    launch from an uncounted one. **Absent:** a browser whose start press missed on every launch
    names the number of launches on its failure line, beside the fault, the version and the
    library's release that QC-82 already names. That fits CONTENT's *A browser that did not start*
    form as written, because the misses are the cause the run established. A browser that failed
    before any press, with no image or no build, prints no count. **Concurrent:** the count is per
    leg per run and is taken at the leg's start. No test is run again (QC-82), so no test adds to
    it. How the harness keeps it beside `ReleaseLines`, which keeps a browser's first record, is
    the change design's. **Stale** and **Refused** reach nothing here. The relaunch limit itself
    stays the change design's to set, as RN-36 says.
  - **What the fold is asked to do.** Keep QC-82's rule. Make its words say which line is the
    leg's line in each case above, make its *verified by* harness test read the count from those
    two lines only, and let § 10's QC-82 row follow. No record moves. ADR-0009 is Accepted and no
    decision in it changes.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/tracker18/docs/CONTENT_open_issues.md** — **opened** — companion to `CONTENT.md`, landed in commit `47b8cfa7`

## Launchers owed

- **products/tracker18/docs/adr/ and products/tracker18/docs/nfdr.md** — `<CORE>/launchers/skill/launcher.sh product-architecture tracker18`
- **products/tracker18/docs/CONTENT.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 CONTENT`
