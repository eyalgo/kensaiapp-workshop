# Self-answer report — ka-desk's functional design requirements

This report records the stand-in's decision on the motion correction. Use its reasoning to review the answer before the producing run folds it into the functional design requirements (FDR).

## Header

- **Companion:** `products/ka-desk/docs/fdr_open_issues.md`
- **Document:** `products/ka-desk/docs/fdr.md`
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-07
- **Sources re-read:** None. This answer rests on the local product requirements and the owner's recorded clarification, not an external platform claim.
- **Inputs read:** FDR Settled (13) · PRD Settled (8) · SRS Settled (6) · SDD Draft (4) · Finish line no Status line · Project card no Status line · Proposal brief Proposed · Material README no Status line · Project-setup answers in PRD cycle 1 no Status line · Owner clarification in PRD cycle 8 no Status line · Writing bar Settled (1.2.1) · FDR companion no Status line
- **Report home:** The document's trail, per `<CORE>/doctrine/setup/kensaiapp_structure.md` § A trail is not the document's sibling.

## Items worked

### 2.1 — Carry the current motion requirement into the behavioural contract

- **Bucket:** 2. Choices to confirm — the Principal PM drafted a best-effort answer; confirm or override
- **Verdict:** confirmed
- **Why:** Confirm the proposed correction as written. It carries an existing product decision into the behavioral contract; it does not choose a visual treatment (`products/ka-desk/docs/fdr_open_issues.md:L35-L37`; `products/ka-desk/docs/PRD.md:L329-L347`).

  1. **Seat.** The edit belongs in this FDR. The owner already requested quieter continuing background motion and baseline-preserving improvements (`products/ka-desk/docs/trail/prd/cycle-8.md:L47-L48`). The current PRD states those requirements and reserves visual sign-off (`products/ka-desk/docs/PRD.md:L191-L196,L329-L347`). Confirming their derivation requires no new owner decision.
  2. **Draft.** The proposed correction is sound because relative prominence alone does not require the other animations to become quieter. R-58 currently states only that the waiting item moves most (`products/ka-desk/docs/fdr.md:L212`). SRS FR-66 requires the background to quiet compared with its no-attention motion, while continuing (`products/ka-desk/docs/SRS.md:L172`). AC-31 makes that distinction observable (`products/ka-desk/docs/SRS.md:L307`).
  3. **Settled inputs.** PRD version 8 and SRS C-8 permit improvements preserving the reference baseline, including its soft water edges (`products/ka-desk/docs/PRD.md:L3-L5,L329-L336`; `products/ka-desk/docs/SRS.md:L271`). The FDR still records PRD version 7 and retains its earlier motion wording pending an upstream change (`products/ka-desk/docs/fdr.md:L6,L373`). That change is now stated upstream, so PD-7 and the motion examples can be derived from it without replacing the owner's sign-off (`products/ka-desk/docs/PRD.md:L191-L196`). The draft SDD already carries the same motion requirement in its experience conditions (`products/ka-desk/docs/SDD.md:L212-L220`). Its unsettled delivery cuts are not grounds for this answer.
  4. **Failure paths.** The confirmation retains the following existing boundaries; it adds no animation values or rendering mechanism.

     - **Empty:** Nothing waiting is the comparison state, not a reason to create a waiting item or stop the background (`products/ka-desk/docs/SRS.md:L172,L307`).
     - **Absent or stale:** Unavailable information must not become an empty or resting state. Old readings remain marked old, and invalid replies are not used (`products/ka-desk/docs/fdr.md:L127-L141,L185-L196`). Motion cannot establish a newer journey state than the displayed reading.
     - **Concurrent:** Several waiting items retain their existing order, while the background remains quieter and the waiting item remains prominent (`products/ka-desk/docs/fdr.md:L150-L152`; `products/ka-desk/docs/SRS.md:L307`). A simultaneous pause or reduced-motion change stops autonomous motion; disabling pause cannot override reduced motion (`products/ka-desk/docs/fdr.md:L213-L216`).
     - **Refused:** A refused move leaves the journey unchanged and shows the reason (`products/ka-desk/docs/fdr.md:L178`). The motion correction grants no exception to that behavior or to non-moving state marks under pause or reduced motion (`products/ka-desk/docs/fdr.md:L213-L216`).

  The proposed correction already preserves these boundaries, so no addition or split is needed. The visual implementation and its owner acceptance remain separate from this document-alignment decision (`products/ka-desk/docs/fdr_open_issues.md:L35-L37`; `products/ka-desk/docs/SRS.md:L289,L307`).

## Left for the owner

None this run.

## Skipped

None this run. Zero filled slots were skipped; the companion had one eligible placeholder and no items addressed to another actor (`products/ka-desk/docs/fdr_open_issues.md:L25-L42`, checked before the answer on 2026-12-07).

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/fdr.md** — `<CORE>/launchers/skill/launcher.sh product-fdr ka-desk`
