# Self-answer report — SRS.md

## Header

- **Companion:** `products/ka-desk/docs/SRS_open_issues.md`
- **Document:** `products/ka-desk/docs/SRS.md`, version 2
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:**
  - The shared core's journey server, `mcp/kensai_mcp/entrypoints/kensaiapp/server.py` in the pinned
    core, its module description and its description of `read_change_step` and `read_walk_states`,
    read 2026-12-03. It reads the journey, the steps a change walk waits on and where each walk
    stands. Nothing in it gives a stopped step's question to the owner, a choice only the owner
    makes, or a definition document whose questions wait. "Waits on a step" there means a step the
    walk has still to run, not something waiting on the owner. So what waits on the owner is still
    on the PRD's gate list, and the second addition to item 2.1 rests on this.

## Items worked

### 2.1 — The header reads "No journey yet" or "Not read yet" when none of its three states is true

- **Bucket:** 2. Choices to confirm — the CTO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The two words are right, and two cases are added to them: an old reading, and a journey
  server that does not give what waits.

  **Check 1, the seat.** The change lands in this SRS, in FR-32 and AC-21, so it is this document's
  item. It commits nothing to a person, money or a risk. The words themselves are the experience
  document's, and a stand-in has already confirmed them there (`UXD_open_issues.md` § 2.4). The
  question here is whether the SRS's rule agrees with the PRD and the UXD. That is this document's
  consistency, so I answered it in the owner's seat. I can name no ground I cannot see. The approved
  look draws only the three states it shows, so the two words depart from nothing in it.

  **Check 2, the draft.** The draft holds. FR-32 reads "Resting" whenever nothing waits and no walk
  runs. A project with no journey meets that test, but the PRD has the screen say it has no journey
  yet (PRD § UX Notes, *A project with no journey*; FR-31). A project ka-desk has not read meets it
  too, and "Resting" would claim that nothing waits and nothing runs when ka-desk cannot know. The PRD
  wants a screen that tells the truth about the disk (PRD § Goals). The draft then left one case open:
  "This round may state it or leave it." That part of the draft decides nothing, so I decided it, under
  check 4.

  **Check 3, the settled record.** The PRD's header sentence lists the three words of its three
  reference screens (PRD § UX Notes, *The header*). It is not a closed list of states, and its own
  no-journey state supports the first new word, so the PRD needs no change. FR-29 already bars a part
  from reading as empty when the server cannot give it. The header is held to the same truth, and the
  second addition below follows from that. The FDR's R-26 carries the same "else Resting" rule, and
  its own item (`fdr_open_issues.md` § 2.1) asks for the same change.

  **Check 4, the failure paths.**
  - *Stale.* The draft says "Not read yet" for a project the server has not given since it opened.
    When the server stops after a reading, FR-53 keeps that reading on screen, marked old, and the
    UXD's UX-S2 keeps the header's word with "old" beside it. So the header keeps the old reading's
    word, marked old, and never falls back to "Not read yet". The draft's sentence implied this
    without saying it. I added it so AC-21 can test it.
  - *Absent.* With no reading at all and the server unreachable, the header reads "Not read yet"
    and the body says the server cannot be reached (FR-53). Nothing new is needed.
  - *Absent, gated.* The draft took the case of a server that does not give what waits to reach only
    builds made before the gate. It does not. ka-desk offers each gated part by what the running
    server gives (NFR-16), and each instance's KensaiApp core runs its own journey server. So a
    released ka-desk meets this case wherever an instance's core is older than the gate. AC-18 tests
    ka-desk against a server lacking each gated capability in turn. In that test, Part 1 says what
    waits cannot be shown yet (FR-29), and the header above it would read "Resting". The screen
    would contradict itself in a state the SRS tests. So I stated the case. While the journey server
    does not give what waits on the owner, the header never reads "Resting". It reads "Walk running"
    when a walk runs, because that much the server does give. Otherwise it says the project's state
    cannot be shown yet, as FR-29 has a part say. The exact words are the UXD's, as the "cannot be
    shown yet" words of UX-I10 are.
  - *Empty.* A project whose journey holds nothing that waits or runs reads "Resting", which is
    true.
  - *Concurrent.* A reading of another project that lands after the owner switches belongs to that
    project (DR-4 holds a reading for one project), so the header reads "Not read yet" until a
    reading of the open project lands.

  **What would have tipped it.** I came close to leaving the gated case unstated, as the UXD's
  stand-in did (`trail/uxd/self_answer-1.md` § 2.4). What tipped it is AC-18. Without it the case
  would be a build-time gap. With it, the contradiction is something the SRS's own test would show.

  **What it owes the other documents.** The UXD's UX-S2 and UX-I17 need the gated case too, so this
  run appended an item to the UXD's open-issues file. The FDR's item 2.1 asked R-26 for the two words
  only, so this run revised its reasoning to carry both additions. Its slot stays open. Both are
  under § Companions opened.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

- **products/ka-desk/docs/UXD_open_issues.md** — **appended** — companion to `UXD.md`, item 2.7, landed in commit `4e54de85`
- **products/ka-desk/docs/fdr_open_issues.md** — **updated** — companion to `fdr.md`, item `2.1`, which previously read: its drafted text proposed only the two sentences, "No journey yet" and "Not read yet", with D-2 recording "the two words"; its rationale ended "One case neither word covers: before the server gives what waits, which is on the PRD's gate list, "Resting" claims that nothing waits when ka-desk cannot know. The first release that meets the PRD comes after that gate, so the case reaches only builds made before it."; and its override line read "the header reads "Resting" in both cases", landed in commit `a29ed3dd`

## Launchers owed

- **products/ka-desk/docs/SRS.md** — `<CORE>/launchers/skill/launcher.sh product-srs ka-desk`
- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk UXD`
- **products/ka-desk/docs/fdr.md** — `<CORE>/launchers/companion-self-answer/launcher.sh ka-desk FDR`
