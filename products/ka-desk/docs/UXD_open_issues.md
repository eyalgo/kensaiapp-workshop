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

None.

## 2. Choices to confirm — the CDO drafted a best-effort answer; confirm or override

### 2.2 Offer "Remove from the list" on every listed instance, as SRS FR-10 requires

> **No `product-uxd` run wrote this item.** The `companion-self-answer` run of 2026-12-08 on this
> companion raised it, in the CDO's seat, while answering § 2.1. Answering § 2.1 needed a way to take
> a wrongly chosen folder off the list, and reading the UXD whole for that showed it offers "Remove
> from the list" only on an instance marked missing. The SRS requires removal of any instance. This
> item is that change; its slot is the next answer round's.

- **Drafted into the UXD:** Nothing yet — the run that raised this writes no document. Proposed for
  `product-uxd` to write on its fold, in UX-F5's decision points, UX-S9's success column and UX-I15.
  Every instance on the project list offers "Remove from the list", not only one marked "Missing" or
  one whose journey server cannot say whether a folder is an instance. It asks first and touches no
  folder, as UX-I15 already says. Removing the instance of the project open now closes that project,
  and the body follows § 4's order, which UX-I15 now says. The missing state keeps its own "Remove
  from the list", as UX-S9's error column says now.
- **Rationale:** SRS FR-10 reads: "The owner must be able to remove any instance, and removing it
  changes nothing in its folder" (`products/ka-desk/docs/SRS.md:L100`). The UXD offers the control
  only on a missing instance, and on an instance whose journey server cannot say whether a folder is
  an instance (UX-F5's decision points, UX-S9 and UX-I15:
  `products/ka-desk/docs/UXD.md:L275-L279, L416, L445`). The second case came from the answer to the
  project-name field (`products/ka-desk/docs/trail/uxd/cycle-5.md` § 2.1; UXD RN-30), so a wrong
  folder chosen at first use can already be taken off. Once the server can judge a folder, an
  instance that is not missing still has no removal. So two settled documents disagree, and an owner
  with an instance they no longer want has no way to take it off. The PRD's
  *Project switcher* names removal only for a missing instance, but nothing in it forbids removing
  another. Sources: PRD § Core Features *Project switcher*; SRS FR-10, AC-19; UXD UX-F5, UX-S9,
  UX-I15, UX-A4.
- **If overridden:** SRS FR-10's second sentence is the one that moves instead, through the SRS's own
  companion. The wrong-folder case keeps the removal UX-I15 already gives it while the server cannot
  judge a folder.
- **Confirm or override:** confirm — with these additions. FDR R-12 says the same as SRS FR-10
  ("The owner must be able to remove any instance from the list", `products/ka-desk/docs/fdr.md:L79`),
  so two settled documents ask for it. "Remove from the list" is offered while the journey server
  cannot be reached, because it changes only ka-desk's own setting. Its confirmation follows UX-I4:
  focus rests on the choice that keeps the instance, and Escape chooses it, so a stray key never
  takes a working instance off. The confirmation says that a walk or run already going in that
  instance keeps going, and that an answer or a drop's reason not yet sent there is lost, as quitting
  says (UX-I6). A named project's reading still in flight for that instance never opens after it is
  removed. After removal, focus goes to the next instance on the list, else the one before,
  else "Add an instance…"; when the body changes by § 4's order, focus goes to that screen's first
  control. The removal is announced (UX-A9). UX-F6 step 8 and RN-30's last sentences become the
  general rule. Reasoning: `products/ka-desk/docs/trail/uxd/self_answer-8.md` (stand-in answer, not the owner's)

## 3. Raised from downstream — an item from a seat that did not write the UXD

None.
