# Finding — a stop reason quotes terminal colour codes, and the panel goes blank

Found by an owner's session on 2026-12-12, when the owner opened the kensaiapp panel in this instance
and saw an empty frame.

## What happened

`/kensaiapp-panel` answered "The kensaiapp pane is open." and the pane showed nothing: no heading, no
"could not be read" line. The board reader (`core/tools/chain_board.py`) ran cleanly for this instance
and printed a full board. The fault was in one row of it.

ka-desk's walk `2026-12-10_mark-every-change-of-state-live` stopped at the close on a red suite. Its
stop reason, as the walk stored it and the board passes on, ends:

> exited 1 at add8f40 — its last line: `ESC[2m   Duration ESC[22m 8.26s ESC[2m (transform 188ms, …) ESC[22m`

The quoted line is vitest's summary line, with vitest's dim/normal colour codes still in it (`ESC` is
the escape character, `\u001b`).

Claude Code refuses a pane whose text holds a control character, and skips the plugin's render hook
for it. Rendering the panel offline against this instance's live board (`claude plugin test` on a
scratch copy of the panel with the live board as fixture) gave:

> kensaiapp-panel's ui.render hook was skipped: kensaiapp-panel: returned a tree Pane refuses: a
> text child holds a control character (an escape sequence)

Stripping control sequences from each line before drawing made the same board render whole (39 lines
at 200 columns, 56 at 60, 80 at 40). That was only a probe in a scratch copy; nothing was changed in
`core/`.

## The defect — at the root

`core/tools/kensai/domain/close_suite.py`, `suite_last_line` (line 72), quotes the run's last line
of output byte for byte. `first_error_line`, which the same refusal quotes where standard output was
empty (line 91), is taken the same way. A test runner that colours its output (vitest, cargo, pnpm,
playwright) puts escape sequences into the stop reason, and from there into every reader of the walk's
state: the panel, the journey server's walk states, and the walk's own messages to the owner.

The stop reason is text written for a person to read. Terminal control sequences are not text, and
nothing between the run's output and the stored reason removes them. The log file can keep the raw
output; the line quoted into the reason should not.

What would close it: where a run's printed output becomes a quoted line (here, `suite_last_line` and
the first standard-error line in the close), strip ANSI escape sequences and replace any other control
character, so a stored stop reason is plain text. The other places that quote a child's last line,
`kensai/adapters/skill_server.py:107` and `build_idea.py` near line 2007, are worth checking against
the same rule. Asking the suite to run without colour (`NO_COLOR=1`, `FORCE_COLOR=0`) helps but does
not reach every tool, so it does not replace the strip.

## A second defect, met on the way

The panel (`core/tools/kensaiapp-panel/hooks/register.tsx`) has no answer for a pane Claude Code
refuses to draw. One bad character in one row blanks the whole board, without the "could not be read"
line the panel shows for a failed read, so the owner sees an empty frame and no reason. Once the root
is fixed this no longer happens with stop reasons, but any other field the board carries from outside
(a seed or station title, a walk name) could do the same.

## A third note, not a defect here

The quoted line itself, vitest's `Duration` summary, says nothing about what failed. That is
`docs/findings/2026-12-10_a-failing-test-leaves-no-output-so-its-reason-must-be-found-by-running-it-again.md`'s
ground, and is not repeated here.

## Recovery taken here

None. The panel stays blank in this instance until ka-desk's stopped walk moves on, or until the root
is fixed in the host's `core/`. The owner prefers the root fix.
