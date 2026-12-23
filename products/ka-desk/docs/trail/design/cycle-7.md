# DESIGN open issues — ka-desk

> Companion to `DESIGN.md`. The CDO authored the design language non-interactively; this file
> holds the calls it made and wants your sign-off on — each with the reason behind it, and what
> moves underneath it if you override — plus the few things it genuinely could not settle, and,
> when a design run has produced output for this product, the pointer to it.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `product-design`. It folds your answers into `DESIGN.md` and drops the resolved
> items. When nothing is left open, `product-design` **deletes this file**: no file = the
> design language is done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git
> refuses to remove a file with uncommitted edits in it — so an uncommitted answer stops
> that run before it can commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the CDO folds them in, it first copies this
> file whole to `docs/trail/design/` — so what you decided, and why, stays readable and citable
> for good.
>
> **§ 3 is not the CDO asking.** The design language is read by everything built after it, and a
> seat downstream can find a rule missing that the authoring run had no occasion to write. That item
> lands in § 3 and is folded by the same run.

---

## 1. Open issues

None.

## 2. Choices to confirm

None.

## 3. Raised from downstream — an item from a seat that did not write the design language

### 3.1 The owner asked for the clouds to be removed, and the design language keeps them
- **Raised by:** PM — 2026-12-23
- **Tracked by:** `ka-desk · nemawashi · 2026-12-08_open-a-project-and-see-it-live`
- **What it blocks:** Any change to the scene's sky. The built scene draws two drifting clouds because the motion table gives them a duty, and the owner, trying the app on 2026-12-14, said the clouds are still there despite an earlier request to remove them. Building to either one breaks the other until the design language says which holds.
- **Where it shows:** `DESIGN.md` § *Motion*, the *Clouds* row (line 519: "38–60s ease-in-out, up to 90px lateral travel and back — Establishes the sky plane; never enters a panel."). The owner's words are in the project's feedback record, `system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md`, line 11. The scene draws the clouds at `products/ka-desk/web/src/view/scene.ts` lines 5–6 and 32–35.
- **If a document has to be written:** None. `DESIGN.md` states whether the scene has clouds, and if it does not, what (if anything) establishes the sky plane in their place. `product-design` folds it.
- **Answer:** No clouds. The scene has none, by the owner's own word after trying the app on 2026-12-14 (the project's feedback record, `system/projects/ka-desk/docs/feedbacks/after Mark every change of state live/feedback.md` line 11). That departs from the approved reference screens on this one element and nowhere else. The *Clouds* row leaves the *Motion* table, and "drift" leaves the paused-state list, because no other motion drifts. Nothing takes their place: the flat sky plane above the horizon at 30% holds the sky, and the sun and its turning rays mark it, as the *Sun* and *Rays* rows already say. No token changes. A Review Note records the ruling and where it came from, so no later run puts the clouds back from the reference screens. Reasoning in `products/ka-desk/docs/trail/design/self_answer-9.md`. (stand-in answer, not the owner's)

**How it closes.** `product-design` folds it on its next run like any other item here.
