# PRD open issues — ka-desk

> Companion to `PRD.md`. The CPO authored the PRD non-interactively; this file holds
> what it could not settle from the inputs. **Answer inline** — fill each **Answer** /
> **Confirm-or-override** slot — **commit this file**, then re-run `product-prd`. It folds
> your answers into the PRD and drops the resolved items. When nothing is left unresolved,
> `product-prd` clears this file: no file = the PRD is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CPO folds them in, it first copies
> this file whole to `docs/trail/prd/` — so what you decided, and why, stays readable
> and citable for good.
>
> **§§ 1–3 are the CPO's own questions. § 4 is not.** It holds what a seat downstream of the PRD —
> one that never wrote a line of it — found missing while working from the documents the PRD
> grounds. Same file, same fold, different asker.

> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-12-03, while
> it answered the UXD's open-issues file (`products/ka-desk/docs/UXD_open_issues.md`). The UXD is the
> experience document the CDO writes from this PRD. Item 2.1 here carries that file's item 2.2: the UXD
> words starting and stopping the walk in the owner's voice, and this PRD's rule on how a move is worded
> does not allow it yet. Item 2.2 is a change the run found while it checked the UXD's item 2.1 against
> this PRD: the PRD cites a round of answers as the owner's when a stand-in gave every one of them.
> Neither item is the CPO's own draft, and the PRD carries no text for either yet. The run's reasoning is
> `products/ka-desk/docs/trail/uxd/self_answer-1.md`.

---

## 1. Open issues — product-defining questions with no answer yet

None.

## 2. Choices to confirm — the CPO drafted a best-effort answer; confirm or override

### 2.1 Starting and stopping the owner's own launchers read in the owner's voice, not as asking a role
- **Drafted into the PRD:** nothing yet. This run wrote no PRD text. It proposes one change, in
  § Core Features, *Every journey move from the screen*. After "phrased as asking the role that owns
  it", add three sentences. Starting or stopping one of the owner's own launchers, such as the walk, is
  the owner's own move, and it reads in the owner's voice, as "Stop the walk" does in the approved look.
  After such a move, the screen names the owner as the one who made it, such as "You started the walk".
  While the launcher runs, the screen names the role of each step as that step runs.
- **Rationale:** The PRD asks for every move to be "phrased as asking the role that owns it", and it
  takes the phrasing from one button on the approved look's resting screen, "Ask the PM to pick" (this
  PRD, § Core Features, *Every journey move from the screen*). The approved look also shows a second
  form. Its running and waiting screens both carry "Stop the walk", in the owner's own voice
  (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-running.html`
  and `project-view-waiting.html`, read 2026-12-03). The journey server is the program ka-desk asks for
  every move. It starts and stops five of the owner's launchers: walk, change, build-idea, product-docs
  and prd-and-finish-line. No single role owns a launcher, because it runs many steps, each under its
  own role (the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, its module description,
  read 2026-12-03). This PRD already calls them "the owner's launchers" (§ Dependencies /
  Integrations). So "Ask the PM to stop the walk" would name a role that does not stop it. The UXD
  words these moves "Start the walk" and "Stop the walk" (`products/ka-desk/docs/UXD.md` UX-I1). That
  contradicts this PRD's rule as written. It also contradicts the FDR's R-40 and the SRS's FR-42, which
  both copy the rule in the form "Ask the <role> to <move>". The UXD may not contradict the PRD, so the
  carve-out belongs here first. Once it is taken, the FDR's R-40 and the SRS's FR-42 are owed the same
  carve-out. The bar *Moves go through their owner*, "the screen names that role, for every move made",
  then reads the owner as that role for a launcher's start or stop. The stand-in that raised this would
  confirm it (`products/ka-desk/docs/UXD_open_issues.md` § 2.2).
- **Confirm or override:** confirm, with two additions. First, the carve-out reaches every place the
  PRD says a move names its role, not § Core Features alone: Key Use Case 4 ("The same holds for …
  starting or stopping a walk"), *Which role ran it*, the state *A move was asked for*, and the bar
  *Moves go through their owner*. Each says that for starting or stopping one of the owner's
  launchers, the screen names the owner as the one who made the move, and that the owner's goal of
  seeing which role did the work is met by naming each step's role as that step runs. Without this,
  the FDR's R-42 and the SRS's AC-9, which trace to those places, still ask for one role. Second,
  "You started the walk" says only that the start was asked for, as for any move: the walk shows as
  running only once the journey server reads it running, and a start the launcher refuses shows as
  refused. ka-desk names the owner only for a start or stop pressed in ka-desk. A walk started or
  stopped anywhere else shows as running or stopped, with no one named. The reasoning is in
  `products/ka-desk/docs/trail/prd/self_answer-3.md`. The owner adopted this answer as given, 2026-12-03. (owner's answer)

### 2.2 The PRD cites its second round of answers as the owner's, but a stand-in gave every one of them
- **Drafted into the PRD:** nothing yet. This run wrote no PRD text. It proposes two changes. Each
  citation that reads "owner-confirmed: `trail/prd/cycle-2.md` § …" reads "the stand-in's answer:
  `trail/prd/cycle-2.md` § …" instead, as the PRD already writes for `trail/prd/cycle-6.md`. The
  paragraph under the Version line says the answers in `trail/prd/cycle-2.md` were given by a stand-in,
  not by the owner. The decisions themselves stay as they are. Only the record of who made them
  changes.
- **Rationale:** All 14 answer slots in `trail/prd/cycle-2.md` end with a pointer to
  `trail/prd/self_answer-1.md` (counted 2026-12-03). That file is the report of a
  `companion-self-answer` run of 2026-11-21, which decided all 14 items with nobody present. Its own
  header names the companion it answered. This PRD cites that round as "owner-confirmed" 23 times
  (counted 2026-12-03). It already marks the stand-in's answers in `trail/prd/cycle-6.md` as the
  stand-in's, so the record is not consistent with itself. The difference matters where the owner's
  word is the bar. This PRD lets no document below it depart from the approved look without the owner's
  word (§ UX Notes, *The look is the approved look*). Its rule that an empty part keeps its place came
  from that round (§ Core Features, *The project view*; `trail/prd/cycle-2.md` § 2.1). The UXD's open
  item on the resting screen rests on that rule (`products/ka-desk/docs/UXD_open_issues.md` § 2.1). A
  reader who sees "owner-confirmed" there takes it as a call the owner made, and it was not. One thing
  is not known: whether the owner later read round 2 and adopted it. Nothing on disk records that. If
  the owner did, the fix is a line in the PRD saying so, in place of the change above.
- **Confirm or override:** confirm, with two additions. First, the change reaches all 29 citations of
  `trail/prd/cycle-2.md` in the PRD's body, not only those that open "owner-confirmed:
  `trail/prd/cycle-2.md`". Where one citation names a round the owner answered together with round
  2, it is split so the owner's part stays owner-confirmed: § Success Metrics *Live*, § Core Features
  *Paths, not documents*, the dead-walk state under § UX Notes, and "a window of its own" under
  § Scope (In). The gate under § Gates & External Dependencies cites round 2 as well, and the
  stand-in confirmed it too. Second, the paragraph under the Version line names every round a
  stand-in answered: round 2, round 6, and the round that folds this item, which a stand-in also
  answered. If the owner says they adopted round 2, a line saying so replaces the relabelling, as the
  item says. The reasoning is in `products/ka-desk/docs/trail/prd/self_answer-3.md`.
  The owner adopted this answer as given, 2026-12-03. (owner's answer)

> **No producing run wrote item 2.3.** A `companion-self-answer` run added it on 2026-12-03, while it
> answered the SRS's open-issues file (`products/ka-desk/docs/SRS_open_issues.md` § 2.1). That item
> carries this file's item 2.1 into the SRS. Checking it against the journey server's own source, the
> run found that 2.1's answer promises something the server does not give and this PRD's gate list
> does not name. Item 2.1 is answered and is not changed here. The run's reasoning is
> `products/ka-desk/docs/trail/srs/self_answer-3.md`.

### 2.3 The role of each running step is something the journey server does not give yet, so it belongs on the gate list
- **Drafted into the PRD:** nothing yet. This run wrote no PRD text. It proposes one change, made only
  when item 2.1 is folded. In § Gates & External Dependencies, add to the list of what the server does
  not give today: the role each step of a running walk runs under, so that the screen can name it
  while a launcher runs. Until the server gives it, the screen names each running step and its place
  in the chain, as it does now, and does not name the step's role. ka-desk never works a role out
  from a step's name. If item 2.1 is overridden, nothing here is owed.
- **Rationale:** Item 2.1's answer says that, for one of the owner's launchers, "the owner's goal of
  seeing which role did the work is met by naming each step's role as that step runs". The journey
  server does not give a step's role. Its two readings of a running walk give each step only its
  name and its run (the shared core's `mcp/kensai_mcp/entrypoints/kensaiapp/server.py`, the
  description of `read_walk_states`, "A step of the walk or the change walk has a name and a run";
  `mcp/kensai_mcp/domain/journey/change_step_reading.py`, the `PendingStep` record, which holds
  `step` and `run` and nothing else; both read 2026-12-03). So ka-desk could name the role only by
  working it out from the step's name. That would be a second copy of the journey's rules, which this
  PRD rules out (§ Core Features, *Every journey move from the screen*, "it holds no second copy of
  the journey's rules"). Every other thing ka-desk needs and the server lacks is on this PRD's gate
  list, and this one is not. Without it, the FDR, the UXD and the SRS each take the promise from item
  2.1 as something ka-desk shows now: the FDR's R-16 (`fdr_open_issues.md` § 1.1), the UXD's UX-I1
  and its running part, UX-S4, which already names "the role and what it is doing", and the SRS's
  FR-44 (`SRS_open_issues.md` § 2.1). The SRS marks it gated either way, because the SRS's NFR-15 lets
  no journey rule live in ka-desk, but a gated requirement must trace to this list. If this item is
  overridden, item 2.1's promise stands with no gate, and the documents below this PRD state
  something ka-desk cannot show without a journey rule of its own.
- **Confirm or override:** confirm. The server's gap is recorded for the development instance in
  `docs/findings/2026-11-24_the-journey-server-does-not-give-what-ka-desk-needs.md`, item 12.
  (owner's answer)

## 3. Directives — an external action the owner confirms as a gate

None.

## 4. Raised from downstream — an item from a seat that did not write the PRD

### 4.1 On a resting project, the next move takes the first place and the empty "what waits" part is not shown
- **Raised by:** the owner, answering the UXD's open-issues file (`products/ka-desk/docs/UXD_open_issues.md`
  § 2.1) — 2026-12-03
- **Tracked by:** `ka-desk · nemawashi · 2026-12-03_define-the-product`
- **What it blocks:** the UXD cannot take the owner's override of its item 2.1 while this PRD says
  otherwise. The owner overrode it: when nothing waits and nothing runs, the project view drops the
  "what waits on you" part and puts the next move first, as the approved look's resting screen does
  (`docs/proposals/2026-11-19_kensaiapp-management-app/material/reference/project-view-resting.html`,
  its "Next move" panel). The UXD's own item says this needs an exception written into this PRD
  first. It names § UX Notes, but the rule the exception qualifies stands in § Core Features.
- **Where it shows:** `PRD.md` § Core Features, *The project view*: "A part with nothing in it keeps
  its place and says so, as 'Nothing waits on you' does." That rule came from a round of answers a
  stand-in gave (`trail/prd/cycle-2.md` § 2.1), not from the owner. The exception covers the resting
  state only: nothing waits and no walk runs. Every other empty part keeps its place.
- **If a document has to be written:** none. The UXD's item 2.1 carries the override and follows this
  PRD once it is folded.
- **Answer:** confirm: the exception as this item states it, for the resting state only, where
  nothing waits and no walk runs. Every other empty part keeps its place. (owner's answer)
