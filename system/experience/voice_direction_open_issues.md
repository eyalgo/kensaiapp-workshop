# voice_direction open issues — kensaiapp-workshop

> Companion to `system/experience/voice_direction.md`. The Content Manager authored that document without stopping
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

## 1. Open issues

### 1.1 Are products written to be translated?
- **Why it matters:** § 6 of `voice_direction.md` sets no rule. A yes would add source-language rules
  for every product, such as whole sentences in place of assembled fragments, named placeholders, and
  dates and numbers left to the locale. A no would let § 6 say each product decides.
- **What was searched:** `kensaiapp.md`, `system/michi.md`, `system/doctrine/` and
  `system/experience/` on 2026-11-17. None says whether a product is translated.
- **Answer:** No. Products are not written to be translated; each product decides for itself. — owner, 2026-11-17

## 2. Choices to confirm

### 2.1 Do plain words bind every product?
- **Written into the document:** "A product's words are plain: a first-time reader needs to look up no
  word on any screen. The design carries the showcase and the words never compete with it." — `binds`
- **Grounds:** `system/michi.md:21-22`: "The words stay plain, so the design is what stands out." Also
  `kensaiapp.md` § What this is about: "The showcase is the design, not the wording." The look-up test
  is the Content Manager's wording of that declaration.
- **If overridden:** The line becomes `may be replaced`, or is dropped. A product's words could then
  differ in plainness. No contract row moves, because a direction line has none.
- **Confirm or override:** Confirm. — owner, 2026-11-17

### 2.2 Do products leave praise of themselves out?
- **Written into the document:** "A string states what happened or what the person can do, and does
  not praise the product, its design or its effects. The words *stunning*, *immersive*, *premium* and
  *delightful* have no place in a product's own strings." — `may be replaced`
- **Grounds:** none stated for the praise ban itself: the Content Manager's reading of `system/michi.md`
  Way 2 and `kensaiapp.md`, which say the words stay plain and the showcase is the design.
- **If overridden:** The line is dropped, or marked `binds` if you want it as a fence. A `binds` line
  would take a choice from every product, and its checkable form would then belong in
  `voice_restrictions.md` as an entry with its own slug.
- **Confirm or override:** Confirm. — owner, 2026-11-17

### 2.3 Are address, tone, terminology, message patterns and reading level left to each product?
- **Reason recorded in the document:** §§ 2 to 5 mark each of these `n/a`. No owner statement,
  regulator or standard names a shared answer, and a voice nothing grounds is harder to remove once
  products have inherited it.
- **Confirm or override:** Confirm. — owner, 2026-11-17
