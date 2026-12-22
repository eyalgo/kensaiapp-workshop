# Self-answer report — fdr.md

## Header

- **Companion:** `products/ka-desk/docs/fdr_open_issues.md`
- **Document:** `products/ka-desk/docs/fdr.md`, version 9
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:** None. No answer this run gave rests on a source outside this repository. The
  second addition to item 2.1 holds whether or not the journey server gives what waits today, so the
  server's own list of tools was not re-read.

## Items worked

### 2.1 — The header reads "No journey yet" or "Not read yet" when none of its three states is true

- **Bucket:** 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft holds. R-26 reads "Resting" whenever nothing waits and no walk runs, but in
  three cases ka-desk either knows that is false or cannot know it is true. A project with no journey
  is not resting: the PRD has the screen say it has no journey yet (PRD § UX Notes, *A project with no
  journey*; R-24). A project never read cannot be known to be resting. And while the journey server
  does not give what waits, "Resting" would sit above a part that says what waits cannot be shown yet
  (R-21), so the screen would contradict itself. The FDR's inputs already settled this: the SRS, which
  is an FDR input and is `Settled` at version 3, states all three cases in FR-32 and tests them in
  AC-21. The UXD, which is not an FDR input, states the same in UX-I17 and UX-S2. An FDR that kept
  "Resting" would contradict the SRS it is written from. Check 1: the change lands in this FDR, and
  binds only its agreement with its inputs and its own R-21 and R-24, so it is this seat's to answer.
  No person, money or risk turns on it. I can name no ground I cannot see. The PRD's header sentence
  names the words of the approved look's three reference screens. It is not a closed list of states,
  and the SRS reads it the same way (SRS RN-23).

  Three additions, each a gap in the draft rather than a disagreement with it:

  1. **The order.** The draft adds two words but does not say where they sit against
     "<n> waiting on you". The SRS's FR-32 does: "Not read yet" first, then "No journey yet", then
     R-26's three. "No journey yet" comes before the count because R-24 puts the no-journey statement
     in place of the five parts, so no waiting part is on screen. If the FDR does not state the order,
     it is left vague where the SRS is exact.
  2. **The server gives some kinds of waiting item and not others** (check 4, the *absent* case taken
     part way). The draft speaks of the server not giving "what waits", which reads as all or
     nothing. R-27 counts four kinds, and the PRD's gate list names them separately, so the server may
     give some before others. The SRS's RN-23 reads "what waits" as every kind it counts. The UXD
     settled the partial case on its own companion: the count counts the kinds given, and with none
     of those waiting the header reads "Walk running" or says the state cannot be shown yet, never
     "Resting" while any kind is not given (`UXD_open_issues.md` § 2.10, a stand-in's answer). The
     FDR takes the same rule. A gone walk does not break it. When the server gives no check of a
     walk's launches, a walk that reads as running shows as running (R-68, RN-11), so the header
     reads "Walk running". With no walk reading as running, there is no walk that could be gone.
  3. **The real reason, and the trace.** The rationale leans in part on the PRD's goal "The screen
     tells the truth about the disk". That goal is about a change on disk showing up within seconds
     (PRD § Goals), and it carries little weight here. The grounds that carry it are R-21 (a part
     ka-desk cannot know never reads as empty, owner-confirmed, D-3), R-24, and the PRD's goal "What
     waits on the owner is never missed". D-2 should record the new cases as the stand-in's answer and
     not the owner's, as the SRS's RN-23 does, because no owner has ruled on these words.

  Check 4, the other paths. *Absent*: when the server cannot be reached from the start, there is no
  reading, so the header reads "Not read yet" beside R-50's notice. *Stale*: with an old reading, the
  header keeps that reading's word marked old and does not fall back to "Not read yet", as the draft
  says. *Concurrent*: when the server starts giving a kind while ka-desk runs, the header's word
  changes, and that is a change of state under R-57 and R-61, with no new rule needed. **One case is
  not covered, and I name it rather than extend the answer:** a project with no journey whose
  definition document waits. R-24 shows the no-journey statement in place of the five parts, so the
  header reads "No journey yet" and the waiting document is not shown, against R-31. That tension is
  between R-24 and R-31 and was there before this item. The SRS settled the header's side of it the
  same way. I did not raise it, because no item or record cites such a project. In this instance a
  project's definition is walked as a seed, so its documents wait inside a journey. If one occurs, it
  belongs on R-24.

  What would have tipped me to override: if the PRD's header sentence were a closed list of three
  states. It is not. It gives the words of three reference screens, in brackets.

## Left for the owner

None this run.

## Skipped

None this run.

## Raised on this document

### 2.2 — The FDR has not read the PRD's version 6: PD-7 and R-44 fall short of it

- **What the document is owed:** PD-7 to say the UXD states the experience and the design language
  the visual call, both from the approved look and neither departing without the owner's word. R-44
  to bar the move between the press and the server first reporting its run. The `Inputs read:` line to
  name the PRD's version 6.
- **Why it is worth a cycle:** *Something upstream moved and it has not seen it*, and *a fact in it is
  now false* (prompt § *The items are not the whole of what a document is owed*). The FDR's
  `Inputs read:` line names the PRD's version 5. The PRD is at version 6 (`PRD.md` lines 3 and 5).
  Version 6 removed the PRD's sentence that the approved look is the experience's statement
  (`trail/prd/cycle-6.md` § 2.1). PD-7 still states it, which is now false: the card's
  `Definition:` is `full` and the UXD exists. Version 6 also states that a move is not offered
  between the press and the server first reporting its run (PRD § UX Notes, *A move was asked for*;
  `trail/prd/cycle-6.md` § 2.2). R-44's text allows a second press in that window, and only RN-20
  says it must not. The rest of version 6 the FDR already holds. Raised as one item, as the skill
  asks. Not raised: the PRD's own companion holds an answered item, 2.1, that will change how the
  owner's own launchers are worded. Once the PRD folds it, the FDR's R-40 and R-42 will owe the same
  change. It has not reached the PRD yet, so nothing in the FDR is false because of it today.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr ka-desk`
