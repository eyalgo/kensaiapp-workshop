# Self-answer report — SRS.md

## Header

- **Companion:** products/tracker18/docs/SRS_open_issues.md
- **Document:** products/tracker18/docs/SRS.md, version 4
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.4.0
- **Date:** 2026-11-23
- **Sources re-read:** None. No answer was given this run, so none rested on a source outside this
  repository.

## Items worked

None this run.

## Left for the owner

None this run.

## Skipped

- **3.1 — The end-to-end layer's Safari leg becomes headless WebKit, not the released Safari** — its
  **Answer** slot was already filled when this run began, with the owner's own ruling of 2026-11-23,
  "Use WebKit.", placed there by the PM's `shukuba-refine` run of that day. A filled slot is an answer
  already given, so this run left it exactly as it stands. It is the only item in the companion, so 1
  of 1 filled slots was skipped and nothing was left to decide. The answer has not been folded yet, so
  the SRS is owed its `product-srs` run (§ Launchers owed).

  Context for the fold, from reading the SRS and its upstream whole. None of it is a change the
  item does not already ask for, so nothing was raised:
  - **The PRD moved after the item was written, and agrees with it.** The PRD is now Settled at
    version 5 (`products/tracker18/docs/PRD.md`, its Version line and § Success Metrics, lines 88 to
    96). It says the automated checks pass in Chrome, Firefox and headless WebKit, that headless
    WebKit stands in for the released Safari, and that the owner's own calls may still be made in
    the released Safari. Its § Out of Scope adds "Automated checks in the released Safari" (lines
    267 to 270). That matches the item's draft for NFR-11, RN-12, AC-2, § 8 and FR-44, and its note
    that NFR-13 keeps Safari as a supported browser. The SRS's *Inputs read* line still names PRD v3,
    so the fold reads v5 as its input.
  - **One of the questions the item leaves open is half-answered upstream.** The item leaves open
    where the WebKit leg runs, only on a Mac or on Linux too. PRD v5's paragraph states no machine
    condition on headless WebKit, though it keeps "where the machine is a Mac" for the released
    Safari (line 199). The fold should draft that choice knowing the PRD does not limit WebKit to a
    Mac.
  - **The same ruling is already carried on the other documents it reaches.** The architecture
    companion (§ 3.1, ADR-0005 and ADR-0008), the SDD companion (§ 5.1) and the FDR companion
    (§ 3.1) each hold an item for it, so no companion needed opening.
  - **The item's line citations were checked against SRS v4 and hold**: NFR-11 at lines 329 to 337,
    RN-12 at 654 to 660, AC-2 at 464 to 469, § 8's first rule at 444, FR-44's browser line at 133 to
    135, § 5.3's *At setup* at 389 to 397, and RN-22 from line 717.

## Companions opened

None this run.

## Launchers owed

- **products/tracker18/docs/SRS.md** — `<CORE>/launchers/skill/launcher.sh product-srs tracker18`
