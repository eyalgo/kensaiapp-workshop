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

> Items 2.2 to 2.6 were answered and are folded into the UXD's version 2, and items 2.7 to 2.9 into
> its version 3. Their answers are kept in `products/ka-desk/docs/trail/uxd/cycle-1.md` and
> `products/ka-desk/docs/trail/uxd/cycle-2.md`. The items left here keep their numbers, because other
> documents' open-issues files cite them by number. Item 2.10 is new: it is the case the answer to
> 2.7 named and left open.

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
- **Confirm or override:** override: on a resting project, where nothing waits and nothing runs, the
  "what waits on you" part is not shown and the next move takes the first place, as the approved
  look's resting screen does. Every other empty part keeps its place. The PRD exception this needs
  is raised as item 4.1 of `products/ka-desk/docs/PRD_open_issues.md`, and the UXD follows the PRD
  once that is folded. (owner's answer)

### 2.10 When the journey server gives some kinds of waiting item and not others, the header counts what it is given
- **Drafted into the UXD:** the journey server may give some kinds of waiting item and not others,
  such as gone walks without stopped questions. Then Part 1 shows the items of the kinds it gives, and
  one line names each kind it cannot show yet. The header's "<n> waiting on you" counts the items of
  the kinds it gives. With none of those waiting, the header reads "Walk running" when a walk runs,
  and otherwise "State cannot be shown yet". It never reads "Resting" while any kind is not given.
  The window's title takes the same words (UX-S3, UX-I17, UX-I18).
- **Rationale:** the answer to 2.7 settled the header for a server that gives no waiting item at all,
  and named this case as still open (`products/ka-desk/docs/trail/uxd/cycle-2.md` § 2.7). It is real:
  a gone walk rests on the server's own check that a run is alive (UX-F8), which can arrive apart
  from stopped questions, and ka-desk offers each part by what the running server gives. The draft
  never says "Resting" when ka-desk cannot know that nothing waits, which is the ground 2.7 was
  answered on, and the SRS reads its own header the same way: "what waits" there means every kind it
  counts (SRS RN-23). A count of the kinds given is true for what it counts. It never sends the owner
  the wrong way: any count above nought already brings the owner to ka-desk, and Part 1, the first
  thing they read there, names what it cannot show. Part 1 keeps its place and says what it cannot
  show, as every part does for what the server does not give yet (UX-I10).
- **If overridden:** say how the header should mark a count that may be short, such as "1 waiting on
  you · more may wait", or what Part 1 should do instead. UX-I17, UX-S3 and UX-I18 change, and RN-26.
  If the header's words change, the SRS's FR-32 and AC-21 need the same case.
- **Confirm or override:** confirm, with three additions. First, while any kind is not given, Part 1
  never reads "Nothing waits on you" either, because ka-desk cannot know that nothing waits. With no
  item of the given kinds waiting, its first line says that nothing ka-desk can show waits, such as
  "Nothing waits on you that ka-desk can show", above the lines naming each kind it cannot show yet.
  Focus starts on that line when the project view opens (UX-I14), and that line takes the first place
  when the last item of a given kind leaves (UX-F1, step 6). Second, a line naming a kind ka-desk
  cannot show is not a waiting item. It is not counted, and it takes neither the colour nor the motion
  that mark what waits (UX-I7, § 9). Third, when the server starts giving a kind while ka-desk runs,
  that kind's line leaves, and its items join Part 1 and the header's count. Each is a change of state
  with its movement and its word (UX-I8), and a new waiting item is announced (UX-A9). The SRS needs no
  change: its FR-32 puts the count before "Walk running", and its sentence for a server that does not
  give what waits replaces only "Resting". The reasoning is in
  `products/ka-desk/docs/trail/uxd/self_answer-4.md`. (stand-in answer, not the owner's)

## 3. Raised from downstream — an item from a seat that did not write the UXD

None.
