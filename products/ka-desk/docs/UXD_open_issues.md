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

> **No producing run wrote this file.** A `companion-self-answer` run opened it on 2026-12-25, while
> it worked the design language's open-issues round (`products/ka-desk/docs/DESIGN_open_issues.md`,
> item 3.1). In that item the owner ruled that the left panel column stands straight, as the right
> one already does, so in a wide window no panel column turns. The UXD still describes two turned
> columns in three places, and the design language will contradict it once `product-design` folds the
> owner's answer. The file exists so that `product-uxd` takes that change. The UXD carries no text for
> it yet. The run's reasoning is `products/ka-desk/docs/trail/design/self_answer-14.md`.

---

## 1. Open issues — experience questions with no answer yet

None.

## 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override

### 2.1 No panel column turns, so the UXD stops describing turned columns
- **Drafted into the UXD:** Not written into `UXD.md` yet. Proposed for it, in three places:
  1. § 2 *Design Dials*, the VARIANCE row (line 57). It now reads: "The approved look frames a
     perspective scene between two columns of panels that turn toward the centre, with the trail band
     below. The frame is balanced left and right, and the depth and the turned panels take it well
     past a flat grid." Proposed: ka-desk frames the perspective scene between two straight columns of
     panels, balanced left and right, with the trail band below. The approved look turns both columns,
     and the owner ruled them straight (the design language's RN-16, as folded). The value stays 6: the
     scene's own depth, its perspective, its tilted water and its turn toward the pointer, still takes
     the layout well past a flat grid.
  2. UX-A11 (line 475). Drop "The turned columns flatten," and keep the rest: in a narrow window or at
     high zoom the parts stack into one column, and the scene may shrink or move behind, because
     nothing lives only there.
  3. UX-A5 (line 469). "No panel, layer, scene object or turned column covers the focused control"
     loses "or turned column", which names a thing ka-desk no longer has.
- **Rationale:** The owner answered the design language's item 3.1 on 2026-12-25: "Straight. The left
  panel column stands straight too, so both columns match." The right column was already straight
  (`DESIGN.md` version 10, RN-16, the *Right panel column* row at line 401). Once `product-design` folds
  the answer, the design language says no panel column turns at any width. The UXD would then
  contradict a document it must agree with: its VARIANCE reasoning rests on turned panels, and UX-A11
  asks for columns to flatten that are never turned. A change spec read cold could build a turn to
  satisfy UX-A11. The UXD's other claims about the look still hold. § 9 *Design-System Direction* and
  RN-29 keep the reference as the expected baseline. They do not list single departures from it: the
  clouds left out at the owner's request (the design language's RN-14) are recorded only in the
  design language, and this departure belongs there in the same way. So nothing in § 9 moves.
- **If overridden:** The UXD keeps describing turned columns. It then disagrees with the design
  language at the VARIANCE row, UX-A5 and UX-A11, and a reader has to know that the design language
  wins on how the columns stand. No flow, screen, state or token moves either way.
- **Confirm or override:** confirm — with these additions. (1) The VARIANCE row does not say how the columns stand, and it does not record the departure from the approved look. Proposed wording instead: "ka-desk frames a perspective scene between two columns of panels, balanced left and right, with the trail band below. The scene's own depth, its perspective, its tilted water and its turn toward the pointer, takes the layout well past a flat grid. How the columns stand is the design language's." The value stays 6. "Straight" is a value the design language owns (its *Panel columns* row and RN-16, version 11). The draft's own § 9 reasoning puts a departure from the reference in the design language alone, as for the clouds. Worded this way, § 2's "every value below is read off the approved look" and RN-1 stay true unchanged. (2) The review note that records the change cites the owner's answer where it was given, `products/ka-desk/docs/trail/design/cycle-10.md` § 3.1, and not only the design language's RN-16. UX-A5 and UX-A11 change as drafted, and § 4 and § 9 do not move. The reasoning is `products/ka-desk/docs/trail/uxd/self_answer-9.md` (stand-in answer, not the owner's)

## 3. Raised from downstream — an item from a seat that did not write the UXD

None.
