# Self-answer report — SRS.md

## Header

- **Companion:** products/tracker18/docs/SRS_open_issues.md
- **Document:** products/tracker18/docs/SRS.md, version 3
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:** Two outside claims the answer rests on. Both were re-read at the source on
  2026-11-20, and both agree with the record.
  - *Edge's Selenium image is published for amd64 only.* Docker Hub's tag record for
    `selenium/standalone-edge:latest` lists one platform, linux/amd64, last pushed 2026-11-05. ADR-0008
    rests its reason for dropping Edge on this.
  - *Microsoft publishes no Edge for arm64 Linux.* In Microsoft's Edge package repository, the stable
    arm64 package index is empty (0 bytes). The amd64 index lists 207 `microsoft-edge-stable` entries.

## Items worked

### 3.1 — NFR-11 and NFR-13 still name Edge and the machine's installed browsers

- **Bucket:** 3. Raised from downstream — an item from a seat that did not write the SRS
- **Verdict:** confirmed with addition
- **Why:** The item's proposal is taken: the SRS narrows to Chrome, Firefox and, on a Mac, Safari. The
  fold does not wait for the PRD, and the answer reaches four places the item names loosely or not at
  all.

  1. **Whose it is (check 1).** It is this document's, so the answer is this seat's. Every edit lands
     in the SRS. The owner has already made the one call that carries risk: their ruling of 2026-11-20
     drops Edge from the suite and from the supported browsers if its image does not set up on
     Apple-silicon Macs (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1, part 3).
     ADR-0008 measured that it does not, and I re-read both sources today (above). What remains is
     keeping the SRS true to that ruling. I can name no ground I cannot see.
  2. **The draft (check 2).** The item has an *Answer* slot and no confirm-or-override slot. Its *If a
     document has to be written* field ("these requirements narrow to three browsers, through
     `product-srs`") is a lean, so I weighed it as a draft. It holds. Three parts of the item's text
     are wrong. I report them here and did not edit them:
     - It says ADR-0008 "records it", meaning the image design. ADR-0008 on disk is Proposed, and its
       Decision still names Selenium's published images. The built-image design is the architecture
       companion's § 1.1 answer, which has not been folded yet. Edge's removal is recorded as the item
       says.
     - It says FR-44 "names what the test setup fetches". FR-44 does not. Its second line names the
       browsers, what each needs and the Safari leg. The change FR-44 actually owes is point 4 below.
     - It says § 1.1 "may move SRS NFR-11's reading of 'current'". § 1.1 is now answered, and it moves
       nothing (check 3).

     The additions: the trace tags that call the PRD's paragraph "the four-browser paragraph"; the line
     in FR-44 about bringing browsers current; a replacement for § 5.3's setup sentence, which says
     what is true now and where C-8 stops; and removing the first Open Question rather than only
     noting it.
  3. **Fold now, not after the PRD (check 3).** The item says the PRD narrows first, and the PRD's
     item 4.1 is still unanswered. I treated that order as a habit, not a dependency. The test is
     whether the SRS can be worded correctly without the PRD's new wording, and it can. The content
     comes from the owner's ruling. The SRS header lets a revision trace to "an owner answer/directive"
     as well as to a PRD change. The SDD at version 4 and the FDR's answer (`products/tracker18/docs/trail/fdr/self_answer-2.md`
     § 3.1, point 3) already narrowed on the same ground. Waiting would leave the SRS as the one
     settled document still promising Edge, and the SDD and FDR built on it already say otherwise. I
     was close to "fold after the PRD". It would have tipped if an SRS line could only be worded once
     the PRD's sentence was known. None can: NFR-13 restates a three-name list.

     Other checks against what is already settled:
     - **NFR-11's "current".** The owner confirmed it as it reads (`cycle-1.md` § 2.6). The
       architecture answer (§ 1.1, (c)) and SDD RT-4 meet it as it reads: an image is current on the
       day it is built, and the run's release line shows it when it is not. So "current" does not move.
     - **C-8.** It fixes declared dependencies. Under ADR-0005 the browsers were the operator's
       installs, and C-8 never reached them. Now a setup step the product ships fetches them, so a
       reader could take C-8 to cover them. § 5.3 has to say it does not, and why: NFR-11 asks for the
       current release. The SDD says the same (RT-4), and the base image's exact tag stays under C-8.
     - **C-2.** Nothing at setup asks for an account. The SDD's runtime condition says so, and the
       vendors' repositories are public.
     - **C-7.** The image build is test setup. It is not on the three-command path to the tracker open
       in a browser, so C-7 does not move.
     - **NFR-16.** It says "each supported browser" and has no count, so only its trace tag moves.
     - **The second Open Question** (which screens "every screen" covers) does not mention browsers,
       so it stays.
  4. **Failure paths (check 4).**
     - *Empty:* on a fresh machine nothing is built, the Chrome and Firefox legs fail naming the build
       command (SDD TS-1), and FR-44's instructions give it.
     - *Absent:* with no container runtime, those legs fail and the tracker still runs. A machine with
       the network off cannot build, so the build has to happen before the network-off pass. NFR-11's
       "passes again with the network turned off" holds because the built images are already on the
       machine.
     - *Stale:* an image built before the vendor's latest release drives an older browser. The release
       line names it, and FR-44's added line tells the operator to rebuild.
     - *Refused:* an operator who uses tracker18 in Edge gets no promise that it works. That is the
       owner's ruling, taken as it stands.
     - *Stale, at the vendor:* if Microsoft later publishes an arm64 Linux Edge, the ruling's condition
       could pass. The new review note says Edge returns only through a new change starting at the
       PRD, so the SRS does not quietly re-widen.
     - *Concurrent:* two copies on one machine share the built images. That is the SDD's, and no SRS
       line needs it.

     One case is named and left uncovered on purpose. How a test reaches the container runtime is the
     architecture companion's § 1.2, still the owner's. If they pick its option (c), the operator
     starts the browser containers by hand, and FR-44 may owe one more line. That reaches the SRS as a
     new item when § 1.2 is answered. It does not hold this item back, and the item says Edge's removal
     does not wait on it.
  5. **Not a widening.** The item is raised from downstream. It corrects statements made false by a
     ruling and a measurement, the four-browser list and "installed on the machine", so it is a
     correction. FR-44's added line replaces guidance that went stale with the change. It is not a new
     form, and "not until it occurs" does not apply.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/SRS.md** — `<CORE>/launchers/skill/launcher.sh product-srs tracker18`
