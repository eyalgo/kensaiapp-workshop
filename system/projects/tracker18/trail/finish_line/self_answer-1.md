# Self-answer report — finish_line.md

## Header

- **Companion:** system/projects/tracker18/finish_line_open_issues.md
- **Document:** system/projects/tracker18/finish_line.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:** Docker Hub's tag list for `selenium/standalone-edge`, read on 2026-11-20. Its
  five most recently updated tags (`dev`, `beta`, `nightly`, `156.0-20261101` and
  `156.0-edgedriver-156.0-20261101`) are each published for amd64 Linux only, and none carries an
  arm64 image. This matches the measurement ADR-0008 records under *Alternatives ruled out*.

## Items worked

### 2.1 — Every automated check passes in three supported browsers, not four: Chrome, Firefox and, on a Mac, Safari

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** The draft's new text for the paragraph *Where each bar is checked* is right, and it is
  right for the reasons it gives.
  1. *Whose call.* The finish line is the CPO's document, and the edit lands in it, so the item is
     answered here. It is not left for the owner because the owner has already made the call. On
     2026-11-20 they ruled that Edge is dropped if its image does not set up without trouble on an
     Apple-silicon Mac (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1). They then
     confirmed the PRD's change with "If edge is too complicated to set-up, then we won't use it"
     (`products/tracker18/docs/trail/prd/cycle-4.md` § 4.1). What is left is to make this paragraph
     match, and that commits nothing new to anyone.
  2. *Is the draft sound.* The paragraph restates the PRD and cites two of its sections, and both
     have moved. The PRD is Settled at version 4. Its § Success Metrics now says every automated
     check "passes in each of the three supported browsers". Its § UX Notes, *Where people use it*,
     names "Chrome, Firefox and Safari" and says "Safari is supported where the machine is a Mac". Its
     § Out of Scope now lists Edge. The finish line still names four browsers and Edge, so it
     contradicts the document it says it restates. The proposed wording follows the PRD and keeps
     the paragraph's citations as they are.
  3. *Does it contradict anything settled.* No. The SRS at version 4 (NFR-13, RN-22), the SDD at
     version 4 and the FDR at version 3 (R-138, PD-9, RN-18) all name Chrome, Firefox and, on a Mac,
     Safari. No end-to-end leg in the SDD or in ADR-0008 drives Edge, so the current four-browser
     bar could never pass, which is the draft's strongest point. The PRD lets the owner make their
     own calls "in any one of the three". The draft's "any one of the supported browsers the
     machine has" says the same thing, because the PRD supports Safari only where the machine is a
     Mac. It does not narrow what the PRD allows. ADR-0008 still reads Proposed. That does not
     unsettle this answer, because the finish line takes its browsers from the PRD, which is
     Settled. The measurement the ruling rests on was re-read at its source today: Microsoft's Edge
     image is still published for amd64 Linux only (§ Header).
  4. *The cases the main path misses.* On a machine that is not a Mac there is no Safari leg
     (ADR-0008, Decision), and the draft says the bar is met in Chrome and Firefox there. A Safari
     leg whose driver is not turned on fails rather than skipping (ADR-0008, Decision), so on a Mac
     the bar is not met until all three legs pass. The words "at the release of each that is current
     on the day of the check" stay, so a browser release that moves on does not leave the bar
     passed on an old one. Nothing in the terminus itself moves: the four bars, the owner's
     run-through and *What this finish line does not require* are unchanged.
  I came close to *confirmed with addition*, because the draft's wording for the owner's own calls
  differs from the PRD's "any one of the three". I kept *confirmed* because the two mean the same
  thing once the PRD's Mac condition is read with them, and the draft gives that reason itself.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **system/projects/tracker18/finish_line.md** — `<CORE>/launchers/skill/launcher.sh project-finish-line tracker18`
