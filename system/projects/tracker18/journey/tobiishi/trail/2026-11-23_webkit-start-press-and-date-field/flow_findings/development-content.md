# Flow Findings — development-content  (audited 2026-11-24)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

Checked: `change_text.md` against `change_spec.md` (CP-827 to CP-850), `change_design.md` (its `Publishes text:` line),
tracker18's `CONTENT.md` (version 5, banned table, *The end-to-end run's lines*), tracker17's carried `CONTENT.md`
(banned table, grammar) and `system/doctrine/writing_bar.md`. Lens 10 results: the header `Category` and `Behaviour` are
copied from the spec. The design's `Publishes text:` line names three places and `change_text.md` has exactly three
blocks, none extra. No banned word appears in any string in any inflection. No string joins fragments at runtime beyond
the count phrase `CONTENT.md` fixes. No string names an identifier or a file. Each carried sentence is at most 20 words
(the added count line is exactly 20). The one parenthesis and the one colon are recorded by the step's own *Findings*
section. The divergences from the spec and design ("button", no command, no "page") are recorded with reasons under
*Wording decisions*.

- **[non-blocking · change-local · lens 10 / divergence record]** One placeholder, `{release}`, stands for two different values, and one value goes by two names. Where: `change_text.md` § *The release line*, WebKit block, against § *The line for a browser whose pointer press missed on every launch*. In the release line `{release}` is the `playwright` package's version alone, inside the bracket. In the missed-press line `{release}` is the whole `{version} (playwright {release of the library})` text. For Chrome and Firefox the same value is `{version}` in the release line and `{release}` in the failure line. A Developer who places strings verbatim and builds each from the file's own placeholders can pass the wrong value. Direction: give the failure line's whole-release value its own name and keep `{release}` to one meaning. The file says it chooses the words, so the names belong to it too.
- **[non-blocking · change-local · divergence record]** The design and the text name the cause of the missed press differently, and the design was not updated. Where: `change_design.md` § `StartPressMissed` ("the pointer press missed the page" and "its command written as the reader types it"), against `change_text.md` § *Wording decisions* ("missed the button it was aimed at", no command). The text records both departures with reasons, so the text itself is sound. The gap is that the design's own description of the line still reads the older way, and a Developer or test author reading the design sees a different cause and a command that the text omits. Direction: the downstream steps treat `change_text.md` as the one authority for these words, and the *Findings for the Content Manager* item on "missed the page" is taken up at the next definition pass.

_Lenses 1 to 9 do not apply to this step or found nothing: lens 9 is `development-implementation` only._
