# Self-answer report — FDR

## Header

- **Companion:** products/tracker18/docs/fdr_open_issues.md
- **Document:** products/tracker18/docs/fdr.md, version 2
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:** Three outside claims the answer below rests on, each re-read on 2026-11-20 by web
  search. All three agree with the record.
  - *Microsoft publishes Edge for Linux on amd64 only.* Arm's own install guide for Edge
    (learn.arm.com, install-guides/browsers/edge) says Edge is not available for Arm Linux. Edge's
    Linux repository entries are written for amd64, and Microsoft's community forum still carried
    requests for an arm64 Linux build in late 2025. This backs ADR-0008's reason for dropping Edge.
  - *Google publishes Chrome for arm64 Linux.* Google announced it in March 2026 and shipped it during
    2026, as an arm64 .deb and .rpm that add Google's package repository (The Register, 2026-03-13;
    OMG! Ubuntu, July 2026; Linuxiac). This backs the arm64 half of the new Linux bound.
  - *Mozilla's package repository serves Firefox for arm64 Linux.* packages.mozilla.org has served
    arm64 since April 2024 (Mozilla's Nightly blog, 2024-04-19), and current Debian guides set the
    repository's architecture to amd64 or arm64. One source says Mozilla gives the arm64 build weaker
    guarantees than the x86 build. That is a fact about the image build and moves no FDR rule.

## Items worked

### 3.1 — The setup instructions still have the operator install Edge and fetch browser drivers

- **Bucket:** 3. Raised from downstream — an item raised against the FDR after it settled
- **Verdict:** confirmed with addition
- **Why:** The item's proposal is taken. The fold makes the FDR's setup rules, its supported browsers
  and its Linux bound match the owner's ruling, ADR-0008 and the SDD at version 4. It also reaches four
  places the item did not list.

  1. **Whose it is (check 1).** The FDR is this seat's document, and every edit the item asks for lands
     in it. The owner has already made the call that carries risk: their ruling of 2026-11-20
     (`products/tracker18/docs/trail/architecture/cycle-12.md` § 3.1) drops Edge if its image does not
     set up on Apple-silicon Macs, and ADR-0008 measured that it does not. What is left is keeping this
     document consistent with that ruling, which is mine to answer. There are no grounds here I cannot
     see.
  2. **The draft, and the verdict (check 2).** This § 3 item has an *Answer* slot, not a
     confirm-or-override slot, but its *What it blocks* field says what the instructions owe instead.
     I treated that as the draft. It holds, and it is the SDD's design at version 4 (§ 4 RT-4: the
     instructions name the runtime, the build command, that the command is run again to bring a
     browser current, and that the run names each leg's release). It answers a smaller question than
     the document needs, though. *Where it shows* misses four places:
     - **PD-12**, which still says "each of the four supported browsers".
     - **PD-8**, whose Linux sentence points at R-200's vendor list.
     - **The Linux row of the Examples** (R-200, R-201), which still has the browsers installing
       through the package manager.
     - **R-201** itself. The item lists it, but the only change it implies is a withdrawal: SDD version 4
       dropped the administrator-rights sentence R-201 was derived from, and says nothing about
       administrator rights for the runtime. So R-201 goes and nothing replaces it.

     The answer in the slot covers all four. That is the addition.
  3. **Fold now, not after the SRS (check 3).** The item's *If a document has to be written* says the
     SRS and the SDD narrow first. The SDD has narrowed (version 4, Settled, commit `4318d936`). The
     SRS has not: it is Settled at version 3 and still names four browsers, and its own companion item
     3.1 is unanswered. Is that order a dependency or a habit? The test is whether the FDR can be
     written correctly without the SRS change, and it can. The content comes from the owner's ruling,
     which outranks every definition document (ADR-0008 § Traces to, and the SDD's RN-23 says the
     same). The FDR's own header lets a revision trace to "an owner answer or directive". Waiting
     would leave R-11, R-136, R-138 and R-141 telling a reader to fetch drivers and install Edge,
     which the SDD's design no longer supports. So it is a habit, and the fold goes ahead, with PD-9's
     trace naming NFR-13 as the ruling narrowed it. This is how the SDD handled the same gap. I was
     close to answering "fold after the SRS". What would have tipped it: an FDR rule that could only
     be worded once the SRS's own wording was known. None of the changed rules is like that.

     Other checks against the settled record:
     - Carried tracker17 rules hold no browser list, so the carry table only changes for the
       withdrawn IDs (checked tracker17's FDR for Edge, installs and drivers).
     - **R-142** still holds, because the built images are already on the machine when the network is
       off (SDD § 4 TS-1).
     - **PD-9**'s "current on the day a check runs" stays, because the owner confirmed NFR-11 as it
       reads (`products/tracker18/docs/trail/srs/cycle-1.md` § 2.6). The new R-203 is how a run meets
       it: rebuild before the run.
     - The FDR's previous self-answer report (§ 2.3) and RN-16 built the Linux bound from the vendors'
       lists. That bound is replaced here, not contradicted: its source in the SDD moved.
  4. **Failure paths (check 4).**
     - *Empty:* on a fresh machine no image is built, and the leg fails, naming the build command
       (SDD § 4 TS-1). The new R-202 makes the instructions give that command.
     - *Absent:* with no container runtime, the Chrome and Firefox legs fail, naming the install step
       (SDD § 11 R-6). R-138 names the runtime as the prerequisite, and PD-8 keeps the tracker and the
       tests that drive no browser running on a Linux without one.
     - *Stale:* an image built before the vendor's latest release drives an older browser. The run
       names it (PD-12), and R-203 tells the operator to build again. The added Example row shows it.
     - *Refused:* a build whose network or signature check fails leaves the previous image in place
       (SDD § 4 RT-4). That is the design's, and no FDR rule needs it.
     - *Concurrent:* a rebuild during a run is the design's too.

     Two cases are named and left uncovered on purpose. First, whether installing a container runtime
     on Linux asks for administrator rights: the SDD no longer says, so the FDR states nothing. Second,
     whatever the architecture companion's § 1.2 decides about how the suite reaches the runtime. Its
     option (c), where the operator starts the browser containers by hand, would add a step to the
     instructions. That reaches the FDR as a new item when § 1.2 is answered. It does not hold this
     item back, and the item itself says Edge's removal does not wait on it.
  5. **Not a widening without an occurrence.** The item is raised from downstream, and the new rules
     R-202 and R-203 state things the FDR does not state today. But they replace rules made false (R-11,
     R-136, R-138) by an upstream change that has happened, ADR-0008 and SDD version 4. That is a
     correction, and the occurrence is the owner's ruling and the measurement of 2026-11-20.
  6. **Found while reading the SRS.** The SRS companion's item 3.1, which narrows the SRS to three
     browsers, lists where the SRS shows four. It misses § 5.3's *At setup* line, which says the four
     browsers are installed on the machine. That line is now false, and it says nothing about the
     image build's fetch from the vendors. The item also misses § 8's second rule, AC-32 and RN-11.
     I added those places to that item's *Where it shows* field and left its answer slot open (below,
     *Companions opened*).

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/tracker18/docs/SRS_open_issues.md** — **updated** — companion to `SRS.md`, item `3.1`,
  which previously read `Where it shows: SRS.md § 4.6 NFR-11 ("each of the four browsers NFR-13 names"), § 4.7 NFR-13 (the supported browsers), § 8's first and third rules and AC-2 ("each of the four browsers"), FR-44 where it names what the test setup fetches, and § Open Questions, the first item, which ADR-0008 now answers for Edge on a Mac.`,
  landed in commit `af785001`

## Launchers owed

- **products/tracker18/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr tracker18`
- **products/tracker18/docs/SRS.md** — `<CORE>/launchers/companion-self-answer/launcher.sh tracker18 SRS`
