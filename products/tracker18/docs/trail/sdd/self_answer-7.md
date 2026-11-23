# Self-answer report — SDD.md

## Header

- **Companion:** products/tracker18/docs/SDD_open_issues.md
- **Document:** products/tracker18/docs/SDD.md, version 7
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.4.0
- **Date:** 2026-11-23
- **Sources re-read:** None. No answer was given this run, so none rested on a source outside this
  repository.

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

- **5.1 — The design drives the released Safari through `safaridriver`, and the owner ruled for
  headless WebKit** — its **Answer** slot was already filled when this run began, with the owner's own
  ruling of 2026-11-23, "Use WebKit.", placed there by the PM's `shukuba-refine` run of that day. A
  filled slot is an answer already given, so this run left it exactly as it stands. It is the only
  item in the companion, so 1 of 1 filled slots was skipped and nothing was left to decide. The answer
  has not been folded yet, so the SDD is owed its `product-sdd` run (§ Launchers owed).

  Context for the fold, from reading the SDD, the companion and the upstream documents as they stand
  this morning. None of it is a change the item does not already ask for, so nothing was raised:
  - **Both upstream documents the SDD derives from have already folded the same ruling.** The PRD is
    Settled at version 5 (`products/tracker18/docs/PRD.md`, its Version line; § Success Metrics,
    lines 89 to 96; § Out of Scope, line 269) and the SRS is Settled at version 5
    (`products/tracker18/docs/SRS.md`, its Version line; NFR-11, NFR-16, § 5.3, § 8's first rule,
    AC-2, RN-23). The SDD's *Inputs read* line (line 6) still names PRD version 4 and SRS version 4,
    so the fold reads version 5 of each as its input and corrects that line.
  - **Two of the choices the item leaves for the fold to draft are now the SRS's, not the SDD's.**
    The item lists "where the WebKit leg runs (only on a Mac, or on Linux too)" and "what its release
    line names" as unsettled. SRS version 5 RN-23 (lines 768 to 795) settles both: the WebKit leg
    runs on every machine the suite runs on, because PRD version 5 puts no machine condition on it,
    and each run names the WebKit build it drove. RN-23 also settles that no particular WebKit
    release is required, and that where the build arrives with a declared dependency, C-8 fixes it
    with that dependency (SRS § 5.3). The SDD follows those three as requirements rather than drafting
    them as choices to confirm. Still the SDD's own to draft: which browser-engine library, how its
    WebKit build is fetched at setup and kept out of every run, and how MO-4's and R-5's dependence on
    the released Safari not focusing a button on a click is checked now that the gate drives WebKit.
  - **The ADR shape is not the SDD's to decide.** The architecture companion
    (`products/tracker18/docs/architecture_open_issues.md` § 3.1) carries the same ruling against
    ADR-0005, ADR-0008 and the NFDR, and says whether a superseding ADR is owed is
    `product-architecture`'s call. The SDD's TO-3 rewrite should surface the decision and leave the
    record of it to that seat. The FDR companion (`products/tracker18/docs/fdr_open_issues.md` § 3.1)
    waits on the SDD's fold for R-139, R-200 and PD-8, so the SDD's fold is the one the FDR's
    depends on.
  - **The item's line citations were checked against SDD version 7 and hold**: § 1's browser bullet
    at lines 153 to 158, RT-4's Safari sentences at 351 to 357, MO-4's Safari focus sentence at 463,
    TS-1 at 556 to 566, `first-board`'s *Command* at 836 and its *Artifact*'s `safaridriver --enable`
    at 854 to 855, TO-3 at 1303 to 1317, R-5 at 1370 to 1379, and the Open Question on
    `safaridriver --enable` at 1907 to 1910.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/SDD.md** — `<CORE>/launchers/skill/launcher.sh product-sdd tracker18`
