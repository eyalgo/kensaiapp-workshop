# Self-answer report — finish_line.md

## Header

- **Companion:** system/projects/tracker18/finish_line_open_issues.md
- **Document:** system/projects/tracker18/finish_line.md
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.4.0
- **Date:** 2026-11-23
- **Sources re-read:** Playwright's browsers page (`https://playwright.dev/docs/browsers`), read on
  2026-11-23. It says Playwright's WebKit "is derived from the latest WebKit main branch sources,
  often before these updates are incorporated into Apple Safari", that "each version of Playwright
  needs specific versions of browser binaries to operate", and that it "doesn't work with the
  branded version of Safari". It names Linux and macOS for WebKit. So headless WebKit's version is
  set by the browser-engine library, not by an Apple release.

## Items worked

### 2.1 — Every automated check runs in Chrome, Firefox and headless WebKit, not in the released Safari

- **Bucket:** 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The proposed text is right, and the paragraph should take it with one sentence the PRD
  now holds and the draft does not.
  1. *Whose call.* The finish line is the CPO's document, and the edit lands in its paragraph
     *Where each bar is checked*, so the item is answered here. It is not left for the owner because
     the owner has already ruled. On 2026-11-23 they said "Use WebKit." That ruling is quoted in
     `products/tracker18/docs/trail/prd/cycle-5.md` § 4.1, after being told what it reverses. What is
     left is to make this paragraph match the PRD it restates. That commits nothing new to anyone.
  2. *Is the draft sound.* Yes, and the draft names its own condition: its wording "should follow
     whatever the PRD's fold of its item 4.1 settles on". That fold has now happened. The PRD is
     Settled at version 5. Its § Success Metrics (lines 88–93) says a check passes in Chrome and in
     Firefox "at the release of each that is current on the day the bar is checked", and "also
     passes in headless WebKit". It says "Headless WebKit stands in for the released Safari, so the
     automated checks do not show what only the released Safari does", and that the owner's own
     calls may be made in any of the three "the released Safari included". The draft matches all of
     this except the limit sentence. Without that sentence the finish line reads as if passing in
     headless WebKit showed that tracker18 works in Safari, and the PRD says it does not. So that
     sentence is the addition. The PRD's § Out of Scope also now carries *Automated checks in the
     released Safari*, and cycle-5 § 4.1 is the record of the change. The paragraph cites the record
     of its Edge change the same way, so it should cite this one too.
  3. *Does it contradict anything settled.* Not with the PRD at version 5. The draft left one case
     open: whether "current on the day of the check" applies to headless WebKit. The PRD settles it
     by attaching no release clause to WebKit, and the finish line should do the same. The source
     agrees. Playwright's own page says its WebKit is built from WebKit's main branch, not from a
     Safari release, and that each Playwright version needs its own browser builds. So WebKit has no
     "release current on the day" that could be checked. The SRS, SDD, FDR and architecture still
     name the released Safari, and each has its own open item raised by the PM. They are not this
     document's inputs and this answer does not rest on them.
  4. *The cases the main path misses.* On a machine that is not a Mac, the old text had no Safari
     leg. The PRD's new text puts no Mac condition on the WebKit leg, and Playwright's page names
     Linux as well as macOS for WebKit. So the WebKit leg runs on such a machine too, and the
     proposed text says so by not limiting it. Safari stays supported only on a Mac, as the PRD's
     § UX Notes, *Where people use it*, says. That case is covered. One case stays uncovered, and I
     name it: headless WebKit's version moves with the library the product pins, not with Safari, so
     a pass can lag or lead what Safari users get. That is the trade the owner accepted, and the
     limit sentence is what states it. The terminus itself does not move: the four bars, the owner's
     run-through and *What this finish line does not require* are unchanged.
  I came close to *confirmed*. What tipped it is that the limit sentence changes what the bar claims,
  not just how it reads.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **system/projects/tracker18/finish_line.md** — `<CORE>/launchers/skill/launcher.sh project-finish-line tracker18`
