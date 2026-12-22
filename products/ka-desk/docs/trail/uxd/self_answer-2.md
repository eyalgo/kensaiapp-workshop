# Self-answer report — UXD.md

This report records how a `companion-self-answer` run answered the UXD's open-issues file in the
owner's place, with nobody present. The UXD is ka-desk's experience document, which the CDO writes
from the PRD. It gives each item's verdict and the reasoning behind it. It names the item left for the
owner, with the answer this run would have given, and it lists the runs now owed.

## Header

- **Companion:** `products/ka-desk/docs/UXD_open_issues.md`
- **Document:** `products/ka-desk/docs/UXD.md`, version 2
- **Decided by:** `<CORE>/../skills/companion/.claude/skills/companion-self-answer/prompts/rich.md` v1.5.0
- **Date:** 2026-12-03
- **Sources re-read:**
  - The shared core's journey server, `mcp/kensai_mcp/domain/journey/owner_launchers.py` in the
    pinned core, read 2026-12-03. The server runs exactly five of the owner's launchers (walk,
    change, build-idea, product-docs and prd-and-finish-line), and it can start, stop or preview each.
    Item 2.8 rests on this.
  - The headers of those five launchers in the pinned core's `launchers/`, read 2026-12-03. The change
    launcher runs the project's one active change through the pipeline. build-idea reads a route
    review's `## Next moves` table and runs it as a queue, and that queue waits on a walk that runs and
    goes on when it ends. product-docs writes the product's whole document chain. prd-and-finish-line
    writes the PRD and then the finish line. Item 2.8 rests on this, including the case of two
    launchers running at once.
  - W3C, *Understanding Success Criterion 2.4.3: Focus Order* (WCAG 2.2),
    `https://www.w3.org/WAI/WCAG22/Understanding/focus-order.html`, read 2026-12-03. When a dialog
    closes, focus goes back to the control that opened it, or to the element that follows it. Item 2.9
    rests on this.

## Items worked

### 2.7 — The header does not read "Resting" while the journey server does not give what waits

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft is right, and it brings the UXD into line with the SRS, which already states the
  case. "Resting" says that nothing waits and nothing runs. While the server does not give what waits,
  Part 1 says it cannot be shown yet (UX-S3, UX-I10), so "Resting" in the header above it would
  contradict that part on the same screen.

  **Check 1, the seat.** The change lands in this UXD, in UX-S2 and UX-I17. It binds only the
  experience document's consistency with the SRS and with its own Part 1. It commits nothing to a
  person, money or a risk. The approved look draws only its three states, so the new words depart from
  nothing in it. I can name no ground I cannot see, so I answered it in the owner's seat.

  **Check 2, the draft.** The draft holds for the reason it gives. The item's claim that the case
  reaches released builds also holds. ka-desk offers each gated part by what the running server gives
  (SRS NFR-16), and the SRS's AC-18 tests it against a server lacking each gated capability in turn.
  The words "State cannot be shown yet" match what Part 1 says in the same case.

  **Check 3, the settled record.** The SRS's FR-32 and AC-21, version 3, already say this: "Walk
  running" when a walk runs, and otherwise the state cannot be shown yet. They leave the exact words to
  the UXD, and the draft supplies them. The FDR's item 2.1 (`fdr_open_issues.md`) was revised to carry
  the same case, so confirming here keeps the three documents agreed. The PRD needs no change. Its
  header sentence lists the words of its three reference screens and is not a closed list.

  **Check 4, the failure paths.** Two additions came from here.
  - *A second place shows the state.* The window's title names the project and its state (UX-I18,
    UX-A10). The draft named only UX-S2 and UX-I17, so the title would still read "tracker18 —
    Resting" in this case. The title takes the header's words.
  - *Stale.* If the server stops after such a reading, the header keeps that word marked old, as UX-S2
    already does for every word. It never falls back to "Not read yet", which matches SRS FR-32.
  - *Absent, in part.* The server may give some kinds of waiting item and not others, such as a gone
    walk, which rests on the server's own check that a run is alive (UX-F8), without stopped questions.
    Then "<n> waiting on you" counts only the kinds it is given. Neither the draft nor the SRS's FR-32
    settles this. I named it rather than invent a rule the SRS does not hold, which would set the two
    documents apart again.
  - *Empty.* A project where every kind is given and nothing waits or runs reads "Resting", which is
    true.

  **What would have tipped it.** I would have overridden only if the header could know that nothing
  waits without the server giving it. It cannot.

### 2.8 — The words for starting and stopping the four launchers other than the walk

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The words are right. Each one names what its launcher does, as each launcher's own header
  describes it (Sources, above).

  **Check 1, the seat.** These are the words of the UXD's own controls, after an answer that already
  put all five launchers in the owner's voice (`trail/uxd/cycle-1.md` § 2.2). The standard the words
  are finally written to is `CONTENT.md`'s, and the Content Manager writes it later. Until then the
  words are this document's to state. They commit nothing to a person or a risk. I can name no taste
  the owner has reserved for these words, so I answered it in the owner's seat.

  **Check 2, the draft.** It holds, and the wording avoids one trap that the draft does not mention.
  The build-idea launcher runs the table a route review titles `## Next moves`. "Start the next moves"
  would collide with the second part's own "next move", which the UXD already uses for the move that
  starts the next work (UX-S4, UX-F4). "The owed moves" keeps the two apart. "Start the change" fits the
  change launcher, which runs the project's one active change. It is offered only when the journey
  server offers it (UX-I1), so it is never shown with no change to run. On "PRD": the PRD's
  plain-words rule bars the journey model's Japanese names, not every other word (PRD § Core Features,
  *Plain words*). The owner is the only user and works with the PRD by that name, and the launcher
  carries it too. So "PRD" stays, and `CONTENT.md` may revise it.

  **Check 3, the settled record.** UX-I1's rule that a start is a next move in the second part when
  nothing runs, and a stop sits in the second part while its launcher runs, is the UXD's own rule
  (§ 4, *Where a move lives*). The words agree with it. The PRD's carve-out for the owner's voice is
  still on the PRD's companion, answered by a stand-in and not yet folded (`PRD_open_issues.md` § 2.1).
  These words rest on that carve-out as UX-I1 already does, and they add no new departure from the PRD.

  **Check 4, the failure paths.** One addition came from here.
  - *Concurrent.* More than one launcher can run at once. A build-idea queue waits on a walk that runs
    and goes on when it ends. The draft speaks of "a stop … while that launcher runs", singular. So the
    second part offers each running launcher's own stop, worded with its own name, and each asks first,
    naming what stops (UX-I4). The owner then never meets one stop control with two possible meanings.
  - *Refused.* A start the launcher refuses shows as refused, by UX-I2. No new words are needed.

  **What would have tipped it.** If the owner already uses other names for build-idea or product-docs
  elsewhere, those names would win. I found none in the PRD or the approved look.

### 2.9 — When a confirmation closes because its move went away, focus moves to the line that says why

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** confirmed with addition
- **Why:** The draft is right, and it has a stronger reason than the one it gives. WCAG 2.2's
  focus-order guidance has focus go back to the control that opened a closed dialog, or to the
  element after it (Sources, above). Here the control that opened the confirmation has gone, because
  its move is no longer offered. That is the very event that closed the confirmation. So the line that
  takes its place is the only spot that keeps the owner's position. The draft's override, "back to the
  control that opened the confirmation", names a control that no longer exists.

  **Check 1, the seat.** This is the UXD's accessibility and interaction pattern, held to the
  instance's WCAG 2.2 AA fence (`system/experience/visual_restrictions.md`, `wcag-2-2-aa`). It binds
  only this document. I answered it in the owner's seat.

  **Check 3, the settled record.** The draft collides with the UXD's own UX-I11: "A new reading never
  moves keyboard focus." Closing the confirmation is caused by a new reading, and the draft moves
  focus. Both are right in intent. UX-I11 exists so that a reading never takes the owner away from
  where they are (RN-14), and here focus would otherwise land nowhere. So UX-I11 gains one exception
  in words: when a reading removes the control that has focus, focus goes to what takes its place, and
  nowhere else. Without it, the two entries contradict each other and a builder must pick one.

  **Check 4, the failure paths.** Two more additions came from here.
  - *Absent.* A confirmation is also withdrawn when the journey server cannot be reached (UX-I4,
    UX-I9). That has the same focus hole, and the draft does not reach it. The same rule applies. The
    line saying moves return when KensaiApp answers again takes its place, and focus moves to it if
    focus was inside. A typed reason is kept through a lost server (UX-I6), so it is back in the field
    the next time that drop is opened.
  - *Announced twice.* UX-A9 announces the closing to a screen reader. When focus moves to the line,
    the screen reader already reads it out, so a second announcement would repeat it. The closing is
    announced only when focus was not inside the confirmation.
  - *Empty.* A stop's confirmation holds no typed text. The line says why, and nothing is kept.

## Left for the owner

### 2.1 — On a resting project, "Nothing waits on you" keeps the first place, and the next move comes second

- **Bucket:** 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override
- **Verdict:** left for the owner
- **Why:** It is a departure from the approved look, and the PRD keeps that call for the owner by
  name: "Neither departs from the approved look without the owner's word" (PRD § UX Notes, *The look
  is the approved look*). The approved look's resting screen drops the waiting part and puts "Next
  move" first. The UXD keeps "Nothing waits on you" first. Nothing has changed since the last run left
  this item (`trail/uxd/self_answer-1.md` § 2.1). The PRD's rule that an empty part keeps its place
  still rests on a stand-in's answer, not the owner's. The PRD's companion now carries the correction
  of that citation (`PRD_open_issues.md` § 2.2), answered by a stand-in and not yet folded. So the
  ground this item rests on is still not the owner's word. A stand-in answering it would make the very
  call the PRD keeps for the owner.

  None of this run's other answers depends on it. 2.7's words go in the header, not in the first
  part, and 2.8's starts are offered in the second part either way.
- **The answer I would have given:** confirm. Keep "Nothing waits on you" first on a resting project,
  with "Nothing is running" and the next move second. Four reasons, strongest first. First, the PRD puts
  the keyboard's first stop on what waits (PRD § UX Notes, *Readable for everyone who uses it*). A
  waiting part that is always there keeps that stop, and the screen's top left, in one place across
  every state. Second, the approved look's running screen already keeps the empty waiting part
  ("Nothing waits on you"), so the resting screen is the odd one out of the three, not the rule. Third,
  the approved look says its resting screen was drawn as a sample, from a project that had a seed
  picked that day (`docs/proposals/2026-11-19_kensaiapp-management-app/material/README.md`). Fourth, a
  resting project that gains a waiting item would otherwise swap its first panel for a different kind,
  which is a larger movement than an item appearing in a place already there. What would tip me to
  override: the owner wanting the resting screen to read as an invitation to act, with the next move
  most prominent. The PRD's bar *What waits is first* applies only when something waits, so it allows
  that. If the owner overrides, the PRD's § UX Notes gains the exception first, as the item says.

## Skipped

None this run.

## Companions opened

None this run.

## Launchers owed

- **products/ka-desk/docs/UXD.md** — `<CORE>/launchers/skill/launcher.sh product-uxd ka-desk`
