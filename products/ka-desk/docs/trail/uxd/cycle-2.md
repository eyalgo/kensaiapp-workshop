# UXD open issues — ka-desk

> Companion to `UXD.md`. The CDO authored the UXD non-interactively; this file holds
> what it could not settle from the inputs (the PRD, the project's finish line and its doctrine, the
> SRS when present, and any context the owner handed over) — and, when a design run has produced
> output for this product, the pointer to it. **Answer inline** — fill each **Answer** / **Confirm-or-override**
> slot — **commit this file**, then re-run `product-uxd`. It folds your answers into the UXD
> and drops the resolved items. When nothing is left open, `product-uxd` **deletes this file**:
> no file = the UXD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/uxd/` — so what you decided, and why, stays readable and citable
> for good.
>
> **A third source of items, and it is not the CDO.** § 3 holds what a seat downstream of the UXD
> found missing while working from documents the UXD fed. It is answered here and folded by the same
> run, but it was never this run's question.

> Items 2.2 to 2.6 were answered and are folded into the UXD's version 2. Their answers are kept in
> `products/ka-desk/docs/trail/uxd/cycle-1.md`. The items left here keep their numbers, because other
> documents' open-issues files cite them by number. Items 2.8 and 2.9 are new: each is a detail the
> answers to 2.2 and 2.3 left open.

---

## 1. Open issues — experience questions with no answer yet

None. Every call the PRD left open has a drafted answer in § 2.

## 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override

### 2.1 On a resting project, "Nothing waits on you" keeps the first place, and the next move comes second
- **Drafted into the UXD:** when nothing waits and nothing runs, the first part reads "Nothing waits
  on you". The second part reads "Nothing is running" and offers the next move, such as "Ask the PM
  to pick", with one line on what it does (UX-S4, UX-F4 step 1).
- **Rationale:** the PRD says a part with nothing in it keeps its place and says so, as "Nothing
  waits on you" does (PRD § Core Features, *The project view*). The approved look's resting screen
  does something else: it drops the waiting part and puts a "Next move" panel first. The PRD lets
  this document leave the approved look only on your word (PRD § UX Notes, *The look is the approved
  look*). So I followed the PRD's rule and ask you. One more ground: the first keyboard stop is what
  waits on you, so a waiting part that is always there keeps that stop in one place.
  Two things to know before you answer. The PRD's rule that an empty part keeps its place came from
  a round of PRD answers a stand-in gave, not you (`products/ka-desk/docs/trail/prd/cycle-2.md`
  § 2.1). So the rule this item rests on is not your own word yet. A stand-in that looked at this item left
  it for you, and wrote down the answer it would have given: confirm, on four grounds
  (`products/ka-desk/docs/trail/uxd/self_answer-1.md` § *Left for the owner*).
- **If overridden:** on a resting project the first place shows the next move, and "Nothing waits on
  you" is not shown. UX-S3's empty state, UX-S4's empty state, UX-F4 step 1 and UX-I14's first focus
  change. The PRD's rule that an empty part keeps its place then needs an exception for this state,
  written into the PRD's § UX Notes first.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.7 The header does not read "Resting" while the journey server does not give what waits
> **No producing run wrote this item.** A `companion-self-answer` run added it on 2026-12-03, while it
> answered the SRS's open-issues round (now kept in `products/ka-desk/docs/trail/srs/cycle-2.md`
> § 2.1). That item carried this file's old § 2.4 to the SRS, and it left one case open: the header
> before the journey server gives what waits on the owner. The run decided to state that case in the
> SRS, so the UXD's header needs it too. The item is not the CDO's own draft, and the UXD carries no
> text for it yet. The run's reasoning is `products/ka-desk/docs/trail/srs/self_answer-2.md`.

- **Drafted into the UXD:** nothing yet. This run wrote no UXD text. It proposes that UX-S2 and
  UX-I17 gain one case. While the journey server does not give what waits on the owner, the header
  never reads "Resting". It reads "Walk running" when a walk runs. Otherwise it says, in words, that
  the project's state cannot be shown yet, as UX-I10 has a part say. The CDO proposes the words
  "State cannot be shown yet", which match what Part 1 says in the same case (UX-S3).
- **Rationale:** "Resting" says that nothing waits on the owner. While the server does not give what
  waits, ka-desk cannot know that, and Part 1 already says it cannot be shown yet (UX-S3, UX-I10).
  A header reading "Resting" above that part would contradict it on the same screen. The case is not
  only in builds made before the gate, as the answer to the old § 2.4 took it to be
  (`products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.4). ka-desk offers each gated part by what the
  running server gives (SRS NFR-16), each instance's KensaiApp core runs its own journey server, and
  the SRS's AC-18 tests ka-desk against a server lacking each gated capability, so a released ka-desk
  meets this case wherever an instance's core is older than the gate. As of 2026-12-03 the journey
  server still gives no owner's question, no choice and no waiting document: its change-step reading
  returns the steps a walk waits on, not what waits on the owner
  (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its description of `read_change_step`).
  The SRS's version 3 now states the same case in FR-32 and tests it in AC-21. Until the UXD takes
  it, the UXD's header reads "Resting" where the SRS's does not.
- **If overridden:** the header reads "Resting" in this case, and Part 1 says what waits cannot be
  shown yet beneath it. The SRS's FR-32 and AC-21 then drop the case, and the FDR's R-26 stays as it
  is.
- **Confirm or override:** confirm, with two additions. UX-S2 and UX-I17 take the case as drafted.
  While the journey server does not give what waits on the owner, the header never reads "Resting".
  It reads "Walk running" when a walk runs, and otherwise "State cannot be shown yet". First, the
  window's title names the project and its state (UX-I18, UX-A10), so it takes the same words and
  never reads "Resting" in this case either. Second, if the server then stops, the header keeps that
  word marked old, as UX-S2 already does for every word, and never falls back to "Not read yet". One
  case stays open, and the SRS does not settle it either. When the server gives some kinds of waiting
  item and not others, such as a gone walk without stopped questions, the header's count covers only
  the kinds it is given. The reasoning is in `products/ka-desk/docs/trail/uxd/self_answer-2.md`.
  (stand-in answer, not the owner's)

### 2.8 The words for starting and stopping the four launchers other than the walk
- **Drafted into the UXD:** UX-I1 words them, in your voice, as "Start the change" and "Stop the
  change"; "Start the owed moves" and "Stop the owed moves" (build-idea); "Start writing the product
  documents" and "Stop writing the product documents" (product-docs); and "Start writing the PRD and
  the finish line" and "Stop writing the PRD and the finish line" (prd-and-finish-line). A start is
  offered in the second part as a next move when nothing runs, and a stop in the second part while
  that launcher runs.
- **Rationale:** the answer to the old § 2.2 put all five of your launchers in your own voice
  (`products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.2), but gave words only for the walk. The PRD's
  six plain words name a walk and a change, and nothing for the other three. So each of those is named
  by what it does: build-idea runs, one after another, the moves a review of the route left owed;
  product-docs writes the product's whole chain of documents; prd-and-finish-line writes the PRD and
  then the finish line (each launcher's own description in the shared core's `launchers/`). "PRD" is
  not one of the six plain words, and you may prefer a plainer name. The places follow the UXD's rule
  that a move is offered in the part it acts on, and that the moves which start the next work are
  offered in the second part (§ 4, *Where a move lives*). The standard these words are finally written
  to is `CONTENT.md`'s, once the Content Manager writes it.
- **If overridden:** give the words you want for any of the four, or say where a launcher's start or
  stop should sit instead. Only UX-I1 changes, and UX-S4 if a stop moves out of the second part.
- **Confirm or override:** confirm, with one addition. More than one of the owner's launchers can run
  at once, such as build-idea's queue waiting on a walk that runs. Then the second part offers each
  running launcher's own stop, worded with its own name, and each asks first as UX-I4 says. "PRD"
  stays. The PRD's plain-words rule bars the journey model's Japanese names, not every other word, and
  the standard these words are finally written to is `CONTENT.md`'s. The reasoning is in
  `products/ka-desk/docs/trail/uxd/self_answer-2.md`. (stand-in answer, not the owner's)

### 2.9 When a confirmation closes because its move went away, focus moves to the line that says why
- **Drafted into the UXD:** when a new reading shows that a confirmation's move is no longer offered,
  such as a walk that stopped by itself, the confirmation closes and one line in its place says why.
  If focus was inside the confirmation, it moves to that line. A drop's reason already typed stays in
  that line with a control that copies it, until you close the line or switch project. The closing is
  announced to a screen reader (UX-I22, UX-A9).
- **Rationale:** the answer to the old § 2.3 has a confirmation close, saying why, when its move goes
  away, and has a drop's reason kept as an answer's text is kept
  (`products/ka-desk/docs/trail/uxd/cycle-1.md` § 2.3). It does not say where focus goes when the
  thing it was on disappears, or how a kept reason can still be reached once the drop is gone. Focus
  that lands nowhere fails the WCAG 2.2 Level AA bar the instance sets for every screen
  (`system/experience/visual_restrictions.md`, `wcag-2-2-aa`; criteria 2.4.3 and 2.4.7). The line
  that replaces the confirmation sits where the confirmation was, so focus stays in place rather than
  jumping. The copy control is what the UXD already gives an answer that was given elsewhere while
  you typed it (UX-S3a).
- **If overridden:** name where focus should go instead, such as back to the control that opened
  the confirmation, or what should happen to a typed reason. Only UX-I22, UX-I4's last line and RN-24
  change.
- **Confirm or override:** confirm, with two additions and a stronger reason. Focus cannot go back to
  the control that opened the confirmation, because that control left with its move. The line in its
  place is the next thing in the focus order, which is where WCAG 2.2's focus-order guidance sends
  focus when a dialog closes. First, UX-I11 says a new reading never moves focus, so it gains this one
  exception in words. When a reading removes the control that has focus, focus goes to what takes its
  place, and nowhere else. Second, the same holds when a confirmation is withdrawn because the journey
  server cannot be reached (UX-I4, UX-I9). The line saying moves return when KensaiApp answers takes
  its place, and focus moves to it if focus was inside. A typed reason is kept (UX-I6) and is back in
  the field the next time that drop is opened. The closing is announced to a screen reader only when
  focus was not inside the confirmation, because moving focus to the line already reads it out
  (UX-A9). The reasoning is in `products/ka-desk/docs/trail/uxd/self_answer-2.md`. (stand-in answer,
  not the owner's)

## 3. Raised from downstream — an item from a seat that did not write the UXD

None.
