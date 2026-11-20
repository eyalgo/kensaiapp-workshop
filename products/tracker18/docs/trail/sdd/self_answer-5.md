# Self-answer report — SDD

## Header

- **Companion:** products/tracker18/docs/SDD_open_issues.md
- **Document:** products/tracker18/docs/SDD.md, version 5
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:** None. Every claim the one answer rests on is inside this repository: the PRD at version 4, the SRS at version 4, the owner's ruling in the architecture trail, and the SDD itself. No vendor page or outside reference bears on whether a citation reads as the bullet says.

## Items worked

### 2.1 — § 1's browser bullet says the SRS still names four browsers and the PRD narrows on its companion, and neither is so now

- **Bucket:** 2. Choices to confirm — a best-effort answer was drafted; confirm or override
- **Verdict:** confirmed
- **Why:** **The redrafted bullet is taken as the CTO wrote it.** Every citation in it reads as the draft says it reads, checked on 2026-11-20, and the change is a citation catching up with a call the owner already made.

  1. **Check 1 — whose it is.** The item carries `Seat: cpo`, and the three tests agree. Where the edit lands: SDD § 1, which is the CPO's by § *Who decides what* (`SDD.md` line 78). What it commits: this document's agreement with the PRD and the SRS as they stand. The supported browsers were the owner's ruling of 2026-11-20 (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1), folded into the PRD at version 4 (`products/tracker18/docs/trail/prd/cycle-4.md` § 4.1) and the SRS at version 4 (`products/tracker18/docs/trail/srs/cycle-3.md` § 3.1). The answer binds no person, no outside party and no new risk. Grounds I cannot see: none. So the item is mine, in the owner's seat, and the slot takes the answer.
  2. **Check 2 — the draft.** One question, with one seat: does the bullet now cite the PRD and the SRS as they stand. I read each thing the two sentences cite. `PRD.md` lines 88 to 90, § Success Metrics, the supported-browsers paragraph: every automated check passes "in each of the three supported browsers (UX Notes), at the release of each that is current on the day the bar is checked". `PRD.md` lines 194 to 196, § UX Notes, *Where people use it*: "the current release of Chrome, Firefox and Safari", and "Safari is supported where the machine is a Mac". `PRD.md` lines 258 to 262, § Out of Scope: the *Edge* entry, "tracker18 does not support Edge, and no automated check runs in it". `SRS.md` lines 329 to 338, NFR-11: the end-to-end layer "runs in each of the browsers NFR-13 names", at the current release, with "the Safari leg runs where the machine is a Mac". `SRS.md` lines 346 to 352, NFR-13: "the current release of Chrome, Firefox and Safari", "Safari is supported where the machine is a Mac". `SRS.md` lines 362 to 366, NFR-16: "in each supported browser every function works and every automated check passes". `SRS.md` lines 717 to 718, RN-22: "Chrome, Firefox and, on a Mac, Safari, and Edge is not among them". The PRD's version line and the SRS's both read 4. `ls products/tracker18/docs/*_open_issues.md` printed `fdr_open_issues.md` and `SDD_open_issues.md`, so the companion the old bullet pointed at is gone, as the item says. The bullet's two sentences are on `SDD.md` lines 149 to 153, with the *awaiting the CPO* marker after them, and the two old sentences are not there. The item's supporting text is right in every particular I checked. The draft holds for the reason it gives.
  3. **Check 3 — what is settled.** The rest of the SDD says three browsers wherever it speaks in the present: § 2's forces 2 and 4 and its closing paragraph, § 4 RT-4 and TS-1, § 9 TO-3 and TO-8, § 11 R-1. The owner's ruling, the PRD and the SRS say the same. The UXD at version 3 is not cited by the bullet and nothing in it is touched. My own earlier answers: none this run. One thing I weighed and did not raise. SRS RN-22 says, in the present tense, that PRD § UX Notes "names Edge as well", which PRD version 4 no longer does. Its next sentences say the owner let the SRS narrow "without waiting for the PRD's own wording to change", so the sentence reads as the record of why the SRS moved first, the same genre the SDD's RN-23 keeps as history. I judged it a dated rationale and not a false fact a reader acts on, so I did not open an SRS companion for it. If you read it the other way, that is one sentence in `SRS.md` RN-22 and it is the CTO's.
  4. **Check 4 — the failure paths.** *Empty* and *concurrent* do not reach a citation. *Absent:* a Linux machine has no Safari leg (SDD § 4 RT-4, "There is no Safari leg on Linux"); the bullet's "with Safari where the machine is a Mac" covers it, and the lead words "in three browsers" sit beside that clause as the PRD's own version line does. *Stale:* the bullet names "version 4" of each document, which goes stale when either bumps. That is the SDD's own way of citing an input, as it cites tracker17's PRD "at version 9", and a `product-sdd` round re-reads its inputs' version lines on each run (the header's *Inputs read*). Named, not fixed. *Refused:* if Edge ever returns, SRS RN-22 says it "returns only through a new change that starts at the PRD", so the bullet would move on an upstream fold, which is the right path.
  5. **Where I was close to a different verdict.** Close to *confirmed with addition*: the bullet's first sentence cites PRD § Success Metrics for the three names, and that paragraph says "three supported browsers (UX Notes)" and leaves the names to § UX Notes, *Where people use it*. I did not add the citation. SRS NFR-13, which the same sentence cites, carries the three names and the Mac clause in full, and the PRD paragraph points at UX Notes itself, so a reader following the bullet reaches the names in one step either way. An addition is a case or a bound the draft missed, not a citation polished. If you want the UX Notes pointer in the bullet, override with that one clause and nothing else moves.

## Left for the owner

None this run.

## Skipped

None this run.

## Raised on this document

### 2.2 — § 11 R-5 and RN-12 still count four browser legs, and the design has three

- **What the document is owed:** § 11 R-5's *shows up as* clause says "the Safari leg failing where the other three pass", and RN-12 says the font check and the outbound check are "standard in all four browsers". With Chrome, Firefox and Safari there are two other legs and three browsers. Both counts move to three, or RN-12 marks its count as the record of version 1, as RN-4 does. The item carries `Seat: cto`, because § 11 and the review notes are the CTO's by § *Who decides what*.
- **Why it is worth a cycle:** *A fact in it is now false* (`prompts/rich.md` § The items are not the whole of what a document is owed), the strongest case, which needs no more than the measurement. Measured 2026-11-20: `grep -n -E 'all four|other three' products/tracker18/docs/SDD.md` prints line 1354 (R-5, "where the other three pass") and line 1571 (RN-12, "all four browsers"). The other old counts, in RN-4 and RN-21, each say in their own words that they record an earlier version, so they stand. R-5 is a live risk a reader of § 11 acts on. The slot stays at its placeholder: the reasoning is this run's, the decision is the next round's, in the CTO's seat.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd tracker18`
