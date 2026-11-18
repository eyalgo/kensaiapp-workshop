# Flow Findings — development-content  (audited 2026-11-18)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Checked: `change_text.md` against `change_spec.md` (CP-2, CP-5, CP-24, CP-27), `change_design.md`'s `Publishes text:` line, the product's `docs/CONTENT.md` banned tables and tracker17's, `system/doctrine/writing_bar.md`, and the strings the product holds today (`products/tracker18/web/pages.py` titles, `products/tracker18/README.md`).

Clean on: places (three named, three blocks, none extra); the ten title constants plus the product name match `web/pages.py`; no banned word in any string, in any inflection (the only hits sit in the document's own scaffolding, not in a string to be placed); every address is 8018; every README string is whole; each divergence from the design (rewritten opening, "for now" framing, quoted ready and refusal lines) has a reason in `## Wording decisions`.

- **[non-blocking · change-local · words the product can keep]** The opening names a file of the instance, `system/projects/tracker18/finish_line.md`, inside the product's own README. Lens 10 asks for strings that name no identifier or file; the other paths in the blocks are commands the reader types, and this one is not. Where: `change_text.md §The README's opening`. The Wording decisions section does not record why this file is named. Direction: the Content Manager or owner decides whether a pointer out of the product belongs in its README.
- **[non-blocking · change-local · words the product can keep]** The opening's first sentence uses "tracker17's tracker" with no word on what tracker17 is. A stranger who opens only the README meets a label to decode (writing bar § 1.2 rule 5). Where: `change_text.md §The README's opening`. Direction: one clause saying what tracker17 is.

No blocking finding.
