# Flow Findings — development-content  (audited 2026-11-23)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Audited: `change_text.md` against `change_spec.md` (CP-766, CP-767, CP-771, CP-772, CP-777, CP-778),
`change_design.md`'s `Publishes text:` line, tracker18's `CONTENT.md` (version 2, with tracker17's
banned words and rejected names, which it carries), and `system/doctrine/writing_bar.md`.

What was checked and held:

- **Places.** The design's `Publishes text:` line names three places: the WebKit release line, the
  missing-build message in two forms, and the any-other-reason message. `change_text.md` has a block for
  each, with both forms of the second, and no block for a place the line does not name. The short
  restatement for Chrome and Firefox is the existing message, which the design's line also names.
- **Banned words.** Each string was searched in every inflection against tracker18's banned table and
  tracker17's (error, failed, simply, just, please, here, above, below, left, we, our, Start, Cancel, and
  the rest). The only hit is "rights" in "administrator rights" (see the first finding).
- **Whole strings.** Each string is one sentence run or one line plus the library's reported message,
  which is placed on its own line and not joined to a fragment.
- **Identifiers and files.** The strings name `PLAYWRIGHT_BROWSERS_PATH` and two commands. CP-766 and CP-778
  require the setting's name in the message and CP-766 and CP-777 require the commands, so none is an
  identifier the content step chose.
- **Claims.** "Nothing was downloaded" is kept by CP-768. The "looked there because the setting is set"
  wording claims less than "names", and the wording decisions say why. "Administrator rights" is from
  FDR R-205. No string claims a cause the spec does not establish.
- **Header and divergence.** `Category: nfdr` and `Behaviour: changing` match the spec's header verbatim.
  Each sentence added beyond the spec's list (network on, same shell, administrator rights, nothing
  downloaded) has an entry under `## Wording decisions` with its reason.
- **Code check.** The missing-build head sentence and the any-other-reason line in
  `products/tracker18/tests/e2e/failures.py` read as `change_text.md` states them.

## Findings

- **[non-blocking · change-local · words the product can keep]** "rights" in "administrator rights" is an
  inflection of "right", which tracker17's banned table lists. The lens rejects an inflection hit, and the
  content step searched for inflections and recorded why this one stays: the row bars "right" as a word
  that locates a control by position, and the string uses R-205's own term. The row's own "Why" column
  supports that reading, so the hit is not blocking. Where: `change_text.md §Wording decisions`, last
  bullet; `products/tracker17/docs/CONTENT.md` banned table, the "above, below, left, right" row. Direction:
  the owner of `CONTENT.md` can settle in one line whether the row reaches a non-positional "rights".
- **[non-blocking · change-local · step-specific contract]** No standard governs the end-to-end run's
  terminal lines. `CONTENT.md` § Scope excludes "the output of a script a developer runs to check or measure
  the tracker", so every check above is by analogy to the carried terminal-message pattern. The content step
  raised this under `## Findings for the Content Manager`, and says the browser-harness change of
  2026-11-21 raised the same finding and `CONTENT.md` is still at version 2. This is the second change to
  publish such lines with the question open. Where: `change_text.md §Findings for the Content Manager`,
  first bullet. Direction: the Content Manager or the owner answers it, since each further change adds
  strings written to a standard nobody has stated.

No blocking findings.
