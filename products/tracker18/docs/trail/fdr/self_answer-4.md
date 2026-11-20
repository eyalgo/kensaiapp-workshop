# Self-answer report — fdr.md

## Header

- **Companion:** `products/tracker18/docs/fdr_open_issues.md`
- **Document:** `products/tracker18/docs/fdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.3.1
- **Date:** 2026-11-20
- **Sources re-read:** None. The one answer rests only on records in this repository, each read at
  its own file: the PRD, the finish line and its trail, the SDD's header and the PRD's trail.

## Items worked

### 2.1 — RN-18 and the Inputs read line describe inputs that have since moved

- **Bucket:** 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** The draft is right, and right for the reason it gives: three things the FDR said about
  its inputs had become false, and version 4 makes them true again without moving a rule. Each
  claim was checked on disk, not taken from the item:
  - *The PRD companion is gone.* `products/tracker18/docs/PRD_open_issues.md` does not exist. Its
    § 4.1 is kept at `products/tracker18/docs/trail/prd/cycle-4.md` § 4.1, *"The supported browsers
    drop Edge"*. So RN-18's old wording, which named that file as "unanswered", sent a reader to
    nothing.
  - *The PRD is at version 4 and drops Edge.* `products/tracker18/docs/PRD.md` reads `Status:
    Settled`, `Version: 4`, and § Out of Scope carries **Edge.** *"tracker18 does not support Edge,
    and no automated check runs in it"*, confirmed from that cycle-4 item.
  - *The finish line names three browsers.* `system/projects/tracker18/finish_line.md` § *Where each
    bar is checked* names Chrome, Firefox and Safari, and says *"Edge was one of the four until the
    PRD dropped it"*, citing `system/projects/tracker18/trail/finish_line/cycle-2.md` § 2.1, whose
    slot reads `confirm`.
  - *The SDD is at version 6.* `products/tracker18/docs/SDD.md` reads `Status: Settled`, `Version:
    6`, with no companion beside it, which is what the new Inputs read line records. The
    architecture trail holds `cycle-14.md`, where § 1.2 carries the owner's socket answer.

  Check 1: the seat is this document's and mine. Every edit lands in the FDR's own records: a
  review note's bullet, the header's Inputs read line, and one trace tag. Nothing binds the owner,
  a person, money or a risk, and no rule, product decision or exclusion moves. Check 2: the
  rationale holds. A false statement of fact is the strongest ground for a change, and the FDR's
  own header allows a delta that follows a change in an upstream document, which is what the PD-9
  trace is. Adding the PRD's Out of Scope "Edge" line to PD-9's trace says nothing PD-9 did not
  already say (SRS § 4.7 NFR-13 is still its first trace). Check 3: nothing settled contradicts it.
  RN-18 keeps its version 3 wording as a record, the same pattern RN-16 and RN-19 already use. PD-9's
  text is unchanged. Check 4: the stale case is the only one that bites, and it is handled. The
  Inputs read line records what one run read, so it goes stale on every later version by design;
  the producing skill rewrites it on each fold, and the override path keeps it naming version 4 for
  the same reason. No empty, absent, concurrent or refused path touches a record-only change.

  I came close to *confirmed with addition* on one point and did not take it. RN-20's last bullet
  says *"The draft waits for the owner, so the companion stays on disk and Status is Draft"*. Once
  this confirm is folded, that sentence describes a state that has ended. But that is the fold's own
  business: `product-fdr` sets Status and writes the version line when it removes the companion, as
  it did at versions 2 and 3 (RN-17, RN-19). It needs no instruction from this slot.

## Left for the owner

None this run.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr tracker18`
