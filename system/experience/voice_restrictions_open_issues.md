# voice_restrictions open issues — kensaiapp-workshop

> Companion to `system/experience/voice_restrictions.md`. The Content Manager authored that document without stopping
> to interview you; this file holds the calls it made and wants your sign-off on — each with
> the reason behind it, and what moves underneath it if you override — plus the few things it
> genuinely could not settle.
> **Answer inline** — fill each **Answer** / **Confirm-or-override** slot — **commit this file**, then
> re-run `experience-voice`. It folds your answers into the document and drops the resolved items.
> When nothing is left open, `experience-voice` **deletes this file**: no file = that document is
> done.
>
> **Commit before re-running.** The run that finishes a round removes this file, and git refuses to
> remove a file with uncommitted edits in it — so an uncommitted answer stops that run before it can
> commit anything, and the round's work is left on the floor.
>
> Your answers are never thrown away. Each time the Content Manager folds them in, it first copies
> this file whole to `system/experience/trail/voice/` — so what you decided, and why, stays readable
> and citable for good.

---

## 2. Choices to confirm

### 2.1 Do control names fall under the `wcag-2-2-aa` words?
- **Written into the document:** The seventh check of `wcag-2-2-aa`: "Every control has a name in text
  that says what it does, and a control with a visible label has a name that contains that label.
  This includes the control that pauses motion (2.5.3, 4.1.2)."
- **Grounds:** The visual entry `motion-can-pause` says the pause control's label "is governed by the
  verbal counterpart of `wcag-2-2-aa`", and the six criteria the visual entry lists do not name a
  control's own name (`system/experience/visual_restrictions.md`). The check is the Content Manager's
  call, made so that statement has something to point at.
- **If overridden:** The seventh check comes out of `wcag-2-2-aa` in `voice_restrictions.md`. The
  visual entry `motion-can-pause` then points at words that name no control label, and the visual half
  would need a second pass to change that sentence. No contract row moves, because the slug stays.
- **Confirm or override:** Confirm. — owner, 2026-11-17

### 2.2 Is a brand voice left unfenced?
- **Reason recorded in the document:** Brand voice, humour, formality and second person are marked
  `n/a` in § 3. No owner statement, regulator or standard limits them, and `system/michi.md` Way 2
  says only that the words stay plain.
- **Confirm or override:** Confirm. — owner, 2026-11-17
