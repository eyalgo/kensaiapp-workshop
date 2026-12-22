# Self-answer report — ka-desk's functional design requirements

This report records the stand-in's decisions on the behavioral contract's open questions.
Read each verdict to review its grounds before the producing run folds the answers.

## Header

- **Companion:** `products/ka-desk/docs/fdr_open_issues.md`
- **Document:** `products/ka-desk/docs/fdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-05
- **Sources re-read:** None outside this repository underpins either product decision. The decisions compare the product's own requirements and approved source material; they claim no current vendor behavior.
- **Inputs read:** PRD Settled (7) · SRS Settled (4) · SDD Draft (2) · FDR Draft (12) · DESIGN Draft (3) · UXD Settled (4), relevant interaction and design constraints · finish line no status line · project card no status line · project-setup answers no status line · proposal brief Proposed · approved material no status line · writing bar Settled (1.2.1).
- **Scope:** Both open items, in companion order; no item filter. The liveness check found the header's `fdr.md` beside the companion. The numbering check found reports 1–4, so this report is 5.

## Items worked

### 1.1 — Does the unsettled SDD require a change to this behavioral contract?

- **Bucket:** 1. Open issues — behavioural questions with no answer yet
- **Verdict:** confirmed
- **Why:** Keep the present derivation. Although filed as an open question, the item proposes that no behavioral rule depends on the cut (`products/ka-desk/docs/fdr_open_issues.md:L23-L29`). This verdict weighs that lean as a draft.
  The software design document (SDD) contrasts two delivery cuts, with the same complete product promise (`products/ka-desk/docs/SDD_open_issues.md:L17-L24`). Therefore the behavioral contract can stand without selecting either cut.
  The SDD expressly distinguishes a development increment from a conforming release (`products/ka-desk/docs/SDD.md:L179-L183,309-L323`). The finish line still requires every product-requirements success bar (`system/projects/ka-desk/finish_line.md:L12-L21`).
  The functional design requirements (FDR) already cover failed settings preservation, unknown acceptance, duplicate exclusion, late replies and session drafts (`products/ka-desk/docs/fdr.md:L88-L89,179-L189`). Their replacement boundaries appear in PD-12–PD-14 (`products/ka-desk/docs/fdr.md:L250-L252`).
  **Failure paths:** First use and an absent server retain their existing handling (`products/ka-desk/docs/fdr.md:L64-L66,193-L194`). Uncertain acceptance never becomes a refusal or a retry; late replies never replace another project's view (`products/ka-desk/docs/fdr.md:L179-L187`). Preservation failure leaves original bytes untouched (`products/ka-desk/docs/fdr.md:L88-L89`).
  **Boundary:** Re-read the SDD on the fold. A later change to behavior requires a fresh comparison; this verdict approves neither delivery cut nor release readiness. The cut remains its own question (`products/ka-desk/docs/SDD_open_issues.md:L17-L24`).

### 1.2 — Does the unsettled design language require a change to the FDR's visual constraints?

- **Bucket:** 1. Open issues — behavioural questions with no answer yet
- **Verdict:** confirmed
- **Why:** Keep the existing constraints. The item already proposes retaining waiting precedence and the approved-look boundary (`products/ka-desk/docs/fdr_open_issues.md:L32-L37`). As with item 1.1, this verdict weighs that lean as a draft.
  The product requirements document (PRD) reserves departures from the approved look to the owner and requires their acceptance there first (`products/ka-desk/docs/PRD.md:L318-L328`). Its motion requirements separately require waiting precedence and stoppable motion (`products/ka-desk/docs/PRD.md:L331-L337`).
  R-58, R-59–R-61, R-126 and PD-7 already preserve those boundaries (`products/ka-desk/docs/fdr.md:L211-L216,245-L245`). Consequently, neither choosing the water edge nor judging the proposed waiting treatment is necessary to settle this FDR question.
  The water-mask conflict and attention treatment remain explicitly unresolved in the design companion (`products/ka-desk/docs/DESIGN_open_issues.md:L10-L32`). The reference does contain the radial mask, while its written rule rejects color fade (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-waiting.html:L30-L30`; `docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md:L33-L40`). This answer grants no exception to either input.
  **Failure paths:** With pause or reduced motion, static words replace movement (`products/ka-desk/docs/fdr.md:L213-L216`). Missing waiting information stays unavailable instead of becoming resting (`products/ka-desk/docs/fdr.md:L121-L129,141-L141`). Several waiting items retain their order, and live changes preserve text and focus (`products/ka-desk/docs/fdr.md:L150-L150,187-L188`).
  **Boundary:** Retain the owner's visual judgment, including rejection of either design proposal. A later accepted departure follows the PRD route before changing the FDR (`products/ka-desk/docs/PRD.md:L318-L328`). This is no visual acceptance verdict and adds no dimensions, timings or mask treatment.

## Left for the owner

None this run.

## Skipped

None this run. No filled answer slot was skipped; both slots were placeholders at intake.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr ka-desk`
