# Flow Findings — development-content  (audited 2026-12-31)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Checked: every string in `change_text.md` against `docs/CONTENT.md` (banned lexicon, rejected names, every inflection) and the writing bar; the places the design's `Publishes text:` line names (the stone words, the *Running now* line for a lone running audit) against the blocks present; wholeness, identifiers and unestablished claims; the spec's CP-700 to CP-702, CP-711, CP-714 and Gaps 1 and 3.

- **[non-blocking · change-local · divergence-record]** `change_text.md` says each word's "first character" is made a capital, where spec CP-700 says "first letter". The text matches the spec's Gap 1, which fixes "first character" (so `<b>x</b>` stays as given), but § Wording decisions does not record the wording step. Where: `change_text.md § Text` against `change_spec.md` CP-700. Direction: the spec's rule statement and its Gap 1 should agree, and the text's note could name the reading it follows.

Otherwise clean:
- Lens 10: no banned or rejected term in any string (`Audit`, `Identified as {run name}`, the stone examples). The `Identified as {run name}` string equals the shipped constant. The text has exactly two blocks for the two named places, and none for a place the line does not name. Strings are whole, with no identifier or file, and no cause or guarantee is claimed beyond the spec. The CONTENT.md exception (CP-714) is stated as the source of the capitals and is flagged to the Content Manager.
- Lenses 1, 3, 5 and 8 raise nothing for this step. Every spec case (done, running, empty or hyphen-only name, audit with and without a run, a done audit, gate and post) has its words or an explicit "no new words".
