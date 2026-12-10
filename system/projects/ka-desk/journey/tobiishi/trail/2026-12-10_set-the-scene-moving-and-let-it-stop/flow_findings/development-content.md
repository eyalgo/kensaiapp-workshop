# Flow Findings — development-content  (audited 2026-12-10)

Findings for this step's output only, produced by the `development-audit` skill.
Change-local findings live here; skill-general findings are also raised as kaizen items.

The audited file is `change_text.md`, which fixes the words this change shows the owner. Nothing
found here is blocking: all three strings can be shipped as written. The three findings are about the
notes written around those strings.

## What was checked and passed

- **Banned words.** `Pause motion`, `Motion paused` and `Motion reduced by macOS` hold no word from
  the banned table or the rejected names in `products/ka-desk/docs/CONTENT.md` § Terminology, in any
  inflection. The writing bar, `system/doctrine/writing_bar.md` § 1.5 rule 1, leaves a product's own
  words to that file.
- **Places.** The `Publishes text:` line of `change_design.md` names the control, the paused line and
  the macOS line. `change_text.md` has one section for each and no section for any other place.
- **Whole and grounded strings.** No string has a variable part, is joined at run time, or names an
  identifier or a file. Each state a string reports is one that `change_spec.md` CP-482, CP-485 or
  CP-486 establishes.
- **Header.** `Date`, `Category` and `Behaviour` match `change_spec.md`.
- **Choices made by this step.** The order of the two lines, the unchanged label while pressed, and
  the strings deliberately not written are each recorded in `## Wording decisions` with a reason.

## Findings

- **[non-blocking · change-local · step-contract]** The note for the control's off state is wrong for one of the two cases its heading covers. Where: `change_text.md § Text`, "The control is off (not pressed): motion runs, or macOS alone has stopped it". The note says the owner can press the control "to stop everything on the screen that moves on its own". When macOS has already stopped motion, nothing is moving, and the press only turns the pause on and shows `Motion paused` (`change_spec.md` CP-486). Direction: give each case its own note. The string itself is right in both.
- **[non-blocking · change-local · step-contract]** The notes name files and say how the page is built, which the producing skill rules out. Where: `change_text.md § Wording decisions`. They name `motion_page.py` with line numbers and the `native-services` adapter, and say "Each line stands in its own element". Step 5 of the `development-content` skill says to "Leave a name out of the strings, and out of the file around them", and names identifiers, files and layout. Direction: give each reason in terms of what the owner sees, and leave the page's structure to the design.
- **[non-blocking · change-local · divergence-record]** One reason overstates the rule it cites. Where: `change_text.md § Wording decisions`, the entry on keeping the label `Pause motion`. It says `CONTENT.md` § Accessibility of text keeps pressed-state information with assistive technology "rather than being repeated as visible words". The rule says only that such information is not treated as "extra visible-label words to repeat". Read as paraphrased, it would also forbid the visible line `Motion paused`, which this same file publishes. Direction: say that the rule is about the control's label. The decision to keep the label unchanged still holds.
