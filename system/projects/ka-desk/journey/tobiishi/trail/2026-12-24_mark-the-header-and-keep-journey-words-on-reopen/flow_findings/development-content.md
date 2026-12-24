# Flow Findings — development-content  (audited 2026-12-24)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Checked: both strings against `docs/CONTENT.md` (banned table, rejected terms, item-update and mark-age rules), the writing bar, and the spec's CP-598 word rules (no whole word started, stopped, ended, finished, done, new, updated, changed; no "state" in the return mark; no named walk, change, step, run, station, seed or file; no final period; the two strings differ). The design's `Publishes text:` line names two header marks, and `change_text.md` has exactly those two blocks. The header's Category and Behaviour match the spec and design verbatim. Each string is whole, with `{age}` as its only variable. Neither names an identifier or claims a cause.

- **[non-blocking · change-local · contract]** The "When the person sees it" notes state the lifetime of each mark more loosely than the spec. Where: `change_text.md` § Text, withdrawal mark note ("stays until the reading is given again"). CP-592 and CP-593 keep the withdrawal mark until the return mark is drawn, which waits for a header word drawn from an answer. The file's own § Wording decisions notes that gap, so the two passages disagree. Align the note with the spec, or drop the lifetime claim, since the lifetime belongs to the spec.
- **[non-blocking · change-local · divergence]** The strings add "here" to the "Running now" lines' wording "ka-desk first said so". The reason is recorded in § Wording decisions, so this is not a silent divergence. It is noted because the closing "Findings for the Content Manager" leaves open whether two places count as one first showing. That open rule is a candidate for `CONTENT.md`, not a defect in this output.

No `blocking` findings. Lens 10 is met: the product's `CONTENT.md` exists and was checked, along with the writing bar.
