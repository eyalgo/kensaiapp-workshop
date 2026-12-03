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
- **If overridden:** on a resting project the first place shows the next move, and "Nothing waits on
  you" is not shown. UX-S3's empty state, UX-S4's empty state, UX-F4 step 1 and UX-I14's first focus
  change. The PRD's rule that an empty part keeps its place then needs an exception for this state,
  written into the PRD's § UX Notes first.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

### 2.2 Starting and stopping the walk read as your own moves, not as asking a role
- **Drafted into the UXD:** the walk's controls read "Start the walk" and "Stop the walk", as the
  approved look shows. After a press the screen says "You started the walk" or "You stopped the walk".
  While the walk runs, the second part names the role of each step as it runs (UX-I1).
- **Rationale:** the PRD phrases every move as asking the role that owns it, "Ask the PM to pick"
  (PRD § Core Features, *Every journey move from the screen*). But the walk is one of your own
  launchers, which the journey server starts for you, and no single role owns it. A walk carries many
  roles, one per step. The approved look already writes "Stop the walk" in your voice. "Ask the PM to
  stop the walk" would name a role that does not stop it.
- **If overridden:** if the walk should be phrased as asking someone, say whom, such as "Ask
  KensaiApp to start the walk". UX-I1, UX-I4's "Stop the walk" wording, UX-S4's success state and
  UX-F4 change. The PRD's rule stays as written.
- **Confirm or override:** confirm, with two additions, and the PRD moves first. The owner's voice
  holds for starting and stopping every one of the owner's own launchers the journey server offers
  (walk, change, build-idea, product-docs and prd-and-finish-line), not the walk alone. UX-I1 should not
  say the approved look shows "Start the walk": its screens show only "Stop the walk". The PRD's rule
  that every move is worded as asking its role does not allow this wording yet, and neither do the
  FDR's R-40 and the SRS's FR-42. That change is carried in `products/ka-desk/docs/PRD_open_issues.md`
  § 2.1. The reasoning is in `products/ka-desk/docs/trail/uxd/self_answer-1.md`. (stand-in answer, not the owner's)

### 2.3 Only stopping the walk and dropping a change ask for confirmation; every other move is one press
- **Drafted into the UXD:** "Stop the walk" and the move that drops a change ask in place first,
  naming what stops: "Stop the walk now" or "Keep it running". Every other move acts on one press. No
  move offers undo (UX-I4).
- **Rationale:** the PRD wants acting to feel effortless (PRD § UX Notes, *What must feel
  effortless*), so a question before every move would cost you a press each time for nothing. These
  two moves end work that is already running, and ka-desk cannot take any move back, because it never
  writes the journey. Which moves ask first is a call about how the product feels, which the PRD does
  not make, so it is yours.
- **If overridden:** name the moves that should ask, or say "none" or "all". Only UX-I4, UX-F4's
  decision points and RN-15 change.
- **Confirm or override:** confirm, with three additions. The rule is that a move which ends work
  already running asks first. That covers stopping any of the owner's launchers, not only the walk, and
  dropping a change. Dropping a change takes a reason, which the journey server requires, so its
  confirmation holds a labelled field for the reason. "Drop the change" is offered only once that field
  holds text, and the text is kept like an answer's (UX-I6). Focus goes to the choice that keeps the
  work, such as "Keep it running", and Escape chooses it. A confirmation closes, saying why, when a new
  reading shows the move is no longer offered. It is withdrawn with every move when the server cannot be
  reached. The reasoning is in `products/ka-desk/docs/trail/uxd/self_answer-1.md`. (stand-in answer, not the owner's)

### 2.4 The header says "No journey yet" or "Not read yet" when none of its three states is true
- **Drafted into the UXD:** for a project with no journey, the header reads "No journey yet". For a
  project whose journey has never been read, because the journey server has not answered since it
  opened, it reads "Not read yet" (UX-I17, UX-S2).
- **Rationale:** the PRD gives the header three states, "1 waiting on you", "Walk running" and
  "Resting" (PRD § UX Notes, *The header*). A project with no journey is not resting, and the PRD has
  the screen say it has no journey yet rather than show an empty one (§ UX Notes, *A project with no
  journey*). A project never read has no state the screen can know. "Resting" would be untrue in
  both. The SRS's FR-32 has the header read "Resting" whenever nothing waits and no walk runs, so
  this collides with it. If you confirm, the SRS's seat brings FR-32 in line.
- **If overridden:** the header reads "Resting" in both cases, as the SRS says. Only UX-I17 and
  UX-S2 change.
- **Confirm or override:** confirm. The two words stand. The SRS's FR-32 and AC-21, and the FDR's
  R-26, still make the header read "Resting" in both cases. That change is carried in
  `products/ka-desk/docs/SRS_open_issues.md` § 2.1 and `products/ka-desk/docs/fdr_open_issues.md` § 2.1.
  One case stays uncovered. Before the journey server gives what waits, which is on the PRD's gate list,
  "Resting" would claim that nothing waits when ka-desk cannot know. That case reaches only builds made
  before the gate. The reasoning is in `products/ka-desk/docs/trail/uxd/self_answer-1.md`. (stand-in answer, not the owner's)

### 2.5 ka-desk opens filling the screen, and "no scrolling" is read on that window
- **Drafted into the UXD:** ka-desk opens in a window that fills the visible area of the screen it
  opens on, each time. The PRD's bars "with no scrolling" are read on that window. In a smaller
  window the waiting part stays first and on screen, and the other parts may scroll (UX-I18).
- **Rationale:** two PRD bars depend on how big the window is: what waits shows "with no scrolling
  and no click", and the first three parts are never pushed off the screen (PRD § Success Metrics,
  *What waits is first*; § Core Features, *The project view*). The PRD names no window size. ka-desk
  cannot remember the size you left it at, because it keeps one setting and nothing else (PRD § Data
  & Privacy). A full window on each launch gives the bars one size to be read on.
- **If overridden:** name the window to measure on, such as a fixed size, or a size kept between runs.
  Keeping a size between runs adds to what ka-desk stores, so the PRD's § Data & Privacy changes
  first. UX-I18, UX-A11 and § 10's line on what is not remembered change.
- **Confirm or override:** confirm, with two additions. The window fills the screen's visible area,
  the part the menu bar and the Dock leave, as an ordinary window. It is not macOS's full-screen mode,
  which gives an app a space of its own, because ka-desk sits beside other windows (UX-U1). The owner
  may resize it at once, and the size is not kept. The bars "with no scrolling" are read on that window,
  on the owner's own Mac. A bar that fails there fails; the window is not resized to pass it. The
  NFDR's settings file already keeps no window size (QC-29). The reasoning is in
  `products/ka-desk/docs/trail/uxd/self_answer-1.md`. (stand-in answer, not the owner's)

### 2.6 Pausing motion lasts until ka-desk closes; each launch starts with motion on
- **Drafted into the UXD:** the "Pause motion" control starts off each time ka-desk opens. To keep
  motion off for good, you turn on macOS's reduced-motion setting, which ka-desk always honours
  (UX-I16).
- **Rationale:** the PRD lets ka-desk keep the list of instances and the project last open, and
  nothing else (PRD § Data & Privacy). Remembering the pause would be a third thing. macOS's own
  setting already gives a lasting way to stop motion (PRD § Core Features, *Motion that can be
  stopped*).
- **If overridden:** if the pause should last between launches, ka-desk keeps it in its setting.
  The PRD's § Data & Privacy changes first, then UX-I16 and § 10.
- **Confirm or override:** confirm, with one addition. While macOS's reduced-motion setting is on,
  turning the pause control off does not start motion, and "Motion reduced by macOS" stays beside the
  control. ka-desk follows the setting while it runs, so a change to it in macOS takes effect with no
  restart. The NFDR's settings file holds no pause (QC-29), which matches. The reasoning is in
  `products/ka-desk/docs/trail/uxd/self_answer-1.md`. (stand-in answer, not the owner's)

### 2.7 The header does not read "Resting" while the journey server does not give what waits
> **No producing run wrote this item.** A `companion-self-answer` run added it on 2026-12-03, while it
> answered the SRS's open-issues file (`products/ka-desk/docs/SRS_open_issues.md` § 2.1). That item
> carries this file's § 2.4 to the SRS, and it left one case open: the header before the journey
> server gives what waits on the owner. The run decided to state that case in the SRS, so the UXD's
> header needs it too. The item is not the CDO's own draft, and the UXD carries no text for it yet.
> The run's reasoning is `products/ka-desk/docs/trail/srs/self_answer-2.md`.

- **Drafted into the UXD:** nothing yet. This run wrote no UXD text. It proposes that UX-S2 and
  UX-I17 gain one case. While the journey server does not give what waits on the owner, the header
  never reads "Resting". It reads "Walk running" when a walk runs. Otherwise it says, in words, that
  the project's state cannot be shown yet, as UX-I10 has a part say. The exact words are the CDO's.
- **Rationale:** "Resting" says that nothing waits on the owner. While the server does not give what
  waits, ka-desk cannot know that, and Part 1 already says it cannot be shown yet (UX-S3, UX-I10).
  A header reading "Resting" above that part would contradict it on the same screen. The case is not
  only in builds made before the gate, as § 2.4's answer took it to be. ka-desk offers each gated part
  by what the running server gives (SRS NFR-16), each instance's KensaiApp core runs its own journey
  server, and the SRS's AC-18 tests ka-desk against a server lacking each gated capability, so a
  released ka-desk meets this case wherever an instance's core is older than the gate. As of
  2026-12-03 the journey server still gives no owner's question, no choice and no waiting document:
  its change-step reading returns the steps a walk waits on, not what waits on the owner
  (`<CORE>/mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its description of `read_change_step`).
  The SRS's FR-32 is to state the same case (`products/ka-desk/docs/SRS_open_issues.md` § 2.1).
- **If overridden:** the header reads "Resting" in this case, and Part 1 says what waits cannot be
  shown yet beneath it. The SRS's FR-32 and the FDR's R-26 then drop the case.
- **Confirm or override:** <"confirm", or "override: <what to do instead>">

## 3. Raised from downstream — an item from a seat that did not write the UXD

None.
